//! Local FFmpeg process with bounded logs, exact video timestamps, and cancellation.
use crate::{
    Res,
    media::{self, Clip},
};
use std::{
    collections::VecDeque,
    io::{BufRead, BufReader, Read},
    process::{ChildStdout, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct Lane {
    latest: AtomicU64,
    lock: Mutex<()>,
}
#[derive(Clone)]
pub struct Ticket {
    lane: Arc<Lane>,
    seq: u64,
}
impl Lane {
    pub fn begin(self: &Arc<Self>, seq: u64) -> Res<Ticket> {
        if seq == 0 || self.latest.fetch_max(seq, Ordering::SeqCst) > seq {
            return Err("已取消".into());
        }
        Ok(Ticket {
            lane: self.clone(),
            seq,
        })
    }
    pub fn cancel(&self, seq: u64) {
        let _ = self.latest.compare_exchange(
            seq,
            seq.saturating_add(1),
            Ordering::SeqCst,
            Ordering::SeqCst,
        );
    }
    pub fn shutdown(&self) {
        self.latest.store(u64::MAX, Ordering::SeqCst);
    }
}
impl Ticket {
    pub fn standalone() -> Self {
        Self {
            lane: Arc::new(Lane::default()),
            seq: 0,
        }
    }
    pub fn check(&self) -> Res<()> {
        if self.seq != self.lane.latest.load(Ordering::Relaxed) {
            return Err("已取消".into());
        }
        Ok(())
    }
}
pub struct Pipe<'a> {
    pub reader: BufReader<ChildStdout>,
    times: mpsc::Receiver<i64>,
    recipes: mpsc::Receiver<(i64, String)>,
    pulse: &'a AtomicU64,
    clock: Instant,
}
impl Pipe<'_> {
    fn stamp(&self) -> Res<f64> {
        self.pulse
            .store(self.clock.elapsed().as_secs(), Ordering::Relaxed);
        let stamp = self
            .times
            .recv_timeout(Duration::from_secs(3))
            .map_err(|_| "解码器未返回帧时间")?;
        Ok(stamp as f64 / 1e6)
    }
    fn raw(&mut self, buf: &mut [u8]) -> Res<Option<f64>> {
        if self
            .reader
            .fill_buf()
            .map_err(|e| e.to_string())?
            .is_empty()
        {
            return Ok(None);
        }
        self.reader
            .read_exact(buf)
            .map_err(|_| "解码器返回了不完整的图像")?;
        self.stamp().map(Some)
    }
    fn transform(&self, time: f64) -> Res<crate::dolby::Transform> {
        let (stamp, meta) = self
            .recipes
            .recv_timeout(Duration::from_secs(3))
            .map_err(|_| "无法取得当前帧的杜比视界数据")?;
        if (time - stamp as f64 / 1e6).abs() > 0.0000005 {
            return Err("逐帧元数据与视频时刻不一致".into());
        }
        crate::dolby::Transform::parse(&meta)
    }
    fn jpeg(&mut self) -> Res<Option<(f64, Vec<u8>)>> {
        let mut data = Vec::with_capacity(120_000);
        loop {
            if self
                .reader
                .read_until(0xd9, &mut data)
                .map_err(|e| e.to_string())?
                == 0
            {
                if data.is_empty() {
                    return Ok(None);
                }
                return Err("预览帧没有完整解码".into());
            }
            if data.len() > 16_000_000 {
                return Err("预览帧过大".into());
            }
            if data.ends_with(&[0xff, 0xd9]) {
                break;
            }
        }
        if !data.starts_with(&[0xff, 0xd8]) {
            return Err("无效的预览图像".into());
        }
        Ok(Some((self.stamp()?, data)))
    }
}
fn clock_time(line: &str) -> Option<i64> {
    if !line.contains("showinfo") || !line.contains(" pts_time:") {
        return None;
    }
    line.split_once(" pts:")?
        .1
        .split_whitespace()
        .next()?
        .parse::<i64>()
        .ok()
}
pub fn process<T, F>(
    mut cmd: Command,
    ticket: &Ticket,
    idle_limit: Duration,
    read: F,
) -> Res<(T, String)>
where
    F: FnOnce(Pipe<'_>, &Ticket, Instant) -> Res<T>,
{
    let _guard = ticket.lane.lock.lock().map_err(|_| "解码通道已关闭")?;
    ticket.check()?;
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("视频解码器启动失败 · {e}"))?;
    let reader = BufReader::with_capacity(256 * 1024, child.stdout.take().unwrap());
    let err = child.stderr.take().unwrap();
    let start = Instant::now();
    let pulse = AtomicU64::new(0);
    let (tx, times) = mpsc::channel();
    let (fields, recipes) = mpsc::channel();
    let (done, finished) = mpsc::channel();
    thread::scope(|s| {
        let log = s.spawn(move || {
            let mut lines = VecDeque::new();
            let mut f = BufReader::new(err);
            let mut line = Vec::new();
            let mut bytes = 0;
            let mut profile5 = None::<(i64, String)>;
            while let Ok(n) = f.read_until(b'\n', &mut line) {
                if n == 0 {
                    break;
                }
                let text = String::from_utf8_lossy(&line[..line.len().min(4096)]);
                if let Some(t) = clock_time(&text) {
                    let _ = tx.send(t);
                    if text.contains("fmt:yuv444p16le") {
                        if let Some(prev) = profile5.take() {
                            let _ = fields.send(prev);
                        }
                        profile5 = Some((t, String::new()));
                    }
                } else if let Some((_, data)) = profile5.as_mut() {
                    if text.contains("showinfo") && text.contains("color_range:") {
                        if let Some(packet) = profile5.take() {
                            let _ = fields.send(packet);
                        }
                    } else if text.contains("showinfo") && data.len() < 16000 {
                        data.push_str(&text);
                    }
                }
                if !text.contains("User Data=")
                    && (!text.contains("showinfo") || lines.len() < 300 || text.contains("Error"))
                {
                    bytes += text.len();
                    lines.push_back(text.into_owned());
                    while bytes > 256 * 1024 {
                        bytes -= lines.pop_front().unwrap().len();
                    }
                }
                line.clear();
            }
            if let Some(packet) = profile5.take() {
                let _ = fields.send(packet);
            }
            lines.into_iter().collect::<String>()
        });
        let pulse = &pulse;
        let monitor = s.spawn(move || -> Res<bool> {
            let mut closed = false;
            loop {
                if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                    return Ok(status.success());
                }
                let timeout = start
                    .elapsed()
                    .as_secs()
                    .saturating_sub(pulse.load(Ordering::Relaxed))
                    >= idle_limit.as_secs();
                if timeout || ticket.check().is_err() {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(if timeout {
                        "视频解码超时，可缩短选区或切换 CPU".into()
                    } else {
                        "已取消".into()
                    });
                }
                if !closed {
                    match finished.recv_timeout(Duration::from_millis(20)) {
                        Ok(true) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                            let _ = child.kill();
                            let _ = child.wait();
                            return Ok(false);
                        }
                        Ok(false) => closed = true,
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                    }
                } else {
                    thread::sleep(Duration::from_millis(5));
                }
            }
        });
        let value = read(
            Pipe {
                reader,
                times,
                recipes,
                pulse,
                clock: start,
            },
            ticket,
            start,
        );
        let _ = done.send(value.is_err());
        let status = monitor.join().map_err(|_| "视频任务异常退出")?;
        let details = log.join().map_err(|_| "解码记录读取失败")?;
        ticket.check()?;
        if !status? {
            let info = details
                .lines()
                .rev()
                .find(|s| {
                    let lower = s.to_ascii_lowercase();
                    !s.contains("Conversion failed")
                        && !s.contains("Error opening output")
                        && (lower.contains("error")
                            || lower.contains("invalid")
                            || lower.contains("failed")
                            || lower.contains("unsupported"))
                })
                .unwrap_or("当前格式无法解码");
            return Err(value.err().unwrap_or_else(|| {
                format!("解码失败 · {}", info.chars().take(240).collect::<String>())
            }));
        }
        Ok((value?, details))
    })
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum VideoPath {
    Cpu,
    D3d11,
    AmfShots,
}
impl VideoPath {
    pub fn full(gpu: bool) -> Self {
        if gpu { Self::D3d11 } else { Self::Cpu }
    }
    pub fn shots(clip: &Clip) -> Self {
        let gpu = clip.input.gpu && clip.info.hw;
        if gpu
            && clip.info.width >= 2700
            && clip.info.height >= 1080
            && clip.info.codec == "hevc"
            && clip.info.rotate == 0
            && clip.input.range == "limited"
            && matches!(clip.input.profile.as_str(), "sdr" | "pq")
        {
            Self::AmfShots
        } else {
            Self::full(gpu)
        }
    }
    fn fallback(self) -> Self {
        match self {
            Self::AmfShots => Self::D3d11,
            _ => Self::Cpu,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::AmfShots => "AMD AMF",
            Self::D3d11 => "D3D11",
            Self::Cpu => "CPU",
        }
    }
}
fn command(clip: &Clip, start: f64, route: VideoPath) -> Res<Command> {
    let mut cmd = media::ff()?;
    cmd.arg("-xerror");
    if route != VideoPath::Cpu {
        let (device, method, output) = if route == VideoPath::AmfShots {
            ("amf=gpu:0", "amf", "amf")
        } else {
            ("d3d11va=gpu:0", "d3d11va", "d3d11")
        };
        cmd.args([
            "-init_hw_device",
            device,
            "-hwaccel",
            method,
            "-hwaccel_device",
            "gpu",
            "-hwaccel_output_format",
            output,
        ]);
    } else {
        cmd.args(["-threads", "6"]);
    }
    if start > 0. {
        cmd.arg("-ss").arg(format!("{start:.6}"));
    }
    media::input(&mut cmd, &clip.info.path);
    Ok(cmd)
}
#[derive(Clone, Copy)]
pub struct Section {
    pub start: f64,
    pub end: f64,
    pub step: f64,
    pub limit: usize,
}
fn configure(
    clip: &Clip,
    route: VideoPath,
    section: Section,
    dims: (usize, usize),
    deep: bool,
) -> Res<Command> {
    let Section {
        start,
        end,
        step,
        limit,
    } = section;
    let mut cmd = command(clip, (start - 0.002).max(0.), route)?;
    let mut filter = format!("settb=1/1000000,trim=start={start:.6}:end={end:.6},");
    if step > 0. {
        // Select the first actual frame at or after each point on a fixed grid.
        filter.push_str(&format!(r"select=isnan(prev_selected_t)+gt(floor((t-{start:.6}+0.000001)/{step:.8})\,floor((prev_selected_t-{start:.6}+0.000001)/{step:.8})),"));
    }
    // Only the local cut locator can request this route. The analysis pipe and
    // monitor always use the native full-resolution transfer function.
    if route == VideoPath::AmfShots {
        filter.push_str("vpp_amf=w=960:h=540:scale_type=bilinear,");
    }
    filter.push_str(&clip.filter(dims.0, dims.1, route != VideoPath::Cpu, deep));
    filter.push_str(",settb=1/1000000,showinfo=checksum=0");
    cmd.args([
        "-vf",
        &filter,
        "-fps_mode",
        "passthrough",
        // Preserve VFR timestamps even when adjacent frames are closer than the nominal cadence.
        "-enc_time_base:v",
        "filter",
        "-frames:v",
        &limit.to_string(),
    ]);
    if deep || clip.input.profile == "dv5" {
        cmd.args([
            "-c:v",
            "rawvideo",
            "-threads:v",
            "1",
            "-pix_fmt",
            if clip.input.profile == "dv5" {
                "yuv444p16le"
            } else {
                "gbrp16le"
            },
            "-f",
            "rawvideo",
            "pipe:1",
        ]);
    } else {
        cmd.args([
            "-c:v",
            "mjpeg",
            "-threads:v",
            "2",
            "-q:v",
            "2",
            "-pix_fmt",
            "yuvj444p",
            "-f",
            "image2pipe",
            "pipe:1",
        ]);
    }
    Ok(cmd)
}
pub(crate) fn raw_frames<F>(
    clip: &Clip,
    section: Section,
    dims: (usize, usize),
    ticket: &Ticket,
    route: &mut VideoPath,
    mut consume: F,
) -> Res<usize>
where
    F: FnMut(f64, &[u8]) -> Res<()>,
{
    // A device can be unavailable even for a supported codec. Retry a
    // section on the next supported path only before any samples reach the caller.
    loop {
        ticket.check()?;
        let cmd = configure(clip, *route, section, dims, true)?;
        let mut sent = false;
        let result = process(
            cmd,
            ticket,
            Duration::from_secs(40),
            |mut pipe, alive, _| {
                let mut buf = vec![0u8; dims.0 * dims.1 * 6];
                let mut converted = (clip.input.profile == "dv5").then(|| vec![0u8; buf.len()]);
                let mut n = 0;
                while let Some(ts) = pipe.raw(&mut buf)? {
                    alive.check()?;
                    if ts + 0.000002 < section.start || ts >= section.end + 0.000002 {
                        return Err("解码时刻超出选区".into());
                    }
                    if let Some(dest) = converted.as_mut() {
                        pipe.transform(ts)?.planar(&buf, dest);
                        sent = true;
                        consume(ts, dest)?;
                    } else {
                        sent = true;
                        consume(ts, &buf)?;
                    }
                    n += 1;
                }
                Ok(n)
            },
        );
        if *route != VideoPath::Cpu && !sent && result.is_err() {
            ticket.check()?;
            *route = route.fallback();
            continue;
        }
        return result.map(|(n, _)| n);
    }
}

