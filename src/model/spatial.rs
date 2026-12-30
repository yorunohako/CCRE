//! Within-tile colour response, balanced across time groups. The affine part
//! of a local colour gradient is a nuisance term. Nothing here changes a pixel.
use super::*;
use crate::response::{DIRECTION, MAGNITUDE};
use std::collections::BTreeMap;

#[derive(Default)]
struct Cluster {
    frames: Vec<usize>,
    absolute: [[f64; 5]; 10],
}
#[derive(Default)]
struct Group {
    id: usize,
    start: usize,
    stop: usize,
    tint: f64,
    mass: f64,
}
struct Projection {
    groups: Vec<Group>,
    rows: Vec<Row>,
}

fn organize(frames: &[Observation]) -> BTreeMap<usize, Cluster> {
    let mut clusters = BTreeMap::<usize, Cluster>::new();
    for (ix, f) in frames.iter().enumerate() {
        if f.local.len() != 120 {
            continue;
        }
        let c = clusters.entry(f.group).or_default();
        c.frames.push(ix);
        for (j, m) in f.local.iter().enumerate() {
            for (sum, x) in c.absolute[j % 10].iter_mut().zip(m) {
                *sum += *x as f64;
            }
        }
    }
    clusters
}

fn distinct(
    frames: &[Observation],
    groups: &[Group],
    clusters: &BTreeMap<usize, Cluster>,
) -> usize {
    count_layouts(
        frames,
        groups.iter().map(|g| clusters[&g.id].frames.as_slice()),
    )
}

pub(crate) fn group_reference(frames: &[Observation], members: &[usize]) -> Option<Grade> {
    let mut times = BTreeMap::<usize, Vec<usize>>::new();
    for &i in members {
        if frames[i].local.len() == 120 {
            times.entry(frames[i].group).or_default().push(i);
        }
    }
    let groups = times.values().map(Vec::as_slice);
    let profile = reference::Profile::fit(frames, groups.clone())?;
    let mut result = Estimate {
        usable: times.len(),
        distinct: count_layouts(frames, groups),
        ..Default::default()
    };
    profile.apply(&mut result);
    result.reference
}
fn count_layouts<'a>(frames: &[Observation], groups: impl Iterator<Item = &'a [usize]>) -> usize {
    let mut seen: Vec<[f64; 144]> = Vec::with_capacity(36);
    for indices in groups {
        let mut p = [0.; 144];
        for &ix in indices {
            for (out, v) in p.iter_mut().zip(&frames[ix].pattern) {
                *out += v / indices.len() as f64;
            }
        }
        if seen.iter().all(|ref_grid| {
            p.iter()
                .zip(ref_grid)
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f64>()
                > 144. * 0.022f64.powi(2)
        }) {
            seen.push(p);
            if seen.len() == 36 {
                break;
            }
        }
    }
    seen.len()
}

fn summarize(bin: [f64; 5]) -> (f64, V, f64) {
    let n = bin[0].max(1e-8);
    let ab = [bin[2] / n, bin[3] / n];
    (
        bin[1] / n,
        ab,
        (bin[4] / n - ab[0] * ab[0] - ab[1] * ab[1]).max(0.),
    )
}

// Remove the local intercept and slope from both the measured chroma and
// the known response matrix. Different penalties preserve different amounts
// of common colour. W is a reliability within one tile, not a pixel count.
fn project(tile: &[[f32; 5]], penalty: V, rows: &mut Vec<Row>) -> (f64, f64) {
    let mut l = [0.; 7];
    let mut original: [Row; 7] = std::array::from_fn(|_| Row {
        x: [[0.; 4]; 2],
        y: [0.; 2],
        w: 0.,
    });
    let mut n = 0;
    let (mut total, mut tint) = (0., 0.);
    for bin in &tile[2..9] {
        let count = bin[0] as f64;
        if count < 4.25 {
            continue;
        }
        let (level, ab, var) = summarize(bin.map(f64::from));
        let pigment = magnitude(ab) / level.max(0.35);
        let w = (count / 14.).min(1.)
            / (1. + var / 0.038f64.powi(2))
            / (1. + (pigment / 0.098).powi(4));
        total += w;
        tint += w * pigment;
        let mut x = design(level);
        let k = (level / 0.25).min(1.);
        for element in x.iter_mut().flatten() {
            *element *= k
        }
        l[n] = level;
        original[n] = Row { x, y: ab, w };
        n += 1;
    }
    if n < 3 || l[n - 1] - l[0] < 0.18 {
        return (0., 0.);
    }
    let mut aa = penalty[0];
    let mut ab = 0.;
    let bb = 1. + penalty[1];
    for (k, row) in original[..n].iter_mut().enumerate() {
        row.w /= total;
        aa += row.w * l[k] * l[k];
        ab += row.w * l[k];
    }
    let det = aa * bb - ab * ab;
    let mass = (total / 2.).min(1.);
    for i in 0..n {
        let u = (bb * l[i] - ab) / det;
        let v = (aa - ab * l[i]) / det;
        let mut row = original[i].clone();
        for j in 0..n {
            let s = (u * l[j] + v) * original[j].w;
            for d in 0..2 {
                row.y[d] -= s * original[j].y[d];
                for k in 0..4 {
                    row.x[d][k] -= s * original[j].x[d][k]
                }
            }
        }
        row.w *= mass;
        rows.push(row)
    }
    (mass, tint / total * mass)
}

