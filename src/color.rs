use crate::{
    Res,
    model::{Band, Observation, median},
};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

static LINEAR: LazyLock<Vec<f64>> = LazyLock::new(|| {
    (0..65536)
        .map(|v| {
            let a = v as f64 / 65535.;
            if a <= 0.04045 {
                a / 12.92
            } else {
                ((a + 0.055) / 1.055).powf(2.4)
            }
        })
        .collect()
});
pub fn oklab([r, g, b]: [u16; 3]) -> [f64; 3] {
    let t = &*LINEAR;
    linear_lab([t[r as usize], t[g as usize], t[b as usize]])
}
pub(crate) fn display_lab(values: [f64; 3]) -> [f64; 3] {
    linear_lab(values.map(|v| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }))
}
fn linear_lab([r, g, b]: [f64; 3]) -> [f64; 3] {
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    [
        0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
    ]
}
pub fn rgb(lab: [f64; 3]) -> [u8; 3] {
    display_rgb(lab).map(|v| (v * 255.).round() as u8)
}
pub(crate) fn display_rgb([l, a, b]: [f64; 3]) -> [f64; 3] {
    let x = (l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let y = (l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let z = (l - 0.0894841775 * a - 1.291485548 * b).powi(3);
    [
        4.0767416621 * x - 3.3077115913 * y + 0.2309699292 * z,
        -1.2684380046 * x + 2.6097574011 * y - 0.3413193965 * z,
        -0.0041960863 * x - 0.7034186147 * y + 1.707614701 * z,
    ]
    .map(|v| {
        let e = if v <= 0.0031308 {
            12.92 * v
        } else {
            1.055 * v.powf(1. / 2.4) - 0.055
        };
        e.clamp(0., 1.)
    })
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
impl Default for Area {
    fn default() -> Self {
        Self {
            x: 0.,
            y: 0.,
            w: 1.,
            h: 1.,
        }
    }
}
impl Area {
    pub fn validate(&self) -> Res<()> {
        if self.x < 0.
            || self.y < 0.
            || self.w < 0.05
            || self.h < 0.05
            || self.x + self.w > 1.000001
            || self.y + self.h > 1.000001
        {
            return Err("取样框超出画面或小于画面的 5%".into());
        }
        Ok(())
    }
}
pub struct Image16<'a> {
    pub data: &'a [u8],
    pub w: usize,
    pub h: usize,
}
impl Image16<'_> {
    fn at(&self, x: usize, y: usize) -> [u16; 3] {
        let n = self.w * self.h;
        let i = y * self.w + x;
        [i + 2 * n, i, i + n]
            .map(|idx| u16::from_le_bytes([self.data[2 * idx], self.data[2 * idx + 1]]))
    }
    fn black(&self, line: usize, vertical: bool) -> bool {
        let count = if vertical { self.h } else { self.w };
        (0..count).all(|i| {
            let (x, y) = if vertical { (line, i) } else { (i, line) };
            self.at(x, y).into_iter().max().unwrap() < 1160
        })
    }
    fn margins(&self, vertical: bool) -> usize {
        let n = if vertical { self.w } else { self.h };
        let left = (0..n / 3).take_while(|&d| self.black(d, vertical)).count();
        if left < 2 || left >= n / 3 {
            return 0;
        }
        let right = (0..n / 3)
            .take_while(|&d| self.black(n - 1 - d, vertical))
            .count();
        if left.abs_diff(right) > 2 || right < 2 {
            return 0;
        }
        left.min(right)
    }
}

#[derive(Serialize, Debug, Clone)]
pub struct Frame {
    pub time: f64,
    pub group: usize,
    pub range: usize,
    pub area: Area,
    pub pixels: usize,
    pub p05: f64,
    pub median: f64,
    pub p95: f64,
    pub mean: f64,
    pub contrast: f64,
    pub chroma: f64,
    pub neutral: f64,
    pub a: f64,
    pub b: f64,
    pub low: f64,
    pub high: f64,
    pub shadow: Option<[f64; 3]>,
    pub light: Option<[f64; 3]>,
    pub swatch: [u8; 3],
    pub density: Vec<f64>,
    pub cut: f64,
    pub scene: usize,
}
#[derive(Serialize, Default)]
pub struct Charts {
    pub samples: usize,
    pub pixels: usize,
    pub curve: Vec<[f64; 6]>,
    pub hue: Vec<[f64; 4]>,
    pub light_hue: Vec<f64>,
    pub occur: Vec<f64>,
    pub volume: Vec<f64>,
    pub spatial: Vec<[f64; 3]>,
    pub palette: Vec<Swatch>,
    pub levels: Vec<f64>,
    pub near_black: f64,
    pub near_white: f64,
    pub channel_edge: f64,
    pub neutral: f64,
    pub chroma: f64,
    pub local: f64,
    pub tonal_range: [f64; 5],
}
#[derive(Serialize)]
pub struct Swatch {
    pub rgb: [u8; 3],
    pub lab: [f64; 3],
    pub area: f64,
}
#[derive(Default, Clone, Copy)]
struct Bucket {
    n: u64,
    s: [f64; 3],
    ch: f64,
    square: f64,
}
impl Bucket {
    fn put(&mut self, p: [f64; 3], c: f64) {
        self.n += 1;
        for j in 0..3 {
            self.s[j] += p[j];
        }
        self.ch += c;
        self.square += c * c;
    }
    fn mean(&self) -> [f64; 3] {
        self.s.map(|v| v / (self.n.max(1) as f64))
    }
    fn merge(&mut self, b: &Self) {
        self.n += b.n;
        for j in 0..3 {
            self.s[j] += b.s[j];
        }
        self.ch += b.ch;
        self.square += b.square;
    }
}
// Keep the entire cell for cut detection. Sample its centre for a same-source
// comparison so that averaging over a material boundary has less influence.
fn cell_indices(size: usize, count: usize) -> Vec<(usize, bool)> {
    (0..size)
        .map(|i| {
            let cell = i * count / size;
            let lo = (cell * size).div_ceil(count);
            let hi = ((cell + 1) * size).div_ceil(count);
            let span = hi - lo;
            let take = ((span * 4 + 5) / 10).max(1);
            let start = lo + (span - take) / 2;
            (cell, (start..start + take).contains(&i))
        })
        .collect()
}
fn index(x: f64, n: usize) -> usize {
    ((x * n as f64) as usize).min(n - 1)
}
fn quantile(hist: &[u64], f: f64) -> f64 {
    let mark = ((hist.iter().sum::<u64>().saturating_sub(1)) as f64 * f).round() as u64;
    let mut total = 0;
    for (i, &v) in hist.iter().enumerate() {
        total += v;
        if total > mark {
            return i as f64 / (hist.len() - 1) as f64;
        }
    }
    0.
}
fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    0.28 * (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}
fn palette(bins: &[Bucket], total: f64) -> Vec<Swatch> {
    // Distance-weighted seeds retain small accents. Reassign all occupied bins to obtain actual shares.
    let mut b = bins.iter().filter(|x| x.n > 0).collect::<Vec<_>>();
    b.sort_by_key(|p| std::cmp::Reverse(p.n));
    if b.is_empty() {
        return vec![];
    }
    let mut centers = vec![b[0].mean()];
    for _ in 1..7 {
        let mut next = None;
        let mut score = 0.;
        for p in &b {
            let u = p.mean();
            let d = centers
                .iter()
                .map(|q| dist(u, *q))
                .fold(f64::INFINITY, f64::min);
            let s = d * (p.n as f64).sqrt();
            if d > 0.0016 && s > score {
                next = Some(u);
                score = s;
            }
        }
        if let Some(x) = next {
            centers.push(x);
        } else {
            break;
        }
    }
    let mut a = vec![Bucket::default(); centers.len()];
    for _ in 0..6 {
        a.fill(Bucket::default());
        for z in &b {
            let p = z.mean();
            let best = centers
                .iter()
                .enumerate()
                .min_by(|(_, x), (_, y)| dist(p, **x).total_cmp(&dist(p, **y)))
                .unwrap()
                .0;
            a[best].merge(z);
        }
        for (v, c) in a.iter().zip(&mut centers) {
            if v.n > 0 {
                *c = v.mean();
            }
        }
    }
    a.sort_by_key(|t| std::cmp::Reverse(t.n));
    a.iter()
        .filter(|v| v.n > 0)
        .map(|v| Swatch {
            rgb: rgb(v.mean()),
            lab: v.mean(),
            area: v.n as f64 / total,
        })
        .collect()
}
pub struct Accumulator {
    levels: Vec<u64>,
    curve: Vec<Bucket>,
    hues: Vec<Bucket>,
    hc: Vec<u64>,
    spatial: Vec<Bucket>,
    hl: Vec<u64>,
    occur: Vec<u64>,
    volume: Vec<u64>,
    colors: Vec<Bucket>,
    frames: usize,
    total: usize,
    neutral: usize,
    edge: usize,
    black: usize,
    white: usize,
    chroma: f64,
    contrast: f64,
    neighbors: usize,
}
impl Default for Accumulator {
    fn default() -> Self {
        Self {
            levels: vec![0; 256],
            curve: vec![Bucket::default(); 64],
            hues: vec![Bucket::default(); 72],
            hc: vec![0; 72 * 64],
            spatial: vec![Bucket::default(); 12],
            hl: vec![0; 72 * 16],
            occur: vec![0; 72 * 72],
            volume: vec![0; 512],
            colors: vec![Bucket::default(); 16 * 16 * 16],
            frames: 0,
            total: 0,
            neutral: 0,
            edge: 0,
            black: 0,
            white: 0,
            chroma: 0.,
            contrast: 0.,
            neighbors: 0,
        }
    }
}
impl Accumulator {
    pub fn measure(
        &mut self,
        img: &Image16,
        time: f64,
        range: usize,
        area: Area,
        bars: bool,
    ) -> Res<(Frame, Observation)> {
        self.measure_frame(img, time, range, area, bars, true)
    }
    pub(crate) fn measure_cut(
        &mut self,
        img: &Image16,
        time: f64,
        bars: bool,
    ) -> Res<(Frame, Observation)> {
        self.measure_frame(img, time, 0, Area::default(), bars, false)
    }
    fn measure_frame(
        &mut self,
        img: &Image16,
        time: f64,
        range: usize,
        area: Area,
        bars: bool,
        analyze: bool,
    ) -> Res<(Frame, Observation)> {
        area.validate()?;
        if img.data.len() != img.w * img.h * 6 {
            return Err("单帧长度与解码尺寸不符".into());
        }
        let (mx, my) = if bars {
            (img.margins(true), img.margins(false))
        } else {
            (0, 0)
        };
        let l = ((area.x * img.w as f64).round() as usize).max(mx);
        let t = ((area.y * img.h as f64).round() as usize).max(my);
        let r = (((area.x + area.w) * img.w as f64).round() as usize).min(img.w - mx);
        let b = (((area.y + area.h) * img.h as f64).round() as usize).min(img.h - my);
        if l + 4 > r || t + 4 > b {
            return Err("取样框内有效像素不足，可关闭黑边排除或扩大取样框".into());
        }
        let (w, h) = (r - l, b - t);
        let used = Area {
            x: l as f64 / img.w as f64,
            y: t as f64 / img.h as f64,
            w: w as f64 / img.w as f64,
            h: h as f64 / img.h as f64,
        };
        let n = (w * h) as f64;
        let usable = analyze && w >= 48 && h >= 27 && n >= 1920.;
        let mut profile = Vec::with_capacity(if usable { w * h } else { 0 });
        let mut slices: [Vec<[f64; 3]>; 7] = std::array::from_fn(|_| Vec::new());
        let mut p = [0u64; 256];
        let mut hi = [0u64; 72];
        let mut dense = [0u64; 28];
        let mut pattern = [Bucket::default(); 144];
        let mut local = [[0.0f64; 5]; 120];
        let mut centres = [Bucket::default(); 144];
        let xs = cell_indices(w, 16);
        let ys = cell_indices(h, 9);
        let mut avg = Bucket::default();
        let (mut dark, mut bright) = (Bucket::default(), Bucket::default());
        let mut dull = 0;
        let mut delta = 0.;
        let mut last = vec![0.; w];
        for y in t..b {
            let mut prev = 0.;
            for x in l..r {
                let code = img.at(x, y);
                let v = oklab(code);
                if usable {
                    profile.push(v);
                }
                let [s, a, c] = v;
                let chroma = a.hypot(c);
                let j = (s * 255.).round().clamp(0., 255.) as usize;
                p[j] += 1;
                avg.put(v, chroma);
                if s < 0.4 {
                    dark.put(v, chroma);
                }
                if s >= 0.68 {
                    bright.put(v, chroma);
                }
                if s < 0.06 {
                    self.black += 1;
                }
                if s >= 0.97 {
                    self.white += 1;
                }
                if code.into_iter().any(|z| z == 65535 || z == 0) {
                    self.edge += 1;
                }
                if x != l {
                    delta += (s - prev).abs();
                }
                if y != t {
                    delta += (s - last[x - l]).abs();
                }
                last[x - l] = s;
                prev = s;
                let day = index(s, 16);
                dense[day] += 1;
                self.curve[index(s, 64)].put(v, chroma);
                let tile = (y - t) * 3 / h * 4 + (x - l) * 4 / w;
                self.spatial[tile].put(v, chroma);
                let bin = &mut local[10 * tile + index(s, 10)];
                let c2 = a * a + c * c;
                let pigment = c2 / (s.max(0.30) * 0.064).powi(2);
                let weight = 1. / (1. + pigment * pigment);
                bin[0] += weight;
                bin[1] += weight * s;
                bin[2] += weight * a;
                bin[3] += weight * c;
                bin[4] += weight * c2;
                let (row, cy) = ys[y - t];
                let (col, cx) = xs[x - l];
                let cell = row * 16 + col;
                pattern[cell].put(v, chroma);
                if cy && cx {
                    centres[cell].put(v, chroma)
                }
                let qa = index((a + 0.32) / 0.64, 16);
                let qb = index((c + 0.32) / 0.64, 16);
                self.colors[day * 256 + qa * 16 + qb].put(v, chroma);
                self.volume[day / 2 * 64 + qa / 2 * 8 + qb / 2] += 1;
                let k = (s * 10.) as usize;
                if (2..=8).contains(&k) {
                    slices[k - 2].push(v);
                }
                if chroma < 0.015 {
                    dull += 1;
                } else {
                    let bin = index(c.atan2(a).to_degrees().rem_euclid(360.) / 360., 72);
                    hi[bin] += 1;
                    dense[16 + bin / 6] += 1;
                    self.hues[bin].put(v, chroma);
                    self.hc[bin * 64 + index(chroma / 0.36, 64)] += 1;
                    self.hl[bin * 16 + day] += 1;
                }
            }
        }
        let active = (0..72)
            .filter(|&i| hi[i] as f64 >= n * 0.01)
            .collect::<Vec<_>>();
        for i in &active {
            for j in &active {
                self.occur[*i * 72 + *j] += 1;
            }
        }
        self.frames += 1;
        self.total += w * h;
        self.neutral += dull;
        self.contrast += delta;
        self.chroma += avg.ch;
        let neighbors = (w - 1) * h + (h - 1) * w;
        self.neighbors += neighbors;
        for (i, count) in p.iter().enumerate() {
            self.levels[i] += count;
        }
        let mut bands = Vec::new();
        for (id, data) in slices.iter().enumerate() {
            let count = ((data.len() as f64) * 14400. / n).round() as usize;
            if data.len() < 16 || count < 32 {
                continue;
            }
            let light = data.iter().map(|v| v[0]).sum::<f64>() / data.len() as f64;
            let ab = [1, 2].map(|j| median(&mut data.iter().map(|v| v[j]).collect::<Vec<_>>()));
            let spread = median(
                &mut data
                    .iter()
                    .map(|v| (v[1] - ab[0]).hypot(v[2] - ab[1]))
                    .collect::<Vec<_>>(),
            );
            bands.push(Band {
                index: id as u8,
                count,
                light,
                ab,
                spread,
            });
        }
        let [s, a, b] = avg.mean();
        let frame = Frame {
            time,
            group: 0,
            range,
            area: used,
            pixels: w * h,
            p05: quantile(&p, 0.05),
            median: quantile(&p, 0.5),
            p95: quantile(&p, 0.95),
            mean: s,
            contrast: delta / neighbors as f64,
            chroma: avg.ch / n,
            neutral: dull as f64 / n,
            a,
            b,
            low: dark.n as f64 / n,
            high: bright.n as f64 / n,
            shadow: (dark.n > 0).then(|| dark.mean()),
            light: (bright.n > 0).then(|| bright.mean()),
            swatch: rgb(avg.mean()),
            density: dense.map(|v| v as f64 / n).to_vec(),
            cut: 0.,
            scene: 0,
        };
        Ok((
            frame,
            Observation {
                group: 0,
                bands,
                // Preserve the calibration's 160x90 reference count. A tiny ROI
                // can still be measured directly, without promoting a few pixels
                // to evidence for the common grade.
                profile: crate::model::reference::summarize(&mut profile, w, h),
                local: if usable {
                    local
                        .into_iter()
                        .map(|bin| bin.map(|v| (v * 14400. / n) as f32))
                        .collect()
                } else {
                    Vec::new()
                },
                pattern: pattern.map(|p| p.mean()[0].clamp(0., 1.)).to_vec(),
                samples: if w >= 16 && h >= 9 {
                    crate::model::encode_cells(centres.iter().map(Bucket::mean))
                } else {
                    String::new()
                },
            },
        ))
    }
    pub fn finish(self) -> Charts {
        let total = self.total.max(1) as f64;
        let norm = |v: &[u64], n: f64| v.iter().map(|&x| x as f64 / n).collect::<Vec<f64>>();
        let curve = self
            .curve
            .iter()
            .map(|b| {
                let [l, a, c] = b.mean();
                let n = b.n.max(1) as f64;
                [
                    b.n as f64 / total,
                    l,
                    a,
                    c,
                    b.ch / n,
                    (b.square / n - a * a - c * c).max(0.).sqrt(),
                ]
            })
            .collect();
        let hue = self
            .hues
            .iter()
            .enumerate()
            .map(|(i, b)| {
                let top = if b.n == 0 {
                    0.
                } else {
                    quantile(&self.hc[i * 64..i * 64 + 64], 0.9) * 0.36
                };
                [
                    b.n as f64 / total,
                    b.mean()[0],
                    b.ch / b.n.max(1) as f64,
                    top,
                ]
            })
            .collect();
        Charts {
            samples: self.frames,
            pixels: self.total,
            curve,
            hue,
            light_hue: norm(&self.hl, total),
            occur: norm(&self.occur, self.frames.max(1) as f64),
            volume: norm(&self.volume, total),
            spatial: self.spatial.iter().map(Bucket::mean).collect(),
            palette: palette(&self.colors, total),
            levels: norm(&self.levels, total),
            near_black: self.black as f64 / total,
            near_white: self.white as f64 / total,
            channel_edge: self.edge as f64 / total,
            neutral: self.neutral as f64 / total,
            chroma: self.chroma / total,
            local: self.contrast / self.neighbors.max(1) as f64,
            tonal_range: [0.01, 0.05, 0.5, 0.95, 0.99].map(|v| quantile(&self.levels, v)),
        }
    }
}
