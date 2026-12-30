use crate::{
    Res,
    color::{Accumulator, Area, Charts, Frame, Image16},
    decode::{Section, Ticket, VideoPath, raw_frames},
    media::{Clip, Input, Media},
    model::{Estimate, Observation, estimate},
};
use serde::{Deserialize, Serialize};
use std::time::Instant;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Span {
    pub start: f64,
    pub end: f64,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Request {
    pub input: Input,
    pub spans: Vec<Span>,
    pub mode: String,
    pub interval: f64,
    pub bars: bool,
    pub area: Area,
    pub detail: bool,
}
#[derive(Serialize)]
pub struct Progress {
    pub time: f64,
    pub frames: usize,
    pub planned: usize,
    pub fraction: f64,
    pub range: usize,
}
#[derive(Serialize)]
pub struct Report {
    pub schema: &'static str,
    pub source: Media,
    pub request: Request,
    pub elapsed: f64,
    pub decoder: &'static str,
    pub width: usize,
    pub height: usize,
    pub groups: usize,
    pub cuts: Vec<usize>,
    pub representative: Vec<usize>,
    pub tones: Vec<crate::tones::ToneGroup>,
    pub style: Option<crate::model::style::Style>,
    pub charts: Charts,
    pub frames: Vec<Frame>,
    pub model: Estimate,
    pub observations: Vec<Observation>,
    pub warnings: Vec<String>,
}
fn distance(a: &[f64], b: &[f64]) -> f64 {
    (a.iter()
        .zip(b)
        .map(|(&x, &y)| (x.sqrt() - y.sqrt()).powi(2))
        .sum::<f64>()
        * 0.5)
        .sqrt()
}
// A single lightness histogram misses composition changes between similarly
// lit shots. Compare standardized 16x9 cells, allowing a one-cell translation.
fn layout(a: &[f64], b: &[f64]) -> f64 {
    let score = |dx: isize, dy: isize, inset: usize| {
        let mut x = 0.;
        let mut y = 0.;
        let mut xx = 0.;
        let mut xy = 0.;
        let mut yy = 0.;
        let n = ((9 - inset * 2) * (16 - inset * 2)) as f64;
        for row in inset..9 - inset {
            for col in inset..16 - inset {
                let i = row * 16 + col;
                let u = a[i];
                let v = b[(i as isize + 16 * dy + dx) as usize];
                x += u;
                y += v;
                xx += u * u;
                xy += u * v;
                yy += v * v;
            }
        }
        let vx = (xx / n - (x / n).powi(2)).max(0.);
        let vy = (yy / n - (y / n).powi(2)).max(0.);
        let cov = xy / n - x * y / (n * n);
        let p = vx.sqrt().max(0.035);
        let q = vy.sqrt().max(0.035);
        ((vx / (p * p) + vy / (q * q) - 2. * cov / (p * q)) * 0.5)
            .max(0.)
            .sqrt()
    };
    let mut best = score(0, 0, 0);
    if best > 0.08 {
        for y in -1..=1 {
            for x in -1..=1 {
                best = best.min(score(x, y, 1))
            }
        }
    }
    best
}
fn segment(frames: &mut [Frame], obs: &mut [Observation], dense: bool) -> (Vec<usize>, usize) {
    let mut edges = vec![false; frames.len()];
    if dense {
        for i in 1..frames.len() {
            let (a, b) = (&frames[i - 1], &frames[i]);
            if a.range != b.range || b.time - a.time > 0.6 {
                continue;
            }
            let h = distance(&a.density, &b.density);
            let r = layout(&obs[i - 1].pattern, &obs[i].pattern);
            let d = (a.mean - b.mean).abs();
            edges[i] = (r > 0.48 && h > 0.08)
                || (r > 0.30 && h > 0.26)
                || (r > 0.18 && h > 0.72 && d > 0.11);
            frames[i].cut = h;
        }
        for i in 1..frames.len().saturating_sub(1) {
            if !edges[i] || !edges[i + 1] {
                continue;
            }
            let a = &frames[i - 1];
            let b = &frames[i + 1];
            if b.time - a.time <= 0.13
                && distance(&a.density, &b.density) < 0.17
                && layout(&obs[i - 1].pattern, &obs[i + 1].pattern) < 0.20
            {
                edges[i] = false;
                edges[i + 1] = false;
            }
        }
    }
    let mut cuts = vec![];
    let mut scene = 0;
    let mut group = 0;
    let mut origin = frames[0].time;
    let mut last_part = frames[0].group;
    for i in 0..frames.len() {
        let next = i > 0 && frames[i].range != frames[i - 1].range;
        let f = &mut frames[i];
        if edges[i] {
            cuts.push(i)
        }
        if next || edges[i] {
            scene += 1
        }
        let split = if dense {
            next || edges[i] || f.time - origin >= 1.9999
        } else {
            last_part != f.group
        };
        if split {
            group += 1;
            origin = f.time
        }
        last_part = f.group;
        f.group = group;
        f.scene = scene;
        obs[i].group = group;
    }
    (cuts, group + 1)
}
#[derive(Serialize)]
pub struct ShotWindow {
    pub cuts: Vec<f64>,
    pub shots: Vec<Shot>,
    pub extendable: bool,
    pub reused: usize,
    pub frames: usize,
    pub elapsed: f64,
    pub decoder: &'static str,
}
#[derive(Serialize)]
pub struct Shot {
    pub start: f64,
    pub end: f64,
    pub last: f64,
}

// The last incomplete scan can be continued at the same frame. The saved
// observations contain only histograms and a coarse luminance grid, no pixels.
#[derive(Default)]
pub struct ShotResume(std::sync::Mutex<Option<PartialShot>>);
#[derive(Clone)]
struct PartialShot {
    input: Input,
    time: f64,
    bars: bool,
    left: f64,
    right: f64,
    need_left: bool,
    need_right: bool,
    first: Option<VideoPath>,
    route: VideoPath,
    samples: Vec<(Frame, Observation)>,
}
impl ShotResume {
    pub fn clear_for(&self, id: u32) -> Res<()> {
        let mut entry = self.0.lock().map_err(|_| "镜头定位状态不可用")?;
        if entry.as_ref().is_some_and(|s| s.input.id == id) {
            *entry = None;
        }
        Ok(())
    }
}
// Locate both edges around one displayed frame. Expand only the unfinished
// side. A search limit never stands in for an edit. The first/last frame
// inside a partial window lacks the extra context for flash rejection.
pub fn locate<F>(
    clip: Clip,
    time: f64,
    bars: bool,
    extended: bool,
    resume: &ShotResume,
    ticket: &Ticket,
    mut progress: F,
) -> Res<ShotWindow>
where
    F: FnMut(Progress) -> Res<()>,
{
    let begin = Instant::now();
    let duration = clip.info.duration;
    if !(0.0..duration).contains(&time) {
        return Err("播放头超出视频范围".into());
    }
    let reach: &[f64] = if extended {
        &[4., 12., 30., 60., 120.]
    } else {
        &[4., 12., 30.]
    };
    let max_frames = if extended { 16000usize } else { 4800usize };
    let mut scan = {
        let slot = resume.0.lock().map_err(|_| "镜头定位状态不可用")?;
        slot.as_ref()
            .filter(|s| extended && s.input == clip.input && s.time == time && s.bars == bars)
            .cloned()
            .unwrap_or_else(|| PartialShot {
                input: clip.input.clone(),
                time,
                bars,
                left: time,
                right: time,
                need_left: true,
                need_right: true,
                first: None,
                route: VideoPath::shots(&clip),
                samples: Vec::new(),
            })
    };
    let mut samples = std::mem::take(&mut scan.samples);
    let reused = samples.len();
    let mut left = scan.left;
    let mut right = scan.right;
    let mut need_left = scan.need_left;
    let mut need_right = scan.need_right;
    let mut first = scan.first;
    let mut route = scan.route;
    let mut acc = Accumulator::default();
    let mut last_tick = begin;
    for (pass, &radius) in reach
        .iter()
        .enumerate()
        .skip(if reused > 0 { 3 } else { 0 })
    {
        let l = if need_left {
            (time - radius).max(0.)
        } else {
            left
        };
        let r = if need_right {
            (time + radius).min(duration)
        } else {
            right
        };
        let parts = if pass == 0 {
            vec![(l, r)]
        } else {
            vec![(l, left), (right, r)]
        };
        let expected = (((r - l) * clip.info.fps).ceil() as usize).clamp(1, max_frames);
        for (start, end) in parts {
            if end - start <= 0.0000005 {
                continue;
            }
            let section = Section {
                start,
                end,
                step: 0.,
                limit: max_frames + 1 - samples.len(),
            };
            let before = samples.len();
            let count = raw_frames(
                &clip,
                section,
                (160, 90),
                ticket,
                &mut route,
                |stamp, buf| {
                    if samples.len() >= max_frames {
                        return Err(format!(
                            "局部扫描已达到 {max_frames} 帧，请用 I / O 标记范围"
                        ));
                    }
                    if samples.len() > before && samples.last().unwrap().0.time >= stamp {
                        return Err("视频时间戳不递增，无法定位镜头".into());
                    }
                    let image = Image16 {
                        data: buf,
                        w: 160,
                        h: 90,
                    };
                    let (f, mut o) = acc.measure_cut(&image, stamp, bars)?;
                    o.local = Vec::new();
                    o.bands = Vec::new();
                    o.samples = String::new();
                    samples.push((f, o));
                    if samples.len() == reused + 1 || last_tick.elapsed().as_millis() >= 100 {
                        progress(Progress {
                            time: stamp,
                            frames: samples.len(),
                            planned: expected,
                            fraction: (samples.len() as f64 / expected as f64).min(0.995),
                            range: pass,
                        })?;
                        last_tick = Instant::now();
                    }
                    Ok(())
                },
            )?;
            if count > 0 {
                first.get_or_insert(route);
            }
        }
        ticket.check()?;
        clip.check()?;
        left = l;
        right = r;
        if samples.is_empty() {
            return Err("未能读取当前镜头".into());
        }
        samples.sort_by(|a, b| a.0.time.total_cmp(&b.0.time));
        if samples.windows(2).any(|p| p[0].0.time >= p[1].0.time) {
            return Err("相邻扫描区间出现了重复帧，已保留原选区".into());
        }
        let (mut frames, mut observations): (Vec<_>, Vec<_>) = samples.into_iter().unzip();
        let pivot = frames
            .iter()
            .position(|f| (f.time - time).abs() < 0.000002)
            .ok_or("无法核对播放头所在帧，请重新定位")?;
        let (mut edges, _) = segment(&mut frames, &mut observations, true);
        let n = frames.len();
        edges.retain(|&i| (left == 0. || i > 1) && (right == duration || i + 1 < n));
        need_left = left > 0. && !edges.iter().any(|&i| i <= pivot);
        need_right = right < duration && !edges.iter().any(|&i| i > pivot);
        if (!need_left && !need_right) || pass + 1 == reach.len() {
            let cuts = edges.iter().map(|&i| frames[i].time).collect();
            if left == 0. {
                edges.insert(0, 0)
            }
            if right == duration {
                edges.push(n)
            }
            let shots = edges
                .windows(2)
                .map(|v| {
                    let (i, j) = (v[0], v[1]);
                    Shot {
                        start: if i == 0 { 0. } else { frames[i].time },
                        end: if j == n { duration } else { frames[j].time },
                        last: frames[j - 1].time,
                    }
                })
                .collect();
            let extendable = !extended && (need_left || need_right);
            let mut slot = resume.0.lock().map_err(|_| "镜头定位状态不可用")?;
            ticket.check()?;
            *slot = extendable.then(|| PartialShot {
                left,
                right,
                need_left,
                need_right,
                first,
                route,
                samples: frames.into_iter().zip(observations).collect(),
                ..scan
            });
            return Ok(ShotWindow {
                extendable,
                reused,
                cuts,
                shots,
                frames: n,
                elapsed: begin.elapsed().as_secs_f64(),
                decoder: if first == Some(route) {
                    route.name()
                } else if route == VideoPath::Cpu {
                    "GPU → CPU"
                } else {
                    "AMD AMF → D3D11"
                },
            });
        }
        samples = frames.into_iter().zip(observations).collect();
    }
    unreachable!()
}

fn representatives(frames: &[Frame]) -> Vec<usize> {
    if frames.is_empty() {
        return vec![];
    }
    let mut center = [0.; 28];
    let mut valid = frames
        .iter()
        .enumerate()
        .filter_map(|(i, f)| (f.p95 - f.p05 > 0.1 && f.mean > 0.05 && f.mean < 0.98).then_some(i))
        .collect::<Vec<_>>();
    if valid.is_empty() {
        valid.extend(0..frames.len());
    }
    for &i in &valid {
        for (c, u) in center.iter_mut().zip(&frames[i].density) {
            *c += *u / valid.len() as f64;
        }
    }
    let candidates = valid
        .iter()
        .map(|&i| (i, distance(&frames[i].density, &center)))
        .collect::<Vec<_>>();
    let first = candidates
        .iter()
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap()
        .0;
    let mut chosen = vec![first];
    while chosen.len() < 6 {
        let mut best = None;
        let mut max = 0.08;
        for &(i, d) in &candidates {
            if chosen.iter().any(|&j| frames[i].group == frames[j].group) {
                continue;
            }
            let sep = chosen
                .iter()
                .map(|&j| distance(&frames[i].density, &frames[j].density))
                .fold(f64::INFINITY, f64::min);
            let score = sep - 0.20 * d;
            if score > max {
                best = Some(i);
                max = score;
            }
        }
        if let Some(i) = best {
            chosen.push(i);
        } else {
            break;
        }
    }
    chosen
}
fn schedule(req: &Request, info: &Media) -> Res<(Vec<(usize, Section)>, usize)> {
    if req.spans.is_empty() || req.spans.len() > 256 {
        return Err("请先标记一个或多个片段，最多 256 段".into());
    }
    req.area.validate()?;
    if !(0.0..=86400.).contains(&req.interval) {
        return Err("采样间隔无效".into());
    }
    let mut plan = Vec::new();
    let mut total = 0usize;
    let mut last = -1.;
    for (i, r) in req.spans.iter().enumerate() {
        if r.start < 0.
            || r.end > info.duration + 0.02
            || r.start >= r.end
            || r.start + 0.000001 < last
        {
            return Err("选区超出时长或相互重叠，请合并后重试".into());
        }
        last = r.end;
        let dur = r.end - r.start;
        match req.mode.as_str() {
            "frame" => {
                plan.push((
                    i,
                    Section {
                        start: (r.start - 0.000001).max(0.),
                        end: r.end,
                        step: 0.,
                        limit: 1,
                    },
                ));
                total += 1;
            }
            "dense" => {
                let step = if req.interval < 1. / info.fps {
                    0.
                } else {
                    req.interval
                };
                if step > 3. {
                    return Err("连续扫描的间隔应不超过 3 秒，长间隔请选等时抽帧".into());
                }
                let count = (dur / step.max(1. / info.fps)).ceil() as usize;
                total += count;
                plan.push((
                    i,
                    Section {
                        start: (r.start - 0.000001).max(0.),
                        end: r.end,
                        step,
                        limit: 12001,
                    },
                ));
            }
            "survey" | "sparse" => {
                if req.interval < 1. {
                    return Err("等时采样最短间隔为 1 秒".into());
                }
                let count = (dur / req.interval).ceil() as usize;
                if plan.len() + count > 720 {
                    return Err("采样位置超过 720 个，请增大间隔或缩短选区".into());
                }
                let spacing = dur / count as f64;
                let burst = req.mode == "survey";
                for k in 0..count {
                    let left = r.start + k as f64 * spacing;
                    let right = (left + spacing).min(r.end);
                    let start =
                        left + ((right - left) * 0.5 - if burst { 0.75 } else { 0. }).max(0.);
                    let limit = if burst { 4 } else { 1 };
                    let step = if burst { 0.498 } else { 0. };
                    plan.push((
                        i,
                        Section {
                            start,
                            end: right.min(start + 2.5),
                            step,
                            limit,
                        },
                    ));
                    total += limit;
                }
            }
            _ => return Err("未知采样模式".into()),
        }
        if total > 12000 {
            return Err(format!(
                "本次约 {total} 帧。请选择等时采样、较低频率或缩短到 12000 帧以内。"
            ));
        }
    }
    Ok((plan, total))
}
pub fn run<F>(clip: Clip, req: Request, ticket: &Ticket, mut notify: F) -> Res<Report>
where
    F: FnMut(Progress) -> Res<()>,
{
    let begin = Instant::now();
    let (plan, planned) = schedule(&req, &clip.info)?;
    let dims = if req.detail { (320, 180) } else { (160, 90) };
    let dense = req.mode == "dense";
    let mut acc = Accumulator::default();
    let mut frames: Vec<Frame> = vec![];
    let mut observations: Vec<Observation> = vec![];
    let mut warnings = Vec::new();
    let mut tick = Instant::now();
    let started_gpu = clip.input.gpu && clip.info.hw;
    let mut route = VideoPath::full(started_gpu);
    let mut gpu_frames = 0;
    if !clip.info.notice.is_empty() {
        warnings.push(clip.info.notice.clone());
    }
    for (index, (range, part)) in plan.iter().enumerate() {
        ticket.check()?;
        let base = frames.len();
        let n = raw_frames(&clip, *part, dims, ticket, &mut route, |time, buf| {
            if frames.len() >= 12000 {
                return Err("实际帧数超过 12000，请缩短范围或降低采样密度".into());
            }
            let image = Image16 {
                w: dims.0,
                h: dims.1,
                data: buf,
            };
            let (mut f, obs) = acc.measure(&image, time, *range, req.area, req.bars)?;
            if frames
                .last()
                .is_some_and(|prev| prev.range == *range && time <= prev.time)
            {
                return Err("视频提供了重复或非递增的时间戳，已停止以免重复计算".into());
            }
            f.group = index;
            frames.push(f);
            observations.push(obs);
            if frames.len() == 1
                || tick.elapsed().as_millis() > 100
                || !dense && frames.len() == base + 1
            {
                let progress = ((time - part.start) / (part.end - part.start)).clamp(0., 1.);
                notify(Progress {
                    time,
                    frames: frames.len(),
                    planned,
                    fraction: ((index as f64 + progress) / plan.len() as f64).min(0.995),
                    range: *range,
                })?;
                tick = Instant::now();
            }
            Ok(())
        })?;
        if route != VideoPath::Cpu {
            gpu_frames += n
        }
        if n == 0 {
            if dense || req.mode == "frame" {
                return Err(format!("选区 {} 没有可分析的帧", range + 1));
            }
            warnings.push(format!("{:.3} 秒附近没有视频帧", part.start));
        }
    }
    if frames.is_empty() {
        return Err("选区中没有读到帧".into());
    }
    if dense && frames.len() < planned * 4 / 5 {
        warnings.push(format!(
            "实际读取 {} 帧，按标称速率预计 {planned} 帧。请检查可变帧率或片尾。",
            frames.len()
        ));
    }
    if req.mode == "survey" && frames.len() != planned {
        warnings.push(format!(
            "{} 组中部分组少于四帧，实际共 {} 帧",
            plan.len(),
            frames.len()
        ));
    }
    ticket.check()?;
    clip.check()?;
    let (cuts, groups) = segment(&mut frames, &mut observations, dense);
    let representative = representatives(&frames);
    let model = estimate(&observations);
    ticket.check()?;
    let tones = crate::tones::related(&frames, &observations);
    let style = crate::model::style::extract(&frames, &observations, 0..frames.len());
    let use_gpu = route != VideoPath::Cpu;
    if started_gpu && !use_gpu {
        warnings.push("硬件解码不可用，已切换 CPU".into())
    }
    let decoder = if use_gpu {
        "D3D11"
    } else if gpu_frames > 0 {
        "D3D11 → CPU"
    } else {
        "CPU"
    };
    ticket.check()?;
    Ok(Report {
        schema: "CCRE-1",
        source: clip.info,
        request: req,
        elapsed: begin.elapsed().as_secs_f64(),
        decoder,
        width: dims.0,
        height: dims.1,
        groups,
        cuts,
        representative,
        tones,
        style,
        charts: acc.finish(),
        frames,
        model,
        observations,
        warnings,
    })
}