impl Projection {
    fn build(frames: &[Observation], clusters: &BTreeMap<usize, Cluster>, penalty: V) -> Self {
        let mut groups = Vec::with_capacity(clusters.len());
        let mut rows = Vec::new();
        for (&id, c) in clusters {
            let start = rows.len();
            let (mut mass, mut tint) = (0., 0.);
            for &ix in &c.frames {
                for tile in frames[ix].local.chunks_exact(10) {
                    let (m, t) = project(tile, penalty, &mut rows);
                    mass += m;
                    tint += t;
                }
            }
            if mass > 0. {
                groups.push(Group {
                    id,
                    start,
                    stop: rows.len(),
                    tint: tint / mass,
                    mass,
                })
            }
        }
        let floor = 0.45 * median(&mut groups.iter().map(|g| g.mass).collect::<Vec<_>>());
        for g in &groups {
            for row in &mut rows[g.start..g.stop] {
                row.w /= g.mass.max(floor)
            }
        }
        Self { groups, rows }
    }
    fn regress(&self) -> Grade {
        let mut v = [0.; 4];
        for step in 0..5 {
            let mut eq = Normal::default();
            for row in &self.rows {
                eq.add(
                    row,
                    if step == 0 {
                        row.w
                    } else {
                        row.robust_weight(v, 0.007)
                    },
                );
            }
            v = eq.solution(0.001);
        }
        v
    }
    // A group affects both fits through its own sufficient statistics.
    // Leave it out of the two fits together without retaining both sets of rows.
    fn omissions(&self, v: Grade) -> impl Iterator<Item = (&Group, Normal, Grade, f64)> {
        let mut total = Normal::default();
        let equations = self
            .groups
            .iter()
            .map(|g| {
                let mut single = Normal::default();
                for row in &self.rows[g.start..g.stop] {
                    single.add(row, row.robust_weight(v, 0.007));
                }
                total.accumulate(&single, 1.);
                single
            })
            .collect::<Vec<_>>();
        self.groups
            .iter()
            .zip(equations)
            .filter_map(move |(g, eq)| {
                if eq.weight <= 1e-8 {
                    return None;
                }
                let mut rest = total.clone();
                rest.accumulate(&eq, -1.);
                let part = rest.solution(0.001);
                let share = eq.weight / total.weight;
                Some((g, eq, part, share))
            })
    }

    fn evidence(&self, v: Grade, est: &mut Estimate) -> (f64, Vec<Grade>) {
        let mut held = Vec::with_capacity(self.groups.len());
        let delta = split(v);
        let mut uncertainty = 0.;
        for (g, eq, partial, share) in self.omissions(v) {
            let single = split(eq.solution(0.001));
            let agrees = magnitude(single) > 0.019 && cosine(single, delta) > 0.5;
            if agrees {
                est.supports += 1
            }
            est.evidence.push(Evidence {
                group: g.id,
                tint: g.tint,
                weight: share,
                agrees,
                delta: single,
            });
            if cosine(split(partial), delta) > 0.766 {
                est.retained += 1
            }
            uncertainty += partial
                .iter()
                .zip(v)
                .map(|(x, y)| (x - y).powi(2))
                .sum::<f64>()
                .sqrt();
            held.push(partial)
        }
        est.folds = held.len();
        (uncertainty / est.folds.max(1) as f64, held)
    }

    fn light_spread(&self, q: Grade, t: Grade, first: &[Grade], groups: &[Evidence]) -> f64 {
        let len = t[2].hypot(t[3]).max(1e-8);
        let axis = [t[2] / len, t[3] / len];
        let mut sum = 0.;
        let mut count = 0;
        for (i, (g, _, partial, _)) in self.omissions(q).enumerate() {
            // Both projections only differ in their ridge penalties.
            // Empty or misaligned folds must never strengthen a proposal.
            if groups.get(i).is_none_or(|v| v.group != g.id) {
                return 1.;
            }
            let fit = calibrate(first[i], partial, MAGNITUDE);
            let diff = (fit[2] - t[2]) * axis[0] + (fit[3] - t[3]) * axis[1];
            sum += diff * diff;
            count += 1;
        }
        if count != first.len() || count < 2 {
            return 1.;
        }
        (sum * ((count - 1) as f64 / count as f64)).sqrt()
    }
}

