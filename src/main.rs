#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod window;
use ccre::{
    Res,
    analysis::{self, Progress, Report, Request},
    decode::{self, Lane},
    lut,
    media::{self, Clip, Input, Media},
    model,
    photo::Link,
    project,
};
use rfd::FileDialog;
use serde_json::Value;
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
};
use tauri::{
    Manager, State, WebviewWindow,
    ipc::{Channel, Response},
};
#[derive(Default)]
struct Session {
    next: AtomicU32,
    items: Mutex<HashMap<u32, Media>>,
    probe: Arc<Lane>,
    seek: Arc<Lane>,
    thumb: Arc<Lane>,
    neighbors: Arc<Lane>,
    play: Arc<Lane>,
    analysis: Arc<Lane>,
    shots: Arc<analysis::ShotResume>,
    compare: Arc<Lane>,
    library: Arc<Lane>,
}
impl Session {
    fn lane(&self, name: &str) -> Res<&Arc<Lane>> {
        match name {
            "probe" => Ok(&self.probe),
            "seek" => Ok(&self.seek),
            "play" => Ok(&self.play),
            "thumb" => Ok(&self.thumb),
            "neighbors" => Ok(&self.neighbors),
            "analysis" => Ok(&self.analysis),
            "compare" => Ok(&self.compare),
            "library" => Ok(&self.library),
            _ => Err("任务编号无效".into()),
        }
    }
    fn clip(&self, spec: Input) -> Res<Clip> {
        let info = self
            .items
            .lock()
            .map_err(|_| "素材库不可用")?
            .get(&spec.id)
            .cloned()
            .ok_or("请重新载入素材")?;
        Clip::new(info, spec)
    }
}
async fn worker<T: Send + 'static>(f: impl FnOnce() -> Res<T> + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| format!("后台任务异常退出 · {e}"))?
}
fn folder() -> Res<PathBuf> {
    let p = std::env::current_exe().map_err(|e| e.to_string())?;
    p.parent()
        .map(Path::to_path_buf)
        .ok_or("无法获取程序目录".into())
}
fn export_folder() -> PathBuf {
    folder().unwrap_or_default().join("Exports")
}
#[tauri::command]
fn bootstrap() -> Res<Value> {
    let files = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_file())
        .take(256)
        .collect::<Vec<PathBuf>>();
    Ok(
        serde_json::json!({"args":files,"decoder":media::binary().is_ok(),"version":env!("CARGO_PKG_VERSION")}),
    )
}
#[tauri::command]
async fn pick(window: WebviewWindow, kind: String) -> Res<Vec<PathBuf>> {
    worker(move || {
        let dialog = FileDialog::new().set_parent(&window);
        match kind.as_str() {
            "video" => Ok(dialog
                .set_title("导入电影")
                .add_filter("视频", media::EXTENSIONS)
                .pick_files()
                .unwrap_or_default()),
            "project" => Ok(dialog
                .set_title("打开 CCRE 工程")
                .add_filter("CCRE 工程", &["ccre"])
                .pick_file()
                .into_iter()
                .collect()),
            _ => Err("未知文件类型".into()),
        }
    })
    .await
}
#[tauri::command]
async fn inspect(session: State<'_, Session>, path: PathBuf, seq: u64) -> Res<Media> {
    let ticket = session.probe.begin(seq)?;
    let id = session.next.fetch_add(1, Ordering::Relaxed) + 1;
    let item = worker(move || media::inspect(&path, id, &ticket)).await?;
    let mut items = session.items.lock().map_err(|_| "素材库不可用")?;
    items.insert(id, item.clone());
    Ok(item)
}
#[tauri::command]
fn release(session: State<'_, Session>, id: u32) -> Res<()> {
    session
        .items
        .lock()
        .map_err(|_| "素材库不可用")?
        .remove(&id);
    session.shots.clear_for(id)
}
#[tauri::command]
fn cancel(session: State<'_, Session>, lane: String, seq: u64) -> Res<()> {
    session.lane(&lane)?.cancel(seq);
    Ok(())
}
#[tauri::command]
async fn still(
    session: State<'_, Session>,
    input: Input,
    time: f64,
    direction: i8,
    width: usize,
    lane: String,
    seq: u64,
) -> Res<Response> {
    let clip = session.clip(input)?;
    if !matches!(lane.as_str(), "seek" | "thumb" | "compare" | "library") {
        return Err("无效预览请求".into());
    }
    let ticket = session.lane(&lane)?.begin(seq)?;
    worker(move || {
        Ok(Response::new(
            decode::still(&clip, time, direction, width, &ticket)?.packet(),
        ))
    })
    .await
}
#[tauri::command]
async fn neighbors(
    session: State<'_, Session>,
    input: Input,
    time: f64,
    seq: u64,
    frames: Channel<Response>,
) -> Res<usize> {
    let ticket = session.neighbors.begin(seq)?;
    let clip = session.clip(input)?;
    worker(move || {
        decode::neighbors(&clip, time, &ticket, |p| {
            frames
                .send(Response::new(p.packet()))
                .map_err(|_| "预读已结束".into())
        })
    })
    .await
}
#[tauri::command]
async fn playback(
    session: State<'_, Session>,
    input: Input,
    start: f64,
    end: f64,
    width: usize,
    speed: f64,
    seq: u64,
    frames: Channel<Response>,
) -> Res<usize> {
    let clip = session.clip(input)?;
    let ticket = session.play.begin(seq)?;
    worker(move || {
        decode::playback(&clip, start, end, width, speed, &ticket, |f| {
            frames
                .send(Response::new(f.packet()))
                .map_err(|_| "播放器已关闭".into())
        })
    })
    .await
}
#[tauri::command]
async fn analyze(
    session: State<'_, Session>,
    request: Request,
    seq: u64,
    progress: Channel<Progress>,
) -> Res<Report> {
    let ticket = session.analysis.begin(seq)?;
    let clip = session.clip(request.input.clone())?;
    worker(move || {
        analysis::run(clip, request, &ticket, |p| {
            progress.send(p).map_err(|_| "分析窗口已关闭".into())
        })
    })
    .await
}
#[tauri::command]
async fn locate_shot(
    session: State<'_, Session>,
    input: Input,
    time: f64,
    bars: bool,
    extended: Option<bool>,
    seq: u64,
    progress: Channel<Progress>,
) -> Res<analysis::ShotWindow> {
    let ticket = session.analysis.begin(seq)?;
    let clip = session.clip(input)?;
    let shots = session.shots.clone();
    worker(move || {
        analysis::locate(
            clip,
            time,
            bars,
            extended.unwrap_or(false),
            &shots,
            &ticket,
            |p| progress.send(p).map_err(|_| "分析窗口已关闭".into()),
        )
    })
    .await
}
#[tauri::command]
async fn compare(a: Vec<model::Observation>, b: Vec<model::Observation>) -> Res<model::Paired> {
    worker(move || model::paired(&a, &b)).await
}
#[tauri::command]
async fn room(link: State<'_, Arc<Link>>, action: String, gpu: bool) -> Res<Value> {
    let link = link.inner().clone();
    worker(move || match action.as_str() {
        "connect" => link.start(&folder()?),
        "status" => link.status(false),
        "sync" => link.status(true),
        "warm" => link.warm(gpu).map(|_| Value::Null),
        "disconnect" => link.disconnect().map(|_| Value::Null),
        _ => Err("不支持的联动操作".into()),
    })
    .await
}
#[tauri::command]
async fn prove_photo(
    link: State<'_, Arc<Link>>,
    seq: u64,
    params: lut::Grade,
    tone: Option<[f64; 2]>,
    opacity: Option<u8>,
    width: u32,
    gpu: bool,
) -> Res<Response> {
    let link = link.inner().clone();
    let params = lut::Recipe {
        params,
        tone: tone.unwrap_or_default(),
        opacity: opacity.unwrap_or(100),
    };
    worker(move || link.preview(seq, params, width, gpu).map(Response::new)).await
}
#[tauri::command]
async fn create_version(
    link: State<'_, Arc<Link>>,
    seq: u64,
    params: lut::Grade,
    tone: Option<[f64; 2]>,
    opacity: Option<u8>,
) -> Res<Value> {
    let link = link.inner().clone();
    let params = lut::Recipe {
        params,
        tone: tone.unwrap_or_default(),
        opacity: opacity.unwrap_or(100),
    };
    worker(move || link.apply(seq, params)).await
}
#[tauri::command]
async fn open_project(path: PathBuf) -> Res<Value> {
    worker(move || project::open(&path)).await
}
#[tauri::command]
async fn export_file(window: WebviewWindow, export: project::Export) -> Res<Option<PathBuf>> {
    worker(move || {
        let safe: String = export
            .title
            .chars()
            .map(|c| {
                if c.is_control() || "\\/:*?\"<>|".contains(c) {
                    '_'
                } else {
                    c
                }
            })
            .take(72)
            .collect();
        let (ext, text) = export.encode()?;
        let dir = export_folder();
        if !dir.exists() {
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        }
        let d = FileDialog::new()
            .set_parent(&window)
            .set_title("另存为")
            .set_directory(&dir)
            .add_filter(ext.to_uppercase(), &[ext])
            .set_file_name(format!("{}.{}", safe.trim_matches([' ', '.']), ext));
        let Some(mut path) = d.save_file() else {
            return Ok(None);
        };
        if path.extension().is_none() {
            path.set_extension(ext);
            if path.exists() {
                return Err("文件已存在，请选择新的名称".into());
            }
        }
        project::save(&path, ext, &text)?;
        Ok(Some(path))
    })
    .await
}
fn main() {
    let cache = ccre::cache::Runtime::begin().expect("无法打开 CCRE 数据目录");
    let (browser_tx, browser_rx) = std::sync::mpsc::sync_channel(1);
    let app = tauri::Builder::default()
        .manage(Session::default())
        .manage(Arc::new(Link::default()))
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            room,
            prove_photo,
            create_version,
            pick,
            inspect,
            release,
            cancel,
            still,
            neighbors,
            playback,
            analyze,
            locate_shot,
            compare,
            open_project,
            export_file
        ])
        .setup(move |app| {
            let dir = std::env::current_exe()?
                .parent()
                .unwrap()
                .join("Data")
                .join("WebView");
            fs::create_dir_all(&dir)?;
            let cfg = &app.config().app.windows[0];
            let win = tauri::WebviewWindowBuilder::from_config(app, cfg)?
                .data_directory(dir)
                .on_navigation(|url| {
                    matches!(url.host_str(), Some("tauri.localhost")) || url.scheme() == "tauri"
                })
                .build()?;
            window::set_icons(&win);
            // Hold only a wait handle. Never terminate the browser or touch another profile.
            win.with_webview(move |view| {
                let _ = browser_tx.send(window::browser_handle(view));
            })?;
            let window = win.clone();
            win.on_window_event(move |event| {
                if matches!(event, tauri::WindowEvent::ScaleFactorChanged { .. }) {
                    window::set_icons(&window)
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("CCRE 无法启动");
    let code = app.run_return(|app, event| {
        if matches!(
            event,
            tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit
        ) {
            let s = app.state::<Session>();
            let _ = app.state::<Arc<Link>>().disconnect();
            for lane in [
                &s.probe,
                &s.seek,
                &s.play,
                &s.thumb,
                &s.neighbors,
                &s.analysis,
                &s.compare,
                &s.library,
            ] {
                lane.shutdown();
            }
        }
    });
    if let Err(e) = cache.finish(|| {
        browser_rx
            .try_recv()
            .ok()
            .flatten()
            .is_some_and(window::browser_stopped)
    }) {
        eprintln!("退出时部分缓存未清理 · {e}");
    }
    std::process::exit(code);
}
