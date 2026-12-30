//! Continuous colour reference and an independent check on a proposed split.
//! The predictor works from its own bounded, transient frame summaries. It has
//! no access to file names, photos, labels, alternative edits or network services.
use super::{
    Estimate, Grade, Observation, V,
    calibration::{BASIS, COEFFICIENTS, WEIGHTS},
    diff, magnitude, polar,
};
type Point = [f64; 3];
const TONES: usize = 12;
const WIDTH: usize = TONES * WEIGHTS.len();

#[inline]
fn band(light: f64) -> usize {
    ((light * TONES as f64) as usize).min(TONES - 1)
}
#[inline]
fn add(c: &mut Point, w: f64, x: f64, y: f64) {
    c[0] += w;
    c[1] += w * x;
    c[2] += w * y;
}
#[inline]
fn soft(r2: f64, scale: f64) -> f64 {
    1. / (1. + r2 / (scale * scale))
}

/// Three chromaticity kernels and two local contrasts at each of two radii.
/// Measurements use the selected region, excluding discarded letterboxing.
pub(crate) fn summarize(pixels: &mut [Point], w: usize, h: usize) -> Vec<[f32; 3]> {
    if pixels.is_empty() {
        return Vec::new();
    }
    debug_assert_eq!(pixels.len(), w * h);
    let mut stats = [[0.; 3]; WIDTH];
    let stride = w + 1;
    let mut integral = vec![[0.; 3]; stride * (h + 1)];
    for (y, row) in pixels.chunks_exact_mut(w).enumerate() {
        let mut acc = [0.; 3];
        for (x, p) in row.iter_mut().enumerate() {
            let l = p[0];
            p[1] /= l.max(0.06);
            p[2] /= l.max(0.06);
            for j in 0..3 {
                acc[j] += p[j];
                integral[(y + 1) * stride + x + 1][j] = integral[y * stride + x + 1][j] + acc[j];
            }
            if !(0.06..=0.976).contains(&l) {
                continue;
            }
            let d = p[1] * p[1] + p[2] * p[2];
            let i = band(l);
            for (offset, u) in [1., soft(d, 0.025), soft(d, 0.035).powi(2)]
                .into_iter()
                .enumerate()
            {
                add(&mut stats[i + TONES * offset], u, p[1], p[2]);
            }
        }
    }
    let radii = [((h + 45) / 90).max(1), ((h + 9) / 18).max(3)];
    for (scale, a) in radii.into_iter().enumerate() {
        let start = (3 + scale * 2) * TONES;
        for (y, row) in pixels.chunks_exact(w).enumerate() {
            let t = y.saturating_sub(a);
            let b = (y + a + 1).min(h);
            let top = &integral[t * stride..(t + 1) * stride];
            let bottom = &integral[b * stride..(b + 1) * stride];
            for (x, &[light, u, v]) in row.iter().enumerate() {
                if !(0.065..=0.974).contains(&light) {
                    continue;
                }
                let l = x.saturating_sub(a);
                let r = (x + a + 1).min(w);
                let n = ((r - l) * (b - t)) as f64;
                let mean = |i: usize| ((bottom[r][i] - bottom[l][i]) - (top[r][i] - top[l][i])) / n;
                let blur = mean(0);
                if !(0.06..=0.97).contains(&blur) {
                    continue;
                }
                let ax = u - mean(1);
                let ay = v - mean(2);
                let gap = light - blur;
                let g2 = gap * gap;
                let weight = g2 / (g2 + 0.0009) * soft(ax * ax + ay * ay, 0.012 + 0.26 * gap.abs());
                let strength = 0.1 * gap / (g2 + 0.000225);
                let mid = start + band((light + blur) * 0.5);
                add(
                    &mut stats[mid],
                    weight * soft(u * u + v * v, 0.065),
                    strength * ax,
                    strength * ay,
                );
                add(&mut stats[start + TONES + band(light)], weight, ax, ay);
            }
        }
    }
    let normalize = 14400. / pixels.len() as f64;
    stats
        .into_iter()
        .map(|v| v.map(|z| (z * normalize) as f32))
        .collect()
}
fn ramp(x: f64, low: f64, high: f64) -> f64 {
    let t = ((x - low) / (high - low)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn length(v: Grade) -> f64 {
    v.into_iter().map(|x| x * x).sum::<f64>().sqrt()
}
fn contract(v: Grade) -> Grade {
    let mut out = [0.; 4];
    for k in [0, 2] {
        let h = v[k].hypot(v[k + 1]);
        let ratio = (h / 0.024).powi(3);
        let amount = ((0.12 + ratio) / (1. + ratio) * 1.18).min(0.064 / h.max(1e-7));
        out[k] = v[k] * amount;
        out[k + 1] = v[k + 1] * amount;
    }
    out
}
fn decode(v: Grade) -> Grade {
    let mut u = [0.; 4];
    for k in [0, 2] {
        u[k] = v[k] * v[k + 1].to_radians().cos();
        u[k + 1] = v[k] * v[k + 1].to_radians().sin();
    }
    u
}
fn robust(points: &[(f64, V)], sigma: f64) -> V {
    let mut x = [0.; 2];
    for step in 0..=3 {
        let mut den = 0.;
        let mut num = [0.; 2];
        for &(w, y) in points {
            let h = if step == 0 {
                w
            } else {
                w / (magnitude(diff(y, x)) / sigma).max(1.)
            };
            num[0] += y[0] * h;
            num[1] += y[1] * h;
            den += h;
        }
        x = num.map(|v| v / den.max(1e-6))
    }
    x
}

pub(super) struct Profile {
    raw: Grade,
    mild: Grade,
    colour: Grade,
    area: V,
}

impl Profile {
    pub(super) fn fit<'a>(
        frames: &[Observation],
        groups: impl Iterator<Item = &'a [usize]>,
    ) -> Option<Self> {
        let mut bins = Vec::new();
        for ids in groups {
            let mut sum = [[0.; 3]; WIDTH];
            for &i in ids {
                let data = &frames[i].profile;
                if data.len() != WIDTH {
                    return None;
                }
                for (total, item) in sum.iter_mut().zip(data) {
                    for j in 0..3 {
                        total[j] += item[j] as f64;
                    }
                }
            }
            let scale = 4. / ids.len() as f64;
            for row in &mut sum {
                for value in row {
                    *value *= scale;
                }
            }
            bins.push(sum);
        }
        if bins.is_empty() {
            return None;
        }
        let n = bins.len() as f64;
        let mut area = [0.; 2];
        for row in &bins {
            for (side, start) in [0, 8].into_iter().enumerate() {
                area[side] +=
                    row[start..start + 4].iter().map(|x| x[0]).sum::<f64>() / (57600. * n);
            }
        }
        let mut points = Vec::with_capacity(bins.len());
        let mut raw = [0.; 4];
        let mut colour = [0.; 4];
        for (kind, [mass, sigma, gain]) in WEIGHTS.into_iter().enumerate() {
            for b in 1..11 {
                points.clear();
                let mut total = 0.;
                for sample in &bins {
                    let [count, x, y] = sample[kind * TONES + b];
                    if count < 3. {
                        continue;
                    }
                    let weight = count / (count + mass);
                    points.push((weight, [x / count, y / count]));
                    total += weight;
                }
                let a = robust(&points, sigma);
                let support = (total / (0.25 * n).min(2.6)).min(1.);
                let scale = gain * support / (magnitude(a) / (3. * sigma)).max(1.);
                let row = kind * 10 + b - 1;
                let coeff = COEFFICIENTS[row];
                for (i, axis) in BASIS.iter().enumerate() {
                    let z = scale * (axis[0] * a[0] + axis[1] * a[1]);
                    raw[i] += z * coeff[0];
                    raw[i + 2] += z * coeff[1];
                    for (w, out) in super::tint::RESPONSE[row].iter().zip(&mut colour) {
                        *out += z * w[i];
                    }
                }
            }
        }
        // The colour suggestion and strict gate share measurements only.
        // Use the two unmodified vectors to measure how strongly the
        // opposite endpoint projects onto each one. Regularize near grey.
        let [x, y, a, b] = colour;
        let dot = x * a + y * b;
        for (pair, t) in colour.chunks_exact_mut(2).zip(super::tint::SEPARATION) {
            let d = pair[0] * pair[0] + pair[1] * pair[1] + super::tint::KEEP.powi(2);
            let correction = (1. + t * dot / d).max(0.) / (1. - t * super::tint::SLOPE);
            pair[0] *= correction;
            pair[1] *= correction;
        }
        // Dampen small, easily confused signals independently at either end.
        for (pair, width) in colour.chunks_exact_mut(2).zip(super::tint::WIDTH) {
            let h = pair[0].hypot(pair[1]);
            let ratio = (h / width).powi(5);
            let gain = (ratio / (1. + ratio)).min(0.064 / h.max(1e-7));
            pair[0] *= gain;
            pair[1] *= gain;
        }
        Some(Self {
            raw,
            mild: contract(raw),
            colour,
            area,
        })
    }

    pub(super) fn apply(self, e: &mut Estimate) {
        e.coverage = self.area;
        // A pair cannot supply a leave-out estimate. Keep the same time
        // factor as a single observation until at least three groups survive.
        let n = if e.usable < 3 { 1. } else { e.distinct as f64 };
        // A few repeated compositions do not establish the second response.
        let mut sample = if n < 4. {
            e.reference_method = "R16";
            self.mild
        } else {
            e.reference_method = super::tint::METHOD;
            self.colour
        };
        let time = 0.53 + 0.47 * ramp(n, 1., 6.);
        let limits = [
            ramp(self.area[0], 0.001, 0.025),
            ramp(self.area[1], 0.0005, 0.012),
        ];
        for (i, value) in sample.iter_mut().enumerate() {
            *value *= time * limits[i / 2];
        }
        if length(sample) >= 0.002 {
            e.reference = Some(polar(sample));
        }
        let Some(old) = e.grade else { return };
        let source = decode(old);
        let mut signed = [0.; 2];
        let mut mix = [0.; 2];
        for j in 0..2 {
            let i = 2 * j;
            let n = old[i];
            signed[j] = (self.raw[i] * source[i] + self.raw[i + 1] * source[i + 1]) / n.max(1e-8);
            if n >= 0.004 {
                mix[j] = 0.25 * ramp(signed[j], 0.003, 0.008 + 0.35 * n);
            }
        }
        let visibility = ramp(self.area[1], 0.004, 0.018);
        let support = visibility.max(ramp(signed[1], 0.017, 0.032));
        // A dark subject does not establish a complementary highlight. If
        // several bright regions exist but the highlight fit is contradicted,
        // attenuate both wheels instead of leaving a new colour cast.
        let gain = if old[2] < 0.004 {
            [ramp(signed[0], 0.002, 0.012), support]
        } else {
            let conflict = ramp(signed[0] - signed[1], 0.004, 0.016)
                * visibility
                * (1. - ramp(signed[1], 0.004, 0.019));
            [1. - conflict, (1. - conflict) * support]
        };
        let mut out = [0.; 4];
        for i in 0..4 {
            out[i] = (source[i] + (self.mild[i] - source[i]) * mix[i / 2]) * gain[i / 2];
        }
        e.corroboration = gain;
        if length(out) < 0.010 {
            e.grade = None;
            e.reason = "material".into();
        } else {
            e.grade = Some(polar(out));
        }
    }
}