fn split(v: Grade) -> V {
    [v[0] - v[2], v[1] - v[3]]
}
fn cosine(a: V, b: V) -> f64 {
    (a[0] * b[0] + a[1] * b[1]) / (magnitude(a).max(1e-8) * magnitude(b).max(1e-12))
}

fn calibrate(p: Grade, q: Grade, coef: [[f64; 2]; 4]) -> Grade {
    let mut out = [0.; 4];
    for side in 0..2 {
        for j in 0..2 {
            out[2 * side + j] = p[j] * coef[0][side]
                + p[2 + j] * coef[1][side]
                + q[j] * coef[2][side]
                + q[2 + j] * coef[3][side];
        }
        let scale = (out[2 * side].hypot(out[2 * side + 1]) / 0.08).max(1.);
        out[2 * side] /= scale;
        out[2 * side + 1] /= scale;
    }
    out
}

// Robust measured colour of a given luminance band. Missing bins reduce
// evidence. Normalize by frame count to handle step, burst and dense scans.
fn anchor(clusters: &BTreeMap<usize, Cluster>, band: usize) -> V {
    let mut points = Vec::new();
    let mut total = 0.;
    for c in clusters.values() {
        let bin = c.absolute[band];
        let n = bin[0] * 4. / c.frames.len() as f64;
        if n < 24. {
            continue;
        }
        let (_, v, var) = summarize(bin);
        let w = (n / 450.).min(1.) / (1. + var / 0.055f64.powi(2));
        points.push((v, w));
        total += w;
    }
    let mut x = [0.; 2];
    for step in 0..=3 {
        let mut num = [0.; 2];
        let mut denom = 0.;
        for &(v, w) in &points {
            let wt = if step == 0 {
                w
            } else {
                w / (magnitude(diff(v, x)) / 0.018).max(1.)
            };
            denom += wt;
            for j in 0..2 {
                num[j] += v[j] * wt
            }
        }
        x = num.map(|v| v / denom.max(1e-6));
    }
    x.map(|v| v * (total / 2.).min(1.))
}
fn project_anchor(axis: V, color: V, m: M, i: usize) -> f64 {
    let [a, b, c, d] = [m[0][i], m[0][i + 1], m[1][i], m[1][i + 1]];
    (axis[0] * (d * color[0] - b * color[1]) + axis[1] * (a * color[1] - c * color[0]))
        / (a * d - b * c)
}
fn supports(clusters: &BTreeMap<usize, Cluster>, p: Grade) -> [f64; 4] {
    let axis = split(p);
    let axis = axis.map(|x| x / magnitude(axis).max(1e-8));
    let low = anchor(clusters, 1);
    let upper = anchor(clusters, 9);
    let blend = |first: usize, edge: V| {
        let mut v = edge.map(|x| 0.4 * x);
        for band in first..first + 3 {
            let ab = anchor(clusters, band);
            v[0] += 0.2 * ab[0];
            v[1] += 0.2 * ab[1];
        }
        v
    };
    [
        project_anchor(axis, blend(2, low), RESPONSE[1], 0),
        -project_anchor(axis, blend(7, upper), RESPONSE[6], 2),
        project_anchor(axis, low, RESPONSE[1], 0),
        -project_anchor(axis, upper, RESPONSE[6], 2),
    ]
}

