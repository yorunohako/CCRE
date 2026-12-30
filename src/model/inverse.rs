//! Calibrated two-wheel fit, only for versions of the same sequence.
//! 16×9 full-cell lightness checks registration. Inversion uses separate
//! central samples in continuous OKLab to avoid differencing quantized previews.
use super::{Grade, Observation, Res, design, median, polar, solve};
use crate::{
    color::{display_lab, display_rgb},
    lut,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;

type Lab = [f64; 3];
const CELLS: usize = 144;
const BYTES: usize = CELLS * 6;
const MAX_SAMPLES: usize = 1120;

pub(crate) fn encode_cells(cells: impl Iterator<Item = Lab>) -> String {
    let mut data = Vec::with_capacity(BYTES);
    for [l, a, b] in cells {
        data.extend(((l.clamp(0., 1.) * 65535.).round_ties_even() as u16).to_le_bytes());
        for v in [a, b] {
            data.extend(((v * 32767.).round_ties_even() as i16).to_le_bytes())
        }
    }
    STANDARD.encode(data)
}
struct Grid([u8; BYTES]);
impl Grid {
    fn decode(s: &str) -> Res<Self> {
        if s.is_empty() {
            return Err("取样框过小，请扩大至 16 × 9 个采样像素以上再做同源拟合".into());
        }
        let mut out = Self([0; BYTES]);
        if s.len() != BYTES * 4 / 3 || STANDARD.decode_slice(s, &mut out.0) != Ok(BYTES) {
            return Err("参考帧缺少有效的分区颜色数据，请重新分析".into());
        }
        Ok(out)
    }
    fn read(&self, i: usize) -> Lab {
        let k = i * 6;
        let raw = |off: usize| [self.0[k + off], self.0[k + off + 1]];
        [
            u16::from_le_bytes(raw(0)) as f64 / 65535.,
            i16::from_le_bytes(raw(2)) as f64 / 32767.,
            i16::from_le_bytes(raw(4)) as f64 / 32767.,
        ]
    }
}
fn usable(l: f64) -> bool {
    l > 0.16 && l < 0.93
}
fn distance(a: Lab, b: Lab) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
#[derive(Serialize, Default)]
pub struct Paired {
    pub grade: Grade,
    pub aligned: usize,
    pub pairs: usize,
    pub avg_light_error: f64,
    pub samples: usize,
    pub residual: f64,
    pub improvement: f64,
}
struct Sample {
    source: Lab,
    target: Lab,
    rgb: Lab,
}
#[derive(Default)]
struct System {
    a: [[f64; 4]; 4],
    b: Grade,
}
impl System {
    fn add(&mut self, m: Grade, y: f64, w: f64) {
        for k in 0..4 {
            self.b[k] += w * m[k] * y;
            for j in 0..4 {
                self.a[k][j] += w * m[k] * m[j]
            }
        }
    }
    fn step(mut self, ridge: f64) -> Grade {
        for i in 0..4 {
            self.a[i][i] += ridge
        }
        solve(self.a, self.b)
    }
}
fn predict(samples: &[Sample], v: Grade) -> Res<Vec<Lab>> {
    let grid = lut::make(polar(v))?;
    Ok(samples
        .iter()
        .map(|s| display_lab(lut::interpolate(&grid, s.rgb)))
        .collect())
}
fn invert(samples: &[Sample], result: &mut Paired) -> Res<()> {
    let n = samples.len();
    let weight = 1. / n as f64;
    let mut initial = System::default();
    let mut clear = 0;
    let mut baseline = Vec::with_capacity(n);
    let mut loss = 0.;
    let mut low = 0;
    let mut high = 0;
    for s in samples {
        let d = distance(s.target, s.source);
        clear += usize::from(d < 0.00008);
        loss += d;
        baseline.push(d);
        let l = s.source[0];
        low += usize::from(l < 0.48);
        high += usize::from(l > 0.54);
        for (j, m) in design(l).into_iter().enumerate() {
            initial.add(
                m.map(|v| v * (l / 0.25).min(1.)),
                s.target[1 + j] - s.source[1 + j],
                weight,
            );
        }
    }
    // Identical input must bypass module activation, even for a single frame.
    if clear * 5 > n * 4 {
        result.residual = loss * weight;
        return Ok(());
    }
    if low < 4 || high < 4 {
        return Err(
            "缺少足够的暗部或高光位置，无法区分两区变化。请添加明暗层次更丰富的同源画面。".into(),
        );
    }
    let mut v = initial.step(0.0005);
    const H: f64 = 0.0001;
    for _ in 0..4 {
        let z = predict(samples, v)?;
        let mut norm = samples
            .iter()
            .zip(&z)
            .map(|(s, &p)| distance(s.target, p))
            .collect::<Vec<_>>();
        let delta = (2. * median(&mut norm)).max(0.0018);
        let mut perturb = Vec::with_capacity(4);
        for k in 0..4 {
            let mut q = v;
            q[k] += H;
            perturb.push(predict(samples, q)?)
        }
        let mut system = System::default();
        for (i, s) in samples.iter().enumerate() {
            let w = weight / (distance(s.target, z[i]) / delta).max(1.);
            for j in 0..3 {
                let row = std::array::from_fn(|k| (perturb[k][i][j] - z[i][j]) / H);
                system.add(row, s.target[j] - z[i][j], w);
            }
        }
        let step = system.step(0.001);
        for k in 0..4 {
            v[k] += 0.98 * step[k]
        }
        for k in [0, 2] {
            let denom = (v[k].hypot(v[k + 1]) / 0.08).max(1.);
            v[k] /= denom;
            v[k + 1] /= denom;
        }
        if step.iter().map(|x| x * x).sum::<f64>().sqrt() < 0.00003 {
            break;
        }
    }
    let fit = polar(v);
    let predicted = predict(samples, v)?;
    let err = samples
        .iter()
        .zip(predicted)
        .map(|(s, u)| distance(s.target, u))
        .sum::<f64>();
    result.residual = err * weight;
    result.improvement = 1. - err / loss;
    // Suppress changes at a compression-noise floor. A near-identity or a
    // photometrically incompatible pair should not replace the user's recipe.
    // Very weak pairs sometimes move only a small subset of samples after
    // quantization. Require stronger evidence when most differences vanish.
    let required = if fit[0].max(fit[2]) >= 0.008 {
        0.02
    } else if median(&mut baseline) < 0.00008 {
        1. / 3.
    } else {
        0.25
    };
    if result.improvement < required {
        return Err(
            "同源差异太弱，或两区分色无法解释差异。请核对帧位置、裁切和压缩差异。已保留现有配方。"
                .into(),
        );
    }
    result.grade = fit;
    Ok(())
}
pub fn paired(a: &[Observation], b: &[Observation]) -> Res<Paired> {
    if a.len() != b.len() || a.is_empty() || a.len() > 12000 {
        return Err("同源拟合要求两组选区帧数相同，且采样位置一一对应".into());
    }
    let mut aligned = Vec::new();
    let mut total = 0;
    let mut error = 0.;
    for (i, (f, r)) in a.iter().zip(b).enumerate() {
        if f.pattern.len() != CELLS
            || r.pattern.len() != CELLS
            || f.pattern
                .iter()
                .chain(&r.pattern)
                .any(|x| !(0.0..=1.0).contains(x))
        {
            return Err("参考帧的明度记录无效".into());
        }
        let rms = (f
            .pattern
            .iter()
            .zip(&r.pattern)
            .map(|(u, v)| (u - v).powi(2))
            .sum::<f64>()
            / CELLS as f64)
            .sqrt();
        let mean = r.pattern.iter().sum::<f64>() / CELLS as f64;
        let sd = (r.pattern.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / CELLS as f64).sqrt();
        if rms > 0.035 || sd < 0.025 || rms > sd * 0.28 {
            continue;
        }
        let reference = Grid::decode(&r.samples)?;
        let count = (0..CELLS).filter(|&k| usable(reference.read(k)[0])).count();
        aligned.push((i, count));
        error += rms;
        total += count;
    }
    let n = aligned.len();
    if n * 5 < a.len() * 4 {
        return Err(format!(
            "只有 {n} / {} 帧通过构图与明度核对。请选同一画面、同一时刻的两个版本。",
            a.len()
        ));
    }
    if total < 18 {
        return Err("可用的同源取样位置不足，请扩大选区或更换画面".into());
    }
    let limit = total.min(MAX_SAMPLES);
    let mut samples = Vec::with_capacity(limit);
    let mut seen = 0;
    for (i, count) in aligned {
        if seen + count <= samples.len() * total / limit {
            seen += count;
            continue;
        }
        let reference = Grid::decode(&b[i].samples)?;
        let frame = Grid::decode(&a[i].samples)?;
        for k in 0..CELLS {
            let source = reference.read(k);
            if !usable(source[0]) {
                continue;
            }
            if seen == samples.len() * total / limit {
                let target = frame.read(k);
                if [source, target].iter().any(|x| x[1].hypot(x[2]) > 0.44) {
                    return Err("取样颜色超出显示空间".into());
                }
                samples.push(Sample {
                    source,
                    target,
                    rgb: display_rgb(source),
                })
            }
            seen += 1;
        }
    }
    let mut out = Paired {
        pairs: a.len(),
        aligned: n,
        avg_light_error: error / n as f64,
        samples: samples.len(),
        ..Default::default()
    };
    invert(&samples, &mut out)?;
    Ok(out)
}
