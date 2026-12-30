//! One read-only darktable worker per link. Paths and sidecars are confined
//! to scratch storage. Requests are serialized, never stacked on an imgid.
use super::{Link, Snapshot, broker, no_console, request_dir, write_file};
use crate::{Res, lut::Recipe, media};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

struct Rpc {
    process: Child,
    stopped: Arc<AtomicBool>,
    input: Option<mpsc::SyncSender<Vec<u8>>>,
    output: mpsc::Receiver<Res<Vec<u8>>>,
    serial: u32,
    gpu: bool,
    native: bool,
    loaded: Option<u64>,
}
fn native_frame(r: &mut impl Read, opening: bool) -> Res<Vec<u8>> {
    let mut buf = vec![0; 16];
    r.read_exact(&mut buf)
        .map_err(|_| "本机显影进程没有返回完整的帧头")?;
    let w = u32::from_le_bytes(buf[8..12].try_into().unwrap());
    let h = u32::from_le_bytes(buf[12..16].try_into().unwrap());
    if &buf[..4] != b"CCR1"
        || buf[4] > 1
        || buf[5..8] != [0; 3]
        || if opening {
            w != 0 || h != 0
        } else {
            w == 0 || h == 0 || w > 1920 || h > 1920
        }
    {
        return Err("本机显影返回的画幅或模式不正确".into());
    }
    buf.resize(16 + (4 * w * h) as usize, 0);
    r.read_exact(&mut buf[16..])
        .map_err(|_| "照片预览传输中断")?;
    Ok(buf)
}
fn rpc_pipe(
    native: bool,
    mut writer: impl Write,
    reader: impl Read,
    recv: mpsc::Receiver<Vec<u8>>,
    send: mpsc::SyncSender<Res<Vec<u8>>>,
) {
    let mut reader = BufReader::with_capacity(1 << 16, reader);
    for msg in recv {
        let mut exchange = || -> Res<Vec<u8>> {
            if native && msg.is_empty() {
                return native_frame(&mut reader, true);
            }
            writer
                .write_all(&msg)
                .and_then(|_| writer.write_all(b"\n"))
                .and_then(|_| writer.flush())
                .map_err(|_| "darktable 渲染进程已关闭")?;
            if native {
                return native_frame(&mut reader, false);
            }
            for _ in 0..32 {
                let mut line = Vec::new();
                let count = reader
                    .by_ref()
                    .take(32 << 20)
                    .read_until(b'\n', &mut line)
                    .map_err(|_| "读取暗房预览失败")?;
                if count == 0 || line.last() != Some(&b'\n') {
                    return Err("darktable 响应中断或过大".into());
                }
                if line.first() == Some(&b'{') {
                    return Ok(line);
                }
            }
            Err("无法读取 darktable 的有效响应".into())
        };
        let result = exchange();
        let failed = result.is_err();
        if send.send(result).is_err() || failed {
            break;
        }
    }
}
impl Rpc {
    fn start(
        folder: &Path,
        cache: &Path,
        bin: &Path,
        gpu: bool,
        stopped: Arc<AtomicBool>,
    ) -> Res<Self> {
        for d in [
            folder.join("settings"),
            folder.join("temp"),
            cache.to_owned(),
        ] {
            fs::create_dir_all(&d).map_err(|e| e.to_string())?
        }
        let mut cmd = Command::new(bin.join("darktable-mcp.exe"));
        no_console(&mut cmd);
        cmd.args([
            "--read-only",
            "--core",
            "--library",
            ":memory:",
            "--configdir",
        ])
        .arg(folder.join("settings"))
        .arg("--cachedir")
        .arg(cache)
        .arg("--tmpdir")
        .arg(folder.join("temp"))
        .env("TMP", folder.join("temp"))
        .env("TEMP", folder.join("temp"))
        .env("OMP_NUM_THREADS", "8")
        .current_dir(folder);
        for k in [
            "write_sidecar_files=never",
            "show_splash_screen=false",
            "ui/show_welcome_screen=false",
            "plugins/ai/auto_check_updates=false",
            "lua/script_manager/check_update=false",
            "worker_threads=4",
            "plugins/imageio/format/png/bpp=8",
            "plugins/imageio/format/png/compression=1",
            "database/create_snapshot=never",
        ] {
            cmd.args(["--conf", k]);
        }
        if gpu {
            cmd.args([
                "--conf",
                "clplatform_amdacceleratedparallelprocessing=true",
                "--conf",
                "opencl=true",
            ]);
        } else {
            cmd.args(["--disable-opencl", "--conf", "opencl=false"]);
        }
        let mut server = Self::spawn(&mut cmd, gpu, stopped, false)?;
        let init=server.call("initialize",json!({"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"CCRE","version":"0.1"}}),120)?;
        if init["serverInfo"]["name"] != "darktable-mcp" {
            return Err("本机渲染组件版本不匹配".into());
        }
        Ok(server)
    }
    fn start_native(folder: &Path, bin: &Path, gpu: bool, stopped: Arc<AtomicBool>) -> Res<Self> {
        let parent = folder.parent().ok_or("缺少预览工作目录")?;
        let exe = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name("ccre-preview.exe");
        let mut cmd = Command::new(exe);
        no_console(&mut cmd);
        cmd.current_dir(parent)
            .arg(bin.to_string_lossy().replace('/', "\\"))
            .arg(folder.file_name().ok_or("预览会话无效")?)
            .arg(if gpu { "opencl" } else { "cpu" })
            .env("TEMP", folder.join("temp"))
            .env("TMP", folder.join("temp"))
            .env("APPDATA", folder.join("settings"))
            .env("LOCALAPPDATA", folder.join("settings"))
            .env("HOME", folder)
            .env("USERPROFILE", folder)
            .env("OMP_NUM_THREADS", "8");
        let mut server = Self::spawn(&mut cmd, gpu, stopped, true)?;
        let header = server.exchange(vec![], if gpu { 120 } else { 25 })?;
        if (header[4] != 0) != gpu {
            return Err("暗房加速方式不匹配".into());
        }
        Ok(server)
    }
    fn spawn(cmd: &mut Command, gpu: bool, stopped: Arc<AtomicBool>, native: bool) -> Res<Self> {
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("无法启动本机 darktable 渲染进程 · {e}"))?;
        let writer = child.stdin.take().ok_or("缺少渲染输入")?;
        let reader = child.stdout.take().ok_or("缺少渲染输出")?;
        let (tx, rx) = mpsc::sync_channel(1);
        let (reply, result) = mpsc::sync_channel(1);
        thread::spawn(move || rpc_pipe(native, writer, reader, rx, reply));
        Ok(Self {
            process: child,
            stopped,
            input: Some(tx),
            output: result,
            serial: 0,
            gpu,
            native,
            loaded: None,
        })
    }
    fn exchange(&mut self, message: Vec<u8>, timeout: u64) -> Res<Vec<u8>> {
        self.input
            .as_ref()
            .ok_or("渲染服务不可用")?
            .send(message)
            .map_err(|_| "渲染进程已退出")?;
        let start = Instant::now();
        loop {
            if self.stopped.load(Ordering::Relaxed) {
                return Err("联动已断开".into());
            }
            let data = match self.output.recv_timeout(Duration::from_millis(150)) {
                Ok(x) => x?,
                Err(mpsc::RecvTimeoutError::Timeout) if start.elapsed().as_secs() < timeout => {
                    continue;
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    return Err("等待照片处理超时，建议关闭照片 OpenCL 后重试".into());
                }
                _ => return Err("暗房预览服务中断，请重试".into()),
            };
            return Ok(data);
        }
    }
    fn call(&mut self, method: &str, params: Value, timeout: u64) -> Res<Value> {
        self.serial += 1;
        let req = json!({"jsonrpc":"2.0","id":self.serial,"method":method,"params":params});
        let data = self.exchange(req.to_string().into_bytes(), timeout)?;
        let mut value: Value = serde_json::from_slice(&data).map_err(|_| "无法识别暗房答复")?;
        if value["id"] != self.serial {
            return Err("暗房回复次序不一致，已丢弃结果".into());
        }
        if !value["error"].is_null() || value["result"]["isError"] == true {
            let why = value["error"]["message"]
                .as_str()
                .or_else(|| value["result"]["content"][0]["text"].as_str())
                .unwrap_or("请检查 RAW 或编辑记录");
            return Err(format!(
                "darktable · {}",
                why.chars().take(210).collect::<String>()
            ));
        }
        Ok(value["result"].take())
    }
    fn render_native(
        &mut self,
        s: &Snapshot,
        path: &Path,
        params: Recipe,
        width: u32,
    ) -> Res<Vec<u8>> {
        let (priority, enabled, grade) = s.history.layer(params);
        let ext = path
            .extension()
            .and_then(|x| x.to_str())
            .ok_or("照片扩展名无效")?;
        let msg = format!(
            "{} {} {} {} {} {} {} {}",
            s.seq,
            width,
            s.history.end + 1,
            priority,
            enabled as u8,
            ext,
            crate::lut::parameters(grade),
            grade.opacity
        );
        let data = self.exchange(msg.into_bytes(), 45)?;
        if (data[4] != 0) != self.gpu
            || data[8..16]
                .chunks_exact(4)
                .any(|v| u32::from_le_bytes(v.try_into().unwrap()) > width)
        {
            return Err("暗房返回的照片与请求不符".into());
        }
        self.loaded = Some(s.seq);
        Ok(data)
    }
    fn render(&mut self, path: &Path, width: u32) -> Res<Vec<u8>> {
        let v=self.call("tools/call",json!({"name":"render","arguments":{"input":{"path":path},"width":width,"height":width}}),45)?;
        let data = v["content"]
            .as_array()
            .and_then(|a| a.iter().find(|x| x["type"] == "image"))
            .and_then(|x| x["data"].as_str())
            .ok_or("暗房没有返回图像")?;
        let bytes = STANDARD.decode(data).map_err(|_| "暗房图像编码无效")?;
        if !bytes.starts_with(b"\x89PNG\r\n\x1a\n")
            || bytes.len() < 32
            || bytes[16..24].chunks_exact(4).any(|x| {
                let len = u32::from_be_bytes(x.try_into().unwrap());
                len == 0 || len > width
            })
        {
            return Err("暗房返回的图像格式或尺寸不符".into());
        }
        Ok(bytes)
    }
}
impl Drop for Rpc {
    fn drop(&mut self) {
        self.input.take();
        for _ in 0..16 {
            if self.process.try_wait().ok().flatten().is_some() {
                return;
            }
            thread::sleep(Duration::from_millis(15));
        }
        if self.process.try_wait().ok().flatten().is_none() {
            let _ = self.process.kill();
            let _ = self.process.wait();
        }
    }
}
#[derive(Default)]
pub(super) struct Worker {
    rpc: Option<Rpc>,
    compatibility: bool,
    pub(super) folder: PathBuf,
    image: Option<(u64, PathBuf)>,
}
fn sidecar(file: &Path) -> PathBuf {
    file.with_file_name(format!(
        "{}.xmp",
        file.file_name().unwrap().to_string_lossy()
    ))
}
impl Worker {
    fn connect(&mut self, dir: &Path, bin: &Path, gpu: bool, stop: Arc<AtomicBool>) -> Res<()> {
        if dir != self.folder {
            *self = Self::default();
            self.folder = dir.to_owned();
        }
        if self.rpc.as_ref().is_some_and(|v| v.gpu == gpu) {
            return Ok(());
        }
        self.rpc = None;
        let parent = dir.parent().ok_or("缓存目录不可用")?;
        // Separate process configurations prevent a stale .lock from affecting a restart.
        let work = request_dir(dir)?;
        let cache = parent.join("Kernels");
        if !self.compatibility {
            for sub in [work.join("settings"), work.join("temp"), cache.clone()] {
                fs::create_dir_all(sub).map_err(|e| e.to_string())?;
            }
            match Rpc::start_native(&work, bin, gpu, stop.clone()) {
                Ok(engine) => {
                    self.rpc = Some(engine);
                    return Ok(());
                }
                Err(e) if stop.load(Ordering::Relaxed) => return Err(e),
                Err(e) => {
                    self.compatibility = true;
                    eprintln!("快速显影不可用，切换兼容模式 · {e}");
                }
            }
        }
        self.rpc = Some(Rpc::start(&request_dir(dir)?, &cache, bin, gpu, stop)?);
        Ok(())
    }
    fn prepare(&mut self, s: &Snapshot) -> Res<PathBuf> {
        if media::stamp(&s.file)? != s.stamp {
            return Err("原片已在外部更改，请重新同步".into());
        }
        if let Some((key, copy)) = &self.image {
            if *key == s.seq {
                return Ok(copy.clone());
            }
            // Only copies created by prepare in this link's private folder.
            for p in [sidecar(copy), copy.clone()] {
                if p.is_file() {
                    fs::remove_file(p).map_err(|e| format!("临时副本仍被占用 · {e}"))?
                }
            }
            self.image = None;
        }
        let ext = s
            .file
            .extension()
            .and_then(|e| e.to_str())
            .ok_or("原片格式无效")?;
        let copy = self.folder.join(format!("image-{}.{}", s.seq, ext));
        let mut input = fs::File::open(&s.file).map_err(|e| format!("无法打开原片 · {e}"))?;
        let mut target = fs::File::create_new(&copy).map_err(|e| e.to_string())?;
        let copied = std::io::copy(&mut input, &mut target);
        drop(target);
        if copied.as_ref().ok() != Some(&s.stamp.0)
            || media::stamp(&s.file).ok() != Some(s.stamp.clone())
        {
            let _ = fs::remove_file(&copy);
            return Err("无法获得一致的原片副本，请检查空间或重新同步".into());
        }
        self.image = Some((s.seq, copy.clone()));
        Ok(copy)
    }
}
impl Link {
    pub fn warm(&self, gpu: bool) -> Res<()> {
        let (dir, bin, stop) = broker(&self.room)?
            .as_ref()
            .map(|v| (v.dir.clone(), v.bin.clone(), v.stop.clone()))
            .ok_or("请先连接 darktable")?;
        let mut stage = broker(&self.engine)?;
        if broker(&self.room)?.as_ref().is_none_or(|r| r.dir != dir) {
            return Err("联动已结束".into());
        }
        stage.connect(&dir, &bin, gpu, stop)
    }
    pub fn preview(&self, seq: u64, params: Recipe, width: u32, gpu: bool) -> Res<Vec<u8>> {
        params.validate()?;
        if ![480, 640, 960, 1440, 1920].contains(&width) {
            return Err("无效预览尺寸".into());
        }
        let now = Instant::now();
        let (dir, bin, s, stop) = {
            let mut guard = broker(&self.room)?;
            let r = guard.as_mut().ok_or("暗房未连接")?;
            (
                r.dir.clone(),
                r.bin.clone(),
                r.checked(seq)?,
                r.stop.clone(),
            )
        };
        let mut stage = broker(&self.engine)?;
        self.check_current(&dir, seq)?;
        stage.connect(&dir, &bin, gpu, stop.clone())?;
        self.check_current(&dir, seq)?;
        let file = stage.prepare(&s)?;
        let side = sidecar(&file);
        let rpc = stage.rpc.as_ref().ok_or("本机渲染组件未连接")?;
        let native = rpc.native;
        let preload = native && rpc.loaded != Some(seq);
        let full = width >= 960;
        let mut xmp = if full || preload || !native {
            s.history.compose(params)?
        } else {
            Vec::new()
        };
        let restore = preload && !params.active();
        if restore {
            write_file(&side, &s.history.with_overlay(s.history.layer(params).2)?)?;
        } else if !xmp.is_empty() {
            write_file(&side, &xmp)?;
        }
        let t = Instant::now();
        let rpc = stage.rpc.as_mut().ok_or("本机渲染组件未连接")?;
        let frame = if native {
            let result = rpc.render_native(&s, &file, params, width);
            if restore {
                write_file(&side, &xmp)?;
            }
            match result {
                Ok(data) => Ok(data),
                Err(err) if !stop.load(Ordering::Relaxed) => {
                    // One fallback for this link. Never restart an invalid
                    // native pipe on every input event.
                    eprintln!("快速显影已中断，转用兼容模式 · {err}");
                    stage.rpc = None;
                    stage.compatibility = true;
                    self.check_current(&dir, seq)?;
                    if xmp.is_empty() {
                        xmp = s.history.compose(params)?;
                        write_file(&side, &xmp)?;
                    }
                    stage.connect(&dir, &bin, gpu, stop)?;
                    stage
                        .rpc
                        .as_mut()
                        .ok_or("兼容模式不可用")?
                        .render(&file, width)
                }
                Err(e) => Err(e),
            }
        } else {
            rpc.render(&file, width)
        };
        let frame = match frame {
            Ok(data) => data,
            Err(e) => {
                stage.rpc = None;
                return Err(e);
            }
        };
        let render_ms = t.elapsed().as_millis() as u32;
        if media::stamp(&s.file)? != s.stamp {
            return Err("照片文件已变化，请刷新联动".into());
        }
        let mut guard = broker(&self.room)?;
        let r = guard
            .as_mut()
            .filter(|r| r.dir == dir)
            .ok_or("联动已结束")?;
        r.checked(seq)?;
        if width >= 960 && params.active() {
            r.ready = Some((seq, params, xmp));
        } else {
            r.ready = None
        }
        let mut bytes = Vec::with_capacity(frame.len() + 8);
        bytes.extend_from_slice(&(now.elapsed().as_millis() as u32).to_le_bytes());
        bytes.extend_from_slice(&render_ms.to_le_bytes());
        bytes.extend_from_slice(&frame);
        Ok(bytes)
    }
}