fn smooth(value: f64, lo: f64, hi: f64) -> f64 {
    let x = ((value - lo) / (hi - lo)).clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn select(e: &mut Estimate, raw: Grade, r: Grade, t: Grade, noise: f64) -> &'static str {
    if e.distinct < 4 {
        return "repeat";
    }
    let cos = cosine([raw[0], raw[1]], [raw[2], raw[3]]);
    let gain = e.split;
    let s = e.shadow_support;
    let h = e.light_support;
    let high = h - 0.15 * (s - 0.04).max(0.);
    let stable = e.retained * 4 >= e.folds * 3;
    let reason = if cos >= -0.15 {
        "parallel"
    } else if gain < e.floor {
        "weak"
    } else if e.supports * 100 < e.usable * 58 || !stable {
        "unstable"
    } else if gain >= 0.066
        || gain >= 0.050 && high > 0.001
        || high > 0.015 && (gain >= 0.046 || s > 0.015)
    {
        "ok"
    } else if gain > 0.040 && h <= 0.011 && s > 0.040 && cos < -0.8 && e.edge > 0.012 {
        // A shadow-only proposal needs independent dark-end support.
        if (0.7 * r[0]).hypot(0.7 * r[1]) < 0.010 {
            return "sensitive";
        }
        e.grade = Some(polar([0.7 * r[0], 0.7 * r[1], 0., 0.]));
        return "shadow";
    } else {
        "uncertain"
    };

    // The short-sample rules saturate at 12 independent compositions.
    // A highlight-side extension only fires on a consistent, low-noise split.
    let lit = 0.4 * e.highlight_edge + 0.6 * h;
    let dim = 0.4 * e.edge + 0.6 * s;
    let required = 0.04 * (12. / e.distinct.min(12) as f64).sqrt();
    let long_floor = (0.034 * (24. / e.distinct as f64).sqrt()).max(5. * noise);
    let amplitude = if reason == "ok" {
        0.5 + 0.5 * smooth(gain, 0.032, 0.050)
    } else if cos < 0.
        && e.supports * 3 >= e.usable * 2
        && stable
        && gain >= required
        && noise < 0.35 * gain
        && lit >= 0.018
        && dim < 0.022
    {
        e.route = "highlights";
        e.floor = required.max(noise / 0.35);
        0.78
    } else if e.distinct >= 18
        && cos < 0.35
        && e.supports * 100 >= e.usable * 67
        && e.retained * 5 >= e.folds * 4
        && gain >= long_floor
        && lit >= 0.025 + 0.2 * (dim - 0.020).max(0.)
    {
        e.route = "temporal";
        e.floor = long_floor;
        0.90
    } else {
        return reason;
    };
    let mut grade = polar(t.map(|x| x * amplitude));
    if grade[2] > 1e-6 {
        // When highlights alone plausibly explain the measured separation,
        // avoid generating a complementary shadow by construction.
        let dominant = (1. - smooth(gain - lit, -0.005, 0.015)) * smooth(lit, 0., 0.024);
        e.shadow_trim = dominant * smooth(dim, -0.010, 0.010);
        grade[0] *= 1. - e.shadow_trim;

        // Conflicting frames and little independent highlight support make
        // the highlight estimate unreliable. Avoid using that wheel at full strength.
        let relative = e.light_spread / gain.max(0.020);
        e.uncertain_trim = smooth(relative, 0.060, 0.130)
            * smooth(e.light_spread, 0.004, 0.008)
            * (1. - smooth(lit, 0.012, 0.028))
            * (1. - smooth(gain, 0.085, 0.115));
        grade[0] *= 1. - 0.75 * e.uncertain_trim;
        grade[2] *= 1. - e.uncertain_trim;
    }
    if grade[0].hypot(grade[2]) < 0.010 {
        return "sensitive";
    }
    for i in [0, 2] {
        if grade[i] < 1e-11 {
            grade[i] = 0.;
            grade[i + 1] = 0.;
        }
    }
    e.grade = Some(grade);
    "ok"
}

pub fn estimate(frames: &[Observation]) -> Estimate {
    let clusters = organize(frames);
    let first = Projection::build(frames, &clusters, [0.004, 0.007]);
    let mut e = Estimate {
        method: "R16",
        corroboration: [1.; 2],
        direct: direct(frames),
        usable: first.groups.len(),
        distinct: distinct(frames, &first.groups, &clusters),
        ..Default::default()
    };
    let profile = reference::Profile::fit(
        frames,
        clusters.values().map(|group| group.frames.as_slice()),
    );
    if e.usable < 4 {
        e.reason = if clusters.is_empty() && !frames.is_empty() {
            "small"
        } else if e.usable == 0 {
            "empty"
        } else {
            "few"
        }
        .into();
        if let Some(profile) = profile {
            profile.apply(&mut e);
        }
        return e;
    }
    let p = first.regress();
    let (uncertainty, first_folds) = first.evidence(p, &mut e);
    drop(first);
    let second = Projection::build(frames, &clusters, [0.003, 0.27]);
    let q = second.regress();
    let r = calibrate(p, q, DIRECTION);
    let t = calibrate(p, q, MAGNITUDE);
    e.light_spread = second.light_spread(q, t, &first_folds, &e.evidence);
    let [x, y] = endpoints(polar(r));
    e.low = magnitude(x);
    e.high = magnitude(y);
    e.split = magnitude(split(r));
    e.angle = angle(x, y);
    let noise = ((e.usable - 1) as f64).sqrt() * uncertainty;
    e.floor = 0.095 / (e.distinct.clamp(1, 12) as f64).sqrt() + 1.15 * noise;
    [e.shadow_support, e.light_support, e.edge, e.highlight_edge] = supports(&clusters, r);
    e.reason = select(&mut e, p, r, t, noise).into();
    if let Some(profile) = profile {
        profile.apply(&mut e);
    }
    e
}
