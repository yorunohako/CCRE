//! A creative rendering of a measured palette, separate from grade recovery.
//! All colors and residuals are in display OKLab. Only the fitted parameters
//! are in darktable wheel coordinates.
use super::{Grade, Normal, Row, V, apply, magnitude, polar};
use crate::{color::Frame, model::Observation, response::RESPONSE};
use serde::Serialize;
use std::collections::BTreeMap;

const N: usize = 7;

#[derive(Debug, Serialize)]
pub struct Style {
    pub frames: usize,
    pub groups: usize,
    pub chroma: f64,
    pub span: f64,
    pub neutral: f64,
    /// Relative hue mass after circular smoothing. Neutral pixels have no hue.
    pub hues: [f64; 12],
    pub concentration: f64,
    pub weights: [f64; N],
    pub levels: [Look; 3],
}

#[derive(Debug, Serialize)]
pub struct Look {
    pub grade: Grade,
    pub tone: V,
    /// Predicted displacement of neutral samples at L = 0.25, 0.35, …, 0.85.
    pub bands: [V; N],
}

#[derive(Clone, Copy, Default)]
struct Zone {
    weight: f64,
    base: V,
    body: V,
}
#[derive(Default)]
struct Group {
    frames: usize,
    chroma: f64,
    span: f64,
    neutral: f64,
    hues: [f64; 12],
    zones: [Zone; N],
}

fn bounded(v: V, radius: f64) -> V {
    let k = radius / magnitude(v).max(radius);
    v.map(|x| x * k)
}

impl Group {
    fn add(&mut self, f: &Frame, obs: &Observation) {
        self.frames += 1;
        self.chroma += f.chroma;
        self.neutral += f.neutral;
        self.span += f.p95 - f.p05;
        for (x, p) in self.hues.iter_mut().zip(&f.density[16..]) {
            *x += p;
        }
        for b in &obs.bands {
            // Use low-pigment evidence across tiles for the ambient cast.
            // Keep a separate estimate of the actual colored surfaces.
            let i = b.index as usize;
            let mut mass = 0.;
            let mut cast = [0.; 2];
            for tile in obs.local.chunks_exact(10) {
                let bin = tile[i + 2];
                let n = bin[0] as f64;
                if n < 1. {
                    continue;
                }
                let w = n.sqrt();
                mass += w;
                for j in 0..2 {
                    cast[j] += w * bin[j + 2] as f64 / n;
                }
            }
            let base = if mass > 0. {
                bounded(cast.map(|x| x / (mass + 3.)), 0.035)
            } else {
                bounded(b.ab, 0.012)
            };
            let body = bounded(b.ab, 0.065);
            let zone = &mut self.zones[i];
            // area is normalized to the same 160x90 reference in color.rs
            let w = (b.count as f64 / 720.).min(1.).sqrt() / (1. + (b.spread / 0.055).powi(2));
            zone.weight += w;
            for j in 0..2 {
                zone.base[j] += base[j] * w;
                zone.body[j] += body[j] * w;
            }
        }
    }
}

fn trimmed(groups: &[Group], field: impl Fn(&Group) -> f64) -> f64 {
    let mut v: Vec<_> = groups.iter().map(|g| field(g) / g.frames as f64).collect();
    v.sort_by(f64::total_cmp);
    let t = v.len() / 10;
    let keep = &v[t..v.len() - t];
    keep.iter().sum::<f64>() / keep.len() as f64
}

// For each lightness, reduce the influence of shots far from the group
// consensus. Concentration is the length of the vector sum / sum of lengths.
fn consensus(groups: &[Group], bin: usize) -> (Zone, f64) {
    let mut z = Zone::default();
    let mut agreement = 0.;
    for pass in 0..3 {
        let mut next = Zone::default();
        let mut length = 0.;
        for g in groups {
            let v = g.zones[bin];
            if v.weight == 0. {
                continue;
            }
            let base = v.base.map(|x| x / v.weight);
            let body = v.body.map(|x| x / v.weight);
            let error = magnitude(super::diff(body, z.body));
            let w = v.weight / g.frames as f64
                * if pass == 0 {
                    1.
                } else {
                    0.025 / error.max(0.025)
                };
            next.weight += w;
            length += w * magnitude(body);
            for j in 0..2 {
                next.base[j] += base[j] * w;
                next.body[j] += body[j] * w;
            }
        }
        if next.weight == 0. {
            break;
        }
        agreement = magnitude(next.body) / length.max(1e-8);
        z = Zone {
            weight: next.weight / groups.len() as f64,
            base: next.base.map(|x| x / next.weight),
            body: next.body.map(|x| x / next.weight),
        };
    }
    (z, agreement.clamp(0., 1.))
}