pub struct Preview {
    pub time: f64,
    pub gpu: bool,
    pub fallback: bool,
    pub image: Vec<u8>,
}
impl Preview {
    pub fn packet(self) -> Vec<u8> {
        let mut data = Vec::with_capacity(self.image.len() + 16);
        data.extend(self.time.to_le_bytes());
        data.push(self.gpu as u8);
        data.push(self.fallback as u8);
        data.resize(16, 0);
        data.extend_from_slice(&self.image);
        data
    }
}
fn render<F>(
    clip: &Clip,
    section: Section,
    dims: (usize, usize),
    ticket: &Ticket,
    mut sink: F,
) -> Res<usize>
where
    F: FnMut(Preview) -> Res<()>,
{
    let gpu = clip.input.gpu && clip.info.hw;
    let mut count = 0;
    for &hw in if gpu {
        &[true, false][..]
    } else {
        &[false][..]
    } {
        ticket.check()?;
        let cmd = configure(clip, VideoPath::full(hw), section, dims, false)?;
        let outcome = process(
            cmd,
            ticket,
            Duration::from_secs(40),
            |mut pipe, alive, _| {
                if clip.input.profile == "dv5" {
                    let mut planes = vec![0u8; dims.0 * dims.1 * 6];
                    while let Some(time) = pipe.raw(&mut planes)? {
                        alive.check()?;
                        let image = pipe.transform(time)?.bitmap(&planes, dims.0, dims.1);
                        sink(Preview {
                            time,
                            image,
                            gpu: hw,
                            fallback: gpu && !hw,
                        })?;
                        count += 1;
                    }
                    return Ok(());
                }
                while let Some((time, image)) = pipe.jpeg()? {
                    alive.check()?;
                    sink(Preview {
                        time,
                        image,
                        gpu: hw,
                        fallback: gpu && !hw,
                    })?;
                    count += 1;
                }
                Ok(())
            },
        );
        if hw && outcome.is_err() && count == 0 {
            continue;
        }
        outcome?;
        break;
    }
    Ok(count)
}
/// Decode a bounded, contiguous window for exact J/K/L stepping. The client
/// stores compressed previews only and discards them on input changes.
pub fn neighbors<F>(clip: &Clip, time: f64, ticket: &Ticket, mut send: F) -> Res<usize>
where
    F: FnMut(Preview) -> Res<()>,
{
    if !(0.0..=clip.info.duration + 0.01).contains(&time) {
        return Err("预读位置无效".into());
    }
    let half = (26. / clip.info.fps).clamp(0.05, 1.);
    let section = Section {
        start: (time - half).max(0.),
        end: (time + half).min(clip.info.duration + 0.01),
        step: 0.,
        limit: 64,
    };
    let mut bytes = 0usize;
    let dims = if clip.input.profile == "dv5" {
        clip.dimensions(672, 420)
    } else {
        clip.dimensions(1152, 864)
    };
    render(clip, section, dims, ticket, |p| {
        bytes += p.image.len();
        if bytes <= 20 * 1024 * 1024 {
            send(p)?;
        }
        Ok(())
    })
}
pub fn still(clip: &Clip, time: f64, direction: i8, width: usize, ticket: &Ticket) -> Res<Preview> {
    if !time.is_finite()
        || !(-5..=5).contains(&direction)
        || time < 0.
        || time > clip.info.duration + 0.1
        || !(96..=2560).contains(&width)
    {
        return Err("预览位置或尺寸无效".into());
    }
    let dims = clip.dimensions(width, (width * 3 / 4).max(128));
    let first = clip.info.first;
    let duration = clip.info.duration;
    let tick = 1. / clip.info.fps;
    let forward = if direction > 0 { 0.00001 } else { -0.000001 };
    let steps = usize::from(direction.unsigned_abs()).max(1);
    let mut found = None;
    if direction >= 0 || time <= first + 0.00001 {
        let start = (time + forward).max(0.);
        if start < duration {
            let part = Section {
                start,
                end: duration + 0.01,
                step: 0.,
                limit: if direction < 0 { 1 } else { steps },
            };
            render(clip, part, dims, ticket, |p| {
                found = Some(p);
                Ok(())
            })?;
        }
    }
    if found.is_none() {
        let end = if direction < 0 {
            time - 0.000001
        } else {
            duration + 0.01
        };
        let count = if direction < 0 { steps } else { 1 };
        for span in [(tick * (count + 2) as f64).clamp(0.15, 2.), 2., 12.] {
            let part = Section {
                start: (end - span).max(0.),
                end,
                step: 0.,
                limit: 6000,
            };
            let mut tail = std::collections::VecDeque::with_capacity(count);
            render(clip, part, dims, ticket, |p| {
                if tail.len() == count {
                    tail.pop_front();
                }
                tail.push_back(p);
                Ok(())
            })?;
            if tail.len() == count || part.start == 0. {
                found = tail.pop_front();
                break;
            }
        }
    }
    found.ok_or("此处没有视频帧，请检查素材是否下载完整".into())
}
pub fn playback<F>(
    clip: &Clip,
    start: f64,
    end: f64,
    width: usize,
    speed: f64,
    ticket: &Ticket,
    mut send: F,
) -> Res<usize>
where
    F: FnMut(Preview) -> Res<()>,
{
    if !(0.0..clip.info.duration + 0.001).contains(&start)
        || end <= start
        || end > clip.info.duration + 0.02
        || !(160..=1920).contains(&width)
        || !(0.25..=4.).contains(&speed.abs())
    {
        return Err("播放范围或速度无效".into());
    }
    if speed < 0. {
        let mut stop = end;
        let mut delivered = 0;
        let dims = clip.dimensions(width.min(960), (width.min(960)) * 3 / 4);
        let step = if clip.info.fps * speed.abs() > 31. {
            speed.abs() / 30.
        } else {
            0.
        };
        let mut last: Option<(f64, Instant)> = None;
        while stop > start + 0.000001 {
            let begin = (stop - 1.25).max(start);
            let part = Section {
                start: begin,
                end: stop,
                step,
                limit: 180,
            };
            let mut frames = Vec::new();
            render(clip, part, dims, ticket, |p| {
                frames.push(p);
                Ok(())
            })?;
            for f in frames.into_iter().rev() {
                if let Some((time, at)) = last {
                    let delay: f64 = (time - f.time) / speed.abs();
                    let target = at + Duration::from_secs_f64(delay.clamp(0., 0.5));
                    while Instant::now() < target {
                        ticket.check()?;
                        thread::sleep(
                            target
                                .saturating_duration_since(Instant::now())
                                .min(Duration::from_millis(12)),
                        );
                    }
                }
                last = Some((f.time, Instant::now()));
                send(f)?;
                delivered += 1;
            }
            stop = begin;
        }
        return if delivered == 0 {
            Err("范围内没有可反向播放的帧".into())
        } else {
            Ok(delivered)
        };
    }
    let mut sync = None;
    let fps = clip.info.fps;
    let step = if fps * speed > 31. { speed / 30. } else { 0. };
    let part = Section {
        start: (start - 0.000001).max(0.),
        end,
        step,
        limit: 100_000_000,
    };
    let mut delivered = 0;
    let decoded = render(
        clip,
        part,
        clip.dimensions(width, width * 3 / 4),
        ticket,
        |p| {
            let &(instant, pts) = &*sync.get_or_insert((Instant::now(), p.time));
            let due = (p.time - pts) / speed;
            loop {
                ticket.check()?;
                let left = due - instant.elapsed().as_secs_f64();
                if left <= 0. {
                    break;
                }
                if left > 3. {
                    sync = Some((Instant::now(), p.time));
                    break;
                }
                thread::sleep(Duration::from_secs_f64(left.min(0.012)));
            }
            send(p)?;
            delivered += 1;
            Ok(())
        },
    )?;
    if decoded == 0 {
        return Err("播放范围内没有视频帧".into());
    }
    Ok(delivered)
}
