//! All fits are made from the observed bands. No filename, film identity or user label enters a fit.
use crate::{Res, lut::Grade, response::RESPONSE};
use serde::{Deserialize, Serialize};
mod calibration;
pub(crate) mod reference;
mod spatial;
pub mod style;
mod tint;
pub use spatial::estimate;
pub(crate) use spatial::group_reference;
mod inverse;
pub(crate) use inverse::encode_cells;
pub use inverse::{Paired, paired};
type V = [f64; 2];
type M = [[f64; 4]; 2];
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Band {
    pub index: u8,
    pub count: usize,
    pub light: f64,
    pub ab: V,
    pub spread: f64,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Observation {
    pub group: usize,
    pub bands: Vec<Band>,
    pub pattern: Vec<f64>,
    /// Twelve tiles, each with ten weighted tonal bins. Transient, never sent to WebView.
    #[serde(skip)]
    pub(crate) local: Vec<[f32; 5]>,
    /// Per-tone chromaticity and local contrast, excluded from exports.
    #[serde(skip)]
    pub(crate) profile: Vec<[f32; 3]>,
    #[serde(default)]
    pub samples: String,
}
#[derive(Serialize, Default)]
pub struct Estimate {
    pub grade: Option<Grade>,
    pub direct: Option<Grade>,
    pub reference: Option<Grade>,
    pub coverage: V,
    pub corroboration: V,
    pub reason: String,
    pub usable: usize,
    pub distinct: usize,
    pub method: &'static str,
    pub reference_method: &'static str,
    pub floor: f64,
    pub shadow_support: f64,
    pub light_support: f64,
    pub edge: f64,
    pub highlight_edge: f64,
    pub route: &'static str,
    pub light_spread: f64,
    pub shadow_trim: f64,
    pub uncertain_trim: f64,
    pub supports: usize,
    pub retained: usize,
    pub folds: usize,
    pub low: f64,
    pub high: f64,
    pub angle: f64,
    pub split: f64,
    pub evidence: Vec<Evidence>,
}
#[derive(Serialize)]
pub struct Evidence {
    group: usize,
    tint: f64,
    weight: f64,
    agrees: bool,
    delta: V,
}
#[derive(Clone)]
struct Row {
    x: M,
    y: V,
    w: f64,
}
pub fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return 0.;
    }
    let n = v.len();
    let (lower, middle, _) = v.select_nth_unstable_by(n / 2, f64::total_cmp);
    if n % 2 == 1 {
        *middle
    } else {
        (*middle + lower.iter().copied().fold(f64::NEG_INFINITY, f64::max)) * 0.5
    }
}
fn design(l: f64) -> M {
    let p = ((l - 0.25) * 10.).clamp(0., 6.);
    let l = p.floor() as usize;
    let r = (l + 1).min(6);
    let mut x = RESPONSE[l];
    for j in 0..2 {
        for k in 0..4 {
            x[j][k] += (RESPONSE[r][j][k] - x[j][k]) * p.fract();
        }
    }
    x
}
fn diff(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1]]
}
fn magnitude(a: V) -> f64 {
    a[0].hypot(a[1])
}
fn angle(a: V, b: V) -> f64 {
    ((a[0] * b[0] + a[1] * b[1]) / (magnitude(a) * magnitude(b)).max(1e-9))
        .clamp(-1., 1.)
        .acos()
        .to_degrees()
}
fn dot(a: [f64; 4], b: [f64; 4]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}
fn apply(m: M, v: Grade) -> V {
    [dot(m[0], v), dot(m[1], v)]
}
fn polar(p: Grade) -> Grade {
    let mut out = [0.; 4];
    for j in [0, 2] {
        let c = p[j].hypot(p[j + 1]);
        if c > 1e-8 {
            out[j] = c.min(0.08);
            out[j + 1] = p[j + 1].atan2(p[j]).to_degrees().rem_euclid(360.);
        }
    }
    out
}
fn endpoints(p: Grade) -> [V; 2] {
    let mut xy = [0.; 4];
    for j in [0, 2] {
        let h = p[j + 1].to_radians();
        xy[j] = p[j] * h.cos() * 100.;
        xy[j + 1] = p[j] * h.sin() * 100.;
    }
    [apply(RESPONSE[0], xy), apply(RESPONSE[6], xy)]
}
fn solve(mut a: [[f64; 4]; 4], mut b: Grade) -> Grade {
    // Symmetric positive definite with a fixed diagonal regularizer.
    for k in 0..4 {
        for j in k + 1..4 {
            let s = a[j][k] / a[k][k];
            for i in k..4 {
                a[j][i] -= s * a[k][i];
            }
            b[j] -= s * b[k];
        }
    }
    for i in (0..4).rev() {
        for j in i + 1..4 {
            b[i] -= a[i][j] * b[j];
        }
        b[i] /= a[i][i];
    }
    b
}
fn fit_direct(rows: &[Row]) -> Grade {
    let mut v = [0.; 4];
    for step in 0..5 {
        let mut eq = Normal::default();
        for row in rows {
            let weight = if step == 0 {
                row.w
            } else {
                row.robust_weight(v, 0.009)
            };
            eq.add(row, weight);
        }
        v = eq.solution(0.002);
    }
    polar(v)
}

impl Row {
    fn robust_weight(&self, v: Grade, scale: f64) -> f64 {
        self.w / (magnitude(diff(apply(self.x, v), self.y)) / scale).max(1.)
    }
}

#[derive(Clone, Default)]
struct Normal {
    a: [[f64; 4]; 4],
    b: Grade,
    weight: f64,
}
impl Normal {
    fn add(&mut self, row: &Row, w: f64) {
        self.weight += w;
        for j in 0..2 {
            let x = row.x[j];
            for k in 0..4 {
                let xt = w * x[k];
                self.b[k] += xt * row.y[j];
                for z in 0..4 {
                    self.a[k][z] += xt * x[z];
                }
            }
        }
    }
    fn accumulate(&mut self, other: &Normal, sign: f64) {
        self.weight += sign * other.weight;
        for i in 0..4 {
            self.b[i] += sign * other.b[i];
            for j in 0..4 {
                self.a[i][j] += sign * other.a[i][j];
            }
        }
    }
    fn solution(&self, ridge: f64) -> Grade {
        if self.weight <= 1e-12 {
            return [0.; 4];
        }
        let mut a = self.a;
        for i in 0..4 {
            a[i][i] += ridge * self.weight;
        }
        solve(a, self.b)
    }
}
fn direct(frames: &[Observation]) -> Option<Grade> {
    let mut rows = Vec::new();
    let mut low = false;
    let mut high = false;
    for f in frames {
        for b in &f.bands {
            low |= b.light < 0.45;
            high |= b.light > 0.6;
            rows.push(Row {
                x: design(b.light),
                y: b.ab,
                w: 1. / f.bands.len() as f64,
            });
        }
    }
    if !low && !high {
        return None;
    }
    let mut p = fit_direct(&rows);
    if !low {
        p[..2].fill(0.);
    }
    if !high {
        p[2..].fill(0.);
    }
    Some(p)
}
