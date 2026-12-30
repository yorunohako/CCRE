use crate::{
    Res,
    decode::{Ticket, process},
};
use regex::Regex;
use serde::{Deserialize, Serialize};
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, UNIX_EPOCH},
};

pub const EXTENSIONS: &[&str] = &[
    "mkv", "mp4", "mov", "m4v", "avi", "ts", "m2ts", "mts", "webm", "mxf", "mpg", "mpeg",
];
pub fn binary() -> Res<PathBuf> {
    let file = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = file.parent().ok_or("程序目录不可用")?;
    let local = dir.join("ffmpeg.exe");
    if local.is_file() {
        return Ok(local);
    }
    if let Some(v) = std::env::var_os("CCRE_FFMPEG") {
        let path = PathBuf::from(v);
        if path.is_absolute() && path.is_file() {
            return Ok(path);
        }
    }
    Err("找不到本机视频解码器，请将 ffmpeg.exe 与 CCRE.exe 放在同一个文件夹".into())
}
pub fn ff() -> Res<Command> {
    let mut cmd = Command::new(binary()?);
    #[cfg(windows)]
    cmd.creation_flags(0x08000000);
    cmd.args([
        "-nostdin",
        "-hide_banner",
        "-nostats",
        "-protocol_whitelist",
        "file,pipe",
        "-copyts",
        "-start_at_zero",
        "-max_alloc",
        "536870912",
    ]);
    Ok(cmd)
}
pub fn input(cmd: &mut Command, path: &Path) {
    cmd.arg("-noautorotate").arg("-i").arg(path).args([
        "-map",
        "0:V:0",
        "-an",
        "-sn",
        "-dn",
        "-map_metadata",
        "-1",
        "-map_chapters",
        "-1",
        "-filter_threads",
        "2",
    ]);
}
pub fn local_file(path: &Path, extensions: &[&str]) -> Res<PathBuf> {
    let s = path.to_string_lossy();
    if !path.is_absolute() || s.starts_with("\\\\") || s.starts_with("//") {
        return Err("仅支持本机绝对路径".into());
    }
    let e = path
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !extensions.contains(&e.as_str()) {
        return Err("请使用已下载完成的本地视频或对应的工程文件".into());
    }
    if !path.is_file() {
        return Err("找不到文件，请重新定位素材".into());
    }
    Ok(path.to_owned())
}
pub fn stamp(path: &Path) -> Res<(u64, String)> {
    let m = fs::metadata(path).map_err(|_| "无法读取原文件，请检查路径")?;
    let time = m
        .modified()
        .map_err(|e| e.to_string())?
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?;
    Ok((m.len(), time.as_nanos().to_string()))
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Media {
    pub id: u32,
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub modified: String,
    pub width: usize,
    pub height: usize,
    pub sar: f64,
    pub rotate: i32,
    pub fps: f64,
    pub rate: String,
    pub duration: f64,
    pub first: f64,
    pub codec: String,
    pub format: String,
    pub matrix: String,
    pub primaries: String,
    pub transfer: String,
    pub range: String,
    pub dolby: Option<String>,
    pub profile: String,
    pub notice: String,
    pub hw: bool,
}
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Input {
    pub id: u32,
    pub profile: String,
    pub range: String,
    pub gpu: bool,
}
#[derive(Clone)]
pub struct Clip {
    pub info: Media,
    pub input: Input,
}
impl Clip {
    pub fn new(info: Media, input: Input) -> Res<Self> {
        if input.id != info.id
            || !["sdr", "pq", "hlg", "601", "pal", "dv5"].contains(&input.profile.as_str())
            || !["limited", "full"].contains(&input.range.as_str())
        {
            return Err("色彩标记不完整，请指定输入色彩空间和信号范围".into());
        }
        if (info.dolby.is_some() && input.profile != info.profile)
            || (input.profile == "dv5"
                && (info.dolby.as_deref() != Some("5.0") || input.range != "full"))
        {
            return Err("杜比视界素材只允许已识别的兼容基底".into());
        }
        let clip = Self { info, input };
        clip.check()?;
        Ok(clip)
    }
    pub fn check(&self) -> Res<()> {
        let (n, t) = stamp(&self.info.path)?;
        if n != self.info.size || t != self.info.modified {
            return Err("素材已变更，请重新导入后继续".into());
        }
        Ok(())
    }
    pub fn dimensions(&self, max_w: usize, max_h: usize) -> (usize, usize) {
        let m = &self.info;
        let mut ratio = m.width as f64 * m.sar / m.height as f64;
        if m.rotate.abs() == 90 {
            ratio = 1. / ratio;
        }
        let w = ((max_h as f64 * ratio).min(max_w as f64) * 0.5).round() as usize * 2;
        let h = ((max_w as f64 / ratio).min(max_h as f64) * 0.5).round() as usize * 2;
        (w.max(4), h.max(4))
    }
    pub fn filter(&self, width: usize, height: usize, hw: bool, deep: bool) -> String {
        let mut s = String::new();
        if hw {
            s.push_str(if self.info.format.contains("10") {
                "hwdownload,format=p010le,format=yuv420p10le,"
            } else {
                "hwdownload,format=nv12,format=yuv420p,"
            });
        }
        let (w, h) = if self.info.rotate.abs() == 90 {
            (height, width)
        } else {
            (width, height)
        };
        let range = &self.input.range;
        s.push_str(&format!("zscale=w={w}:h={h}:f=bilinear:rin={range}"));
        if self.input.profile == "dv5" {
            s.push_str(":r=full,format=yuv444p16le,setsar=1");
            return s;
        }
        let matrix = if self.info.format.starts_with("gbr") || self.info.format.starts_with("rgb") {
            "gbr"
        } else {
            match self.input.profile.as_str() {
                "601" => "6",
                "pal" => "5",
                "pq" | "hlg" => "9",
                _ => "1",
            }
        };
        match self.input.profile.as_str() {
            "pq" | "hlg" => {
                let t = if self.input.profile == "pq" { 16 } else { 18 };
                s.push_str(&format!(":tin={t}:pin=9:min={matrix}:t=linear:npl=100,format=gbrpf32le,zscale=p=709,tonemap=mobius:param=0.3:desat=0:peak=10,zscale=t=iec61966-2-1:m=gbr:r=full"));
            }
            "601" | "pal" => {
                let p = if self.input.profile == "601" { 6 } else { 5 };
                s.push_str(&format!(
                    ":pin={p}:tin=1:min={matrix}:t=1:p=709:m=gbr:r=full"
                ));
            }
            _ => s.push_str(&format!(":min={matrix}:m=gbr:r=full")),
        }
        s.push_str(if deep {
            ",format=gbrp16le"
        } else {
            ",format=gbrp"
        });
        s.push_str(match self.info.rotate {
            90 => ",transpose=cclock",
            -90 => ",transpose=clock",
            180 | -180 => ",hflip,vflip",
            _ => "",
        });
        s.push_str(",setsar=1");
        s
    }
}

fn field(line: &str, key: &str) -> String {
    line.split_whitespace()
        .find_map(|x| x.strip_prefix(key))
        .unwrap_or("unknown")
        .to_string()
}
fn cap<'a>(log: &'a str, re: &str) -> Option<&'a str> {
    Regex::new(re)
        .expect("static regex")
        .captures(log)?
        .get(1)
        .map(|x| x.as_str())
}
fn ratio(s: &str) -> Option<f64> {
    let (a, b) = s.split_once('/')?;
    let f = a.parse::<f64>().ok()? / b.parse::<f64>().ok()?;
    (f.is_finite() && f > 0.).then_some(f)
}
pub fn inspect(path: &Path, id: u32, ticket: &Ticket) -> Res<Media> {
    let path = local_file(path, EXTENSIONS)?;
    let (size, modified) = stamp(&path)?;
    if size == 0 {
        return Err("文件为空或尚未下载完成".into());
    }
    let mut cmd = ff()?;
    cmd.args(["-threads", "4"]);
    input(&mut cmd, &path);
    cmd.args([
        "-vf",
        "showinfo=checksum=0",
        "-frames:v",
        "1",
        "-f",
        "null",
        "-",
    ]);
    let (_, log) = process(cmd, ticket, Duration::from_secs(30), |_, _, _| Ok(()))?;
    let mut media = parse(&log, path, id)?;
    media.size = size;
    media.modified = modified;
    Ok(media)
}
pub fn parse(log: &str, path: PathBuf, id: u32) -> Res<Media> {
    let lines = log.lines();
    let v = lines
        .clone()
        .find(|s| {
            s.trim_start().starts_with("Stream #0:")
                && s.contains("Video:")
                && !s.contains("attached pic")
        })
        .ok_or("没有可解码的视频轨")?;
    let codec = cap(v, r"Video:\s*([^\s,]+)")
        .unwrap_or("unknown")
        .to_owned();
    let cfg = lines
        .clone()
        .find(|x| x.contains("showinfo") && x.contains("config in time_base"))
        .ok_or("没有视频帧信息")?;
    let first_frame = lines
        .clone()
        .find(|x| x.contains("showinfo") && x.contains("pts_time:") && x.contains("fmt:"))
        .ok_or("无法读取首帧")?;
    let col = lines
        .clone()
        .find(|x| x.contains("showinfo") && x.contains("color_range:"))
        .unwrap_or("");
    let matrix = field(col, "color_space:");
    let primaries = field(col, "color_primaries:");
    let transfer = field(col, "color_trc:");
    let range = match field(col, "color_range:").as_str() {
        "tv" => "limited",
        "pc" => "full",
        _ => "unknown",
    }
    .to_string();
    let format = field(first_frame, "fmt:");
    let size = field(first_frame, "s:");
    let (width, height) = size
        .split_once('x')
        .and_then(|(w, h)| Some((w.parse::<usize>().ok()?, h.parse::<usize>().ok()?)))
        .ok_or("视频尺寸无效")?;
    if !(16..=16384).contains(&width) || !(16..=16384).contains(&height) {
        return Err("不支持此视频尺寸".into());
    }
    let sar = ratio(&field(first_frame, "sar:")).unwrap_or(1.);
    if !(0.02..=50.).contains(&sar) {
        return Err("像素宽高比无效".into());
    }
    let rate = cap(cfg, r"frame_rate:\s*(\d+/\d+)")
        .unwrap_or("0/0")
        .to_string();
    let fps = ratio(&rate)
        .or_else(|| cap(v, r"([\d.]+) fps").and_then(|s| s.parse().ok()))
        .ok_or("视频未声明可用帧率")?;
    if !(0.1..=480.).contains(&fps) {
        return Err("无法识别帧率".into());
    }
    let t = cap(log, r"(?m)^\s*Duration: (\d+:\d+:\d+(?:\.\d+)?)")
        .ok_or("无法取得文件时长，请确认下载完成")?;
    let duration = t
        .split(':')
        .fold(0., |a, z| a * 60. + z.parse::<f64>().unwrap_or(0.));
    if !(0.001..=604800.).contains(&duration) {
        return Err("文件时长无效".into());
    }
    let first = cap(first_frame, r"pts_time:\s*([-\d.e+]+)")
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.)
        .max(0.);
    let rot = cap(log, r"rotation of ([-\d.]+) degrees")
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.);
    let rotate = rot.round() as i32;
    if !matches!(rotate, -180 | -90 | 0 | 90 | 180) {
        return Err("暂不支持非直角旋转视频".into());
    }
    let mut notice = vec![];
    let mut dolby = None;
    let mut profile = match (matrix.as_str(), primaries.as_str(), transfer.as_str()) {
        ("bt2020nc", "bt2020", "smpte2084") => "pq",
        ("bt2020nc", "bt2020", "arib-std-b67") => "hlg",
        ("bt709" | "gbr", "bt709", "bt709" | "iec61966-2-1") => "sdr",
        ("smpte170m", "smpte170m", "smpte170m" | "bt709") => "601",
        ("bt470bg", "bt470bg", "bt709" | "smpte170m") => "pal",
        _ => "unknown",
    };
    if let Some(line) = lines
        .clone()
        .find(|l| l.contains("DOVI configuration record"))
    {
        let pr = cap(line, r"profile: (\d+)").unwrap_or("?");
        let id = cap(line, r"compatibility id: (\d+)").unwrap_or("?");
        profile = match (pr, id, profile) {
            ("5", "0", _)
                if line.contains("rpu flag: 1, el flag: 0, bl flag: 1,")
                    && format == "yuv420p10le"
                    && range == "full"
                    && rotate == 0 =>
            {
                crate::dolby::Transform::parse(log)?;
                "dv5"
            }
            ("7" | "8", "1" | "6", "pq") => "pq",
            ("8", "4", "hlg") => "hlg",
            ("8", "2", "sdr") => "sdr",
            _ => {
                return Err(format!(
                    "Dolby Vision {pr}.{id} 无已验证的兼容基底，已停止分析，避免错误颜色"
                ));
            }
        };
        dolby = Some(format!("{pr}.{id}"));
        if profile == "dv5" {
            notice.push(
                "杜比视界 5.0 · 按帧读取 RPU 多项式与矩阵，统一映射为 SDR，未模拟指定显示设备",
            );
        } else {
            notice.push("仅使用杜比视界兼容基底，未应用动态元数据或增强层");
        }
    } else if log.contains("Dolby Vision RPU") || v.contains("dvhe") || v.contains("dvh1") {
        return Err("无法确认杜比视界兼容基底".into());
    }
    if profile == "unknown" {
        notice.push("色彩标签不完整或不受支持，请手动指定输入解释");
    }
    if range == "unknown" {
        notice.push("请确认全范围或限幅");
    }
    let hw = matches!(codec.as_str(), "h264" | "hevc" | "av1" | "vp9")
        && matches!(format.as_str(), "yuv420p" | "yuv420p10le");
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    Ok(Media {
        id,
        name,
        path,
        size: 0,
        modified: String::new(),
        width,
        height,
        sar,
        rotate,
        fps,
        rate,
        duration,
        first,
        codec,
        format,
        matrix,
        primaries,
        transfer,
        range,
        dolby,
        profile: profile.into(),
        notice: notice.join(" · "),
        hw,
    })
}