pub(crate) fn extract(
    frames: &[Frame],
    observations: &[Observation],
    indices: impl IntoIterator<Item = usize>,
) -> Option<Style> {
    let mut by_time = BTreeMap::<usize, Group>::new();
    for i in indices {
        let f = &frames[i];
        if f.pixels == 0 || f.mean < 0.05 || f.mean > 0.98 || f.p95 - f.p05 < 0.10 {
            continue;
        }
        by_time.entry(f.group).or_default().add(f, &observations[i]);
    }
    if by_time.is_empty() {
        return None;
    }
    let groups: Vec<_> = by_time.into_values().collect();
    let span = trimmed(&groups, |g| g.span);
    let chroma = trimmed(&groups, |g| g.chroma);
    let neutral = trimmed(&groups, |g| g.neutral);
    let mut hues = [0.; 12];
    for g in &groups {
        for (i, h) in hues.iter_mut().enumerate() {
            *h += (g.hues[(i + 11) % 12] + 2. * g.hues[i] + g.hues[(i + 1) % 12])
                / (4. * g.frames as f64);
        }
    }
    let mass = hues.iter().sum::<f64>();
    let concentration = if mass > 1e-8 {
        for h in &mut hues {
            *h /= mass;
        }
        // 3/8 is the squared mass of a single hue after the 1:2:1 kernel.
        let power = hues.iter().map(|x| x * x).sum::<f64>();
        ((power - 1. / 12.) / (0.375 - 1. / 12.)).clamp(0., 1.)
    } else {
        0.
    };
    let zones: [_; N] = std::array::from_fn(|i| consensus(&groups, i));
    let weights = zones.map(|(z, _)| z.weight.sqrt());
    let n = groups.len();
    let levels = std::array::from_fn(|level| {
        // Re-solve the linearized darktable response for each intent. The low
        // setting uses recurring casts, higher settings allow more scene color
        // and more support from less frequently occupied luminance bands.
        let confidence = (n as f64 / (n as f64 + 2.)).sqrt();
        let surface = [0.12, 0.40, 0.74][level] * (1. - 0.45 * concentration);
        let strength = [0.44, 0.80, 1.22][level] * (0.65 + 0.35 * confidence);
        let mut eq = Normal::default();
        for (i, (z, agreement)) in zones.iter().enumerate() {
            if z.weight <= 0. {
                continue;
            }
            let trust = agreement.powf([1.6, 1., 0.55][level]);
            let y = std::array::from_fn(|j| {
                strength
                    * ((1. - surface) * z.base[j] * (0.45 + 0.55 * trust)
                        + surface * z.body[j] * trust)
            });
            let row = Row {
                x: RESPONSE[i],
                y,
                w: z.weight.powf([1., 0.70, 0.45][level]),
            };
            eq.add(&row, row.w);
        }
        let mut p = eq.solution([0.012, 0.006, 0.003][level]);
        // Do not extrapolate a missing endpoint from the opposite one.
        for (axis, range) in [(0, 0..3), (2, 4..7)] {
            let coverage = weights[range].iter().copied().fold(0., f64::max);
            let cap = [0.024, 0.047, 0.074][level] * (coverage / 0.27).min(1.);
            let gain = (cap / p[axis].hypot(p[axis + 1]).max(1e-9)).min(1.);
            for x in &mut p[axis..axis + 2] {
                *x *= gain;
            }
        }
        // Artistic pivots, not fitted to any test photograph. A narrow
        // palette should not boost every foreground color to the same degree.
        let chromatic = (chroma / 0.035).max(0.01).ln() - 0.25 * concentration * neutral;
        let chroma_move = chromatic.tanh()
            * if chromatic < 0. {
                [0.32, 0.64, 1.][level]
            } else {
                [0.11, 0.23, 0.38][level]
            };
        let contrast = ((span - 0.55) / 0.27).tanh() * [0.065, 0.135, 0.22][level];
        let tone = [chroma_move, contrast].map(|x| (x * 1000.).round() / 1000.);
        Look {
            grade: polar(p),
            tone,
            bands: RESPONSE.map(|m| apply(m, p)),
        }
    });
    Some(Style {
        frames: groups.iter().map(|g| g.frames).sum(),
        groups: n,
        chroma,
        span,
        neutral,
        hues,
        concentration,
        weights,
        levels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::{Accumulator, Area, Image16, display_rgb};

    // Two equally sized patches, through the same planar GBR measurement as a movie.
    fn patches(group: usize, lab: [[f64; 3]; 2]) -> (Frame, Observation) {
        let (w, h) = (64, 32);
        let rgb = lab.map(display_rgb);
        let mut bytes = Vec::with_capacity(w * h * 6);
        for channel in [1, 2, 0] {
            for pixel in rgb {
                let code = (pixel[channel] * 65535.).round() as u16;
                for _ in 0..w * h / 2 {
                    bytes.extend(code.to_le_bytes());
                }
            }
        }
        let (mut f, mut obs) = Accumulator::default()
            .measure(
                &Image16 { data: &bytes, w, h },
                group as f64,
                0,
                Area::default(),
                false,
            )
            .unwrap();
        f.group = group;
        obs.group = group;
        (f, obs)
    }

    fn sample(lab: [[f64; 3]; 2]) -> Option<Style> {
        let (frame, obs) = patches(0, lab);
        extract(&[frame], &[obs], [0])
    }

    #[test]
    fn empty_or_flat_material_yields_no_style() {
        assert!(extract(&[], &[], []).is_none());
        for pixel in [[0.; 3], [1., 0., 0.], [0.55, 0.08, 0.05]] {
            assert!(sample([pixel; 2]).is_none());
        }
    }

    #[test]
    fn grayscale_controls_contrast_without_inventing_a_cast() {
        let wide = sample([[0.25, 0., 0.], [0.85, 0., 0.]]).unwrap();
        let narrow = sample([[0.45, 0., 0.], [0.65, 0., 0.]]).unwrap();
        for (s, direction) in [(wide, 1.), (narrow, -1.)] {
            assert_eq!(s.hues, [0.; 12]);
            for look in &s.levels {
                assert!(look.grade[0] < 1e-5 && look.grade[2] < 1e-5);
                assert!(look.tone[0] < 0.);
                assert!(look.tone[1] * direction > 0.);
            }
            for pair in s.levels.windows(2) {
                assert!(pair[0].tone[0] > pair[1].tone[0]);
                assert!(pair[0].tone[1].abs() < pair[1].tone[1].abs());
            }
        }
    }

    #[test]
    fn reversing_the_same_two_colors_across_lightness_reverses_the_split() {
        for sign in [-1., 1.] {
            let b = 0.02 * sign;
            let s = sample([[0.25, 0., b], [0.85, 0., -b]]).unwrap();
            let mut previous = 0.;
            for look in s.levels {
                let shadow = look.bands[0][1] * sign;
                let light = look.bands[6][1] * sign;
                assert!(shadow > 0. && light < 0.);
                assert!(shadow - light > previous);
                previous = shadow - light;
            }
        }
    }

    #[test]
    fn one_sided_material_does_not_tint_the_missing_endpoint() {
        for (lo, hi, active, missing) in [(0.25, 0.45, 0, 2), (0.65, 0.85, 2, 0)] {
            let s = sample([[lo, 0., 0.02], [hi, 0., 0.02]]).unwrap();
            for look in s.levels {
                assert!(look.grade[active] > 0.);
                assert_eq!(look.grade[missing], 0.);
            }
        }
    }

    #[test]
    fn repeated_frames_in_one_time_group_do_not_outweigh_another_group() {
        let (a, x) = patches(0, [[0.25, 0., 0.02], [0.85, 0., -0.02]]);
        let (b, y) = patches(1, [[0.25, 0., 0.], [0.65, 0., 0.]]);
        let frames = [a.clone(), a.clone(), a.clone(), a, b];
        let observations = [x.clone(), x.clone(), x.clone(), x, y];
        let even = extract(&frames, &observations, 3..5).unwrap();
        let repeated = extract(&frames, &observations, 0..5).unwrap();
        assert_eq!((repeated.frames, repeated.groups), (5, 2));
        for (a, b) in even.levels.iter().zip(&repeated.levels) {
            assert_eq!(a.tone, b.tone);
            for (x, y) in a.grade.iter().zip(b.grade) {
                assert!((x - y).abs() < 1e-9);
            }
        }
    }
}
