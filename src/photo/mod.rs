//! Local 5.8 darkroom link. The UI passes only a session revision, four validated
//! numbers and a preview width. Photo paths are supplied by the connected Lua
//! session, never by a project or a WebView message.
mod history;
mod render;
use crate::{Res, lut::Recipe, media};
use history::History;
use render::Worker;
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use uuid::Uuid;

const EXT: &[&str] = &[
    "arw", "dng", "nef", "nrw", "cr2", "cr3", "crw", "orf", "raf", "rw2", "pef", "srw", "raw",
    "iiq", "3fr", "rwl", "mrw", "srf", "sr2", "tif", "tiff", "png", "jpeg", "jpg", "jxl", "heic",
    "heif", "avif", "webp",
];
fn broker<T>(m: &Mutex<T>) -> Res<MutexGuard<'_, T>> {
    m.lock().map_err(|_| "暗房会话已结束，请重新连接".into())
}
fn request_dir(parent: &Path) -> Res<PathBuf> {
    let dir = parent.join(Uuid::new_v4().simple().to_string());
    fs::create_dir(&dir).map_err(|e| format!("不能建立暗房工作目录 · {e}"))?;
    Ok(dir)
}
fn write_file(p: &Path, data: &[u8]) -> Res<()> {
    let next = p.with_extension("writing");
    let mut f = fs::File::create_new(&next).map_err(|e| format!("不能写入联动临时文件 · {e}"))?;
    let result = f.write_all(data).and_then(|_| f.flush());
    drop(f);
    result.and_then(|_| fs::rename(&next, p)).map_err(|e| {
        let _ = fs::remove_file(next);
        format!("无法交付临时预览 · {e}")
    })
}
fn small(p: &Path, max: usize) -> Res<Option<String>> {
    let file = match fs::File::open(p) {
        Ok(x) => x,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut s = String::new();
    file.take((max + 1) as u64)
        .read_to_string(&mut s)
        .map_err(|_| "读取暗房联动内容失败")?;
    if s.len() > max {
        return Err("暗房联动信息过大".into());
    }
    Ok(Some(s))
}
fn no_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x08000000);
}
fn locate() -> Res<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(custom) = std::env::var_os("CCRE_DARKTABLE_BIN") {
        let p = PathBuf::from(custom);
        if !p.is_absolute() {
            return Err("CCRE_DARKTABLE_BIN 必须指向 darktable 的 bin 目录绝对路径".into());
        }
        candidates.push(p);
    } else if let Some(p) = std::env::var_os("ProgramFiles") {
        candidates.push(PathBuf::from(p).join("darktable/bin"))
    }
    candidates
        .into_iter()
        .find(|p| {
            [
                "darktable.exe",
                "darktable-mcp.exe",
                "libdarktable.dll",
                "lua54.dll",
            ]
            .iter()
            .all(|name| p.join(name).is_file())
        })
        .ok_or("未找到带有 Lua 与 MCP 的 darktable 5.8.0，请检查 CCRE_DARKTABLE_BIN".into())
}
fn running() -> bool {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        System::Diagnostics::ToolHelp::*,
    };
    // Do not send commands to, close, or open a second copy of an unrelated GUI.
    unsafe {
        let handle = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if handle == INVALID_HANDLE_VALUE {
            return true;
        }
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut has = Process32FirstW(handle, &mut e) != 0;
        while has {
            let n = e
                .szExeFile
                .iter()
                .position(|&v| v == 0)
                .unwrap_or(e.szExeFile.len());
            if String::from_utf16_lossy(&e.szExeFile[..n]).eq_ignore_ascii_case("darktable.exe") {
                break;
            }
            has = Process32NextW(handle, &mut e) != 0;
        }
        CloseHandle(handle);
        has
    }
}
struct Snapshot {
    seq: u64,
    id: u64,
    file: PathBuf,
    stamp: (u64, String),
    history: History,
}
impl Snapshot {
    fn read(dir: &Path, seq: u64, id: u64) -> Res<Self> {
        let buf = small(&dir.join("snapshot"), 17 << 20)?.ok_or("正在更新暗房照片")?;
        let mut parts = buf.splitn(5, '\n');
        if parts.next().and_then(|x| x.parse::<u64>().ok()) != Some(seq)
            || parts.next().and_then(|x| x.parse::<u64>().ok()) != Some(id)
        {
            return Err("正在切换照片，请刷新".into());
        }
        let file = PathBuf::from(parts.next().ok_or("缺少照片路径")?);
        if !matches!(file.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)))
            || file
                .components()
                .any(|c| c == std::path::Component::ParentDir)
        {
            return Err("联动仅支持本机磁盘照片".into());
        }
        let file = media::local_file(&file, EXT).map_err(|_| "暗房原片离线或文件格式暂不支持")?;
        let stamp = media::stamp(&file)?;
        if stamp.0 == 0 || stamp.0 > 1024 * 1024 * 1024 {
            return Err("此原片为空或大于 1 GiB，已停止临时复制".into());
        }
        let order = parts.next().ok_or("缺少模块顺序")?;
        let history = History::parse(parts.next().ok_or("缺少历史记录")?.to_owned(), order)?;
        Ok(Self {
            seq,
            id,
            file,
            stamp,
            history,
        })
    }
    fn describe(&self) -> Value {
        json!({"seq":self.seq,"id":self.id,"state":"active","name":self.file.file_name().unwrap().to_string_lossy(),
            "history":self.history.end,"rgb":self.history.rgb,"replace":self.history.replace})
    }
}
struct Room {
    dir: PathBuf,
    bin: PathBuf,
    app: Child,
    start: Instant,
    beat: Instant,
    stop: Arc<AtomicBool>,
    status: Value,
    latest: Option<Arc<Snapshot>>,
    ready: Option<(u64, Recipe, Vec<u8>)>,
    request: u64,
    applying: bool,
}
impl Room {
    fn launch(root: &Path) -> Res<Self> {
        let bin = locate()?;
        let lua = root.join("ccre.lua");
        let dll = root.join("ccre-snapshot.dll");
        if !lua.is_file() || !dll.is_file() {
            return Err("联动组件缺失，请保持 CCRE 目录完整".into());
        }
        let isolated = std::env::args_os().any(|v| v == "--isolated-darktable");
        if !isolated && running() {
            return Err("darktable 已在独立运行。请先保存并正常关闭，再从 CCRE 启动联动。".into());
        }
        let parent = root.join("Data/Photo");
        fs::create_dir_all(&parent).map_err(|e| e.to_string())?;
        let dir = request_dir(&parent)?;
        write_file(&dir.join("session"), b"ccre")?;
        let mut gui = Command::new(bin.join("darktable.exe"));
        gui.arg("--luacmd")
            .arg("dofile(os.getenv('CCRE_LUA'))")
            .current_dir(&bin)
            .env("CCRE_LUA", lua)
            .env("CCRE_WIRE", dir.to_string_lossy().replace('\\', "/"))
            .env("CCRE_DLL", dll);
        if isolated {
            // Reproducible offline UI QA on this machine. Never fall back to a
            // real catalog for this launch option, even with a missing fixture.
            let sandbox = root.join("Data/QA");
            if !sandbox.join("conf/luarc").is_file() {
                return Err("没有隔离测试会话".into());
            }
            gui.env("TEMP", sandbox.join("temp"))
                .env("TMP", sandbox.join("temp"))
                .arg("--configdir")
                .arg(sandbox.join("conf"))
                .arg("--cachedir")
                .arg(sandbox.join("cache"))
                .arg("--tmpdir")
                .arg(sandbox.join("temp"))
                .arg("--library")
                .arg(sandbox.join("conf/library.db"))
                .env("CCRE_TEST_ROOM", &sandbox)
                .arg("--disable-opencl");
            for k in [
                "ui/show_welcome_screen=false",
                "show_splash_screen=false",
                "lua/script_manager/check_update=false",
                "write_sidecar_files=never",
                "plugins/ai/auto_check_updates=false",
                "database/create_snapshot=never",
            ] {
                gui.args(["--conf", k]);
            }
        }
        let app = gui.spawn().map_err(|e| format!("无法启动暗房 · {e}"))?;
        Ok(Self {
            dir,
            bin,
            app,
            start: Instant::now(),
            beat: Instant::now(),
            stop: Arc::new(AtomicBool::new(false)),
            status: json!({"state":"opening","seq":0}),
            latest: None,
            ready: None,
            request: 0,
            applying: false,
        })
    }
    fn update(&mut self) -> Res<Value> {
        if let Some(code) = self.app.try_wait().map_err(|e| e.to_string())? {
            self.latest = None;
            self.ready = None;
            let msg = if code.success() {
                "darktable 已关闭".to_string()
            } else {
                format!("darktable 意外退出或未能启动 · {code}")
            };
            self.status = json!({"state":"ended","message":msg});
            return Ok(self.status.clone());
        }
        if self.beat.elapsed().as_secs() >= 15 {
            write_file(
                &self.dir.join("lease"),
                self.start.elapsed().as_secs().to_string().as_bytes(),
            )?;
            self.beat = Instant::now();
        }
        let Some(value) = small(&self.dir.join("state"), 8192)? else {
            if self.status["state"] == "opening" && self.start.elapsed().as_secs() > 75 {
                return Err("暗房无响应，请检查 darktable 的启动提示或 Lua 支持".into());
            }
            return Ok(self.status.clone());
        };
        let mut lines = value.splitn(3, '\n');
        let seq = lines
            .next()
            .and_then(|n| n.parse::<u64>().ok())
            .ok_or("联动序号无效")?;
        if self.status["seq"].as_u64() == Some(seq) {
            return Ok(self.status.clone());
        }
        let state = lines.next().ok_or("连接状态无效")?;
        let text = lines.next().unwrap_or("");
        self.latest = None;
        self.ready = None;
        self.status = if state == "active" {
            let id = text.parse::<u64>().map_err(|_| "照片编号无效")?;
            match Snapshot::read(&self.dir, seq, id) {
                Ok(s) => {
                    let response = s.describe();
                    self.latest = Some(Arc::new(s));
                    response
                }
                Err(e) => json!({"state":"error","seq":seq,"message":e}),
            }
        } else {
            json!({"state":state,"seq":seq,"message":text})
        };
        Ok(self.status.clone())
    }
    fn checked(&mut self, seq: u64) -> Res<Arc<Snapshot>> {
        self.update()?;
        self.latest
            .clone()
            .filter(|s| s.seq == seq)
            .ok_or("暗房画面已变化，旧结果已丢弃".into())
    }
}
#[derive(Default)]
pub struct Link {
    room: Mutex<Option<Room>>,
    engine: Mutex<Worker>,
}
impl Link {
    pub fn start(&self, root: &Path) -> Res<Value> {
        let mut guard = broker(&self.room)?;
        if let Some(r) = guard.as_mut() {
            return r.update();
        }
        let room = Room::launch(root)?;
        let status = room.status.clone();
        *guard = Some(room);
        Ok(status)
    }
    pub fn status(&self, refresh: bool) -> Res<Value> {
        let mut guard = broker(&self.room)?;
        let Some(room) = guard.as_mut() else {
            return Ok(json!({"state":"offline"}));
        };
        if refresh {
            room.request += 1;
            write_file(&room.dir.join("sync"), room.request.to_string().as_bytes())?;
        }
        room.update()
    }
    fn check_current(&self, dir: &Path, seq: u64) -> Res<()> {
        let mut guard = broker(&self.room)?;
        let room = guard
            .as_mut()
            .filter(|r| r.dir == dir)
            .ok_or("会话已变化")?;
        room.checked(seq).map(|_| ())
    }
    pub fn apply(&self, seq: u64, params: Recipe) -> Res<Value> {
        params.validate()?;
        if !params.active() {
            return Err("配方为零，无需创建版本".into());
        }
        let (dir, number, src, recipe) = {
            let mut guard = broker(&self.room)?;
            let room = guard.as_mut().ok_or("没有连接暗房")?;
            let src = room.checked(seq)?;
            if room.applying {
                return Err("已经在创建版本，请稍候".into());
            }
            if media::stamp(&src.file)? != src.stamp {
                return Err("原片已更改，停止创建版本".into());
            }
            if !room
                .ready
                .as_ref()
                .is_some_and(|(v, p, _)| *v == seq && *p == params)
            {
                return Err("请先查看当前配方的清晰照片预览".into());
            }
            let (_, _, recipe) = room.ready.take().unwrap();
            room.request += 1;
            room.applying = true;
            (room.dir.clone(), room.request, src, recipe)
        };
        let id = src.id;
        let receipt = dir.join(format!("saved-{number}"));
        let filename = dir.join(format!("recipe-{number}.xmp"));
        let result = (|| {
            write_file(&filename, &recipe)?;
            write_file(
                &dir.join("request"),
                format!("{number}\n{seq}\n{id}").as_bytes(),
            )?;
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(25) {
                if let Ok(Some(s)) = small(&dir.join("result"), 8192) {
                    let mut fields = s.split('\n');
                    if fields.next().and_then(|x| x.parse().ok()) == Some(number) {
                        if fields.next() != Some("ok") {
                            return Err(fields.next().unwrap_or("创建版本失败").to_owned());
                        }
                        let version = fields.next().and_then(|v| v.parse::<u32>().ok());
                        let fresh = fields.next().and_then(|v| v.parse::<u64>().ok());
                        if version.is_none()
                            || !fresh.is_some_and(|n| n != id && n > 0)
                            || !small(&receipt, 17 << 20)
                                .ok()
                                .flatten()
                                .is_some_and(|data| src.history.verify(&data, params))
                        {
                            return Err("暗房已创建新版本，但回读的模块顺序或参数与预览不一致。请检查新版本后再操作。".into());
                        }
                        return Ok(json!({"version":version,"id":fresh}));
                    }
                }
                thread::sleep(Duration::from_millis(80));
            }
            let _ = fs::remove_file(dir.join("request"));
            Err("等待确认超时，未重试。请先在 darktable 查看是否已创建版本。".into())
        })();
        let _ = fs::remove_file(filename);
        let _ = fs::remove_file(receipt);
        if let Some(room) = broker(&self.room)?.as_mut().filter(|r| r.dir == dir) {
            room.applying = false;
        }
        result
    }
    pub fn disconnect(&self) -> Res<()> {
        let room = {
            let mut guard = broker(&self.room)?;
            if guard.as_ref().is_some_and(|r| r.applying) {
                return Err("正在确认版本，请稍候".into());
            }
            guard.take()
        };
        if let Some(room) = room {
            room.stop.store(true, Ordering::Relaxed);
            let _ = write_file(&room.dir.join("stop"), b"1");
            let mut engine = broker(&self.engine)?;
            if engine.folder == room.dir {
                *engine = Worker::default()
            }
            drop(engine);
            // This exact process-created UUID subdirectory contains only our
            // scratch copy, settings and messages. Never touch the user GUI.
            for attempt in 0..5 {
                match crate::cache::clear_photo(&room.dir, true) {
                    Ok(()) => return Ok(()),
                    Err(e) if attempt == 4 => {
                        return Err(format!("暗房已断开，工作副本未清理 · {e}"));
                    }
                    Err(_) => thread::sleep(Duration::from_millis(120)),
                }
            }
        }
        Ok(())
    }
}
