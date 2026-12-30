//! Locate visually related passages without changing the user's edit range.
//! Group membership is computed from the observed frame, never from filename,
//! inferred grade or timestamp. Each sampled time group has equal total weight.
use crate::{
    color::Frame,
    lut::Grade,
    model::{self, Observation},
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub struct ToneGroup {
    pub anchor: usize,
    pub members: Vec<usize>,
    pub stops: Vec<usize>,
    pub center: [f64; 3],
    pub reference: Option<Grade>,
    pub style: Option<model::style::Style>,
}

const DIM: usize = 22;
type Point = [f64; DIM];
fn point(f: &Frame) -> Point {
    let mut z = [0.; DIM];
    z[..6].copy_from_slice(&[
        f.mean * 0.85,
        f.median * 0.45,
        (f.p95 - f.p05) * 0.26,
        f.a * 4.,
        f.b * 4.,
        f.chroma * 1.8,
    ]);
    for (q, (band, frac)) in [(f.shadow, f.low), (f.light, f.high)]
        .into_iter()
        .enumerate()
    {
        if let Some([_, a, b]) = band {
            let s = 1.8 * (frac / 0.12).min(1.);
            z[6 + q * 2] = a * s;
            z[7 + q * 2] = b * s;
        }
    }
    for (out, &mass) in z[10..].iter_mut().zip(&f.density[16..]) {
        *out = 0.17 * mass.sqrt();
    }
    z
}

fn distance(a: &Point, b: &Point) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum()
}

struct Sample {
    index: usize,
    weight: f64,
    point: Point,
    cluster: usize,
    error: f64,
}

fn partition(rows: &mut [Sample]) -> Vec<Point> {
    let mut center = [0.; DIM];
    let weight: f64 = rows.iter().map(|r| r.weight).sum();
    for r in rows.iter() {
        for (v, x) in center.iter_mut().zip(r.point) {
            *v += x * r.weight / weight;
        }
    }
    let mut points = vec![center];
    loop {
        for _ in 0..12 {
            let mut sums = [[0.; DIM]; 6];
            let mut mass = [0.; 6];
            let mut changed = false;
            for r in rows.iter_mut() {
                let (id, cost) = points
                    .iter()
                    .enumerate()
                    .map(|(i, p)| (i, distance(p, &r.point)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .unwrap();
                changed |= id != r.cluster;
                r.cluster = id;
                r.error = cost;
                mass[id] += r.weight;
                for (sum, value) in sums[id].iter_mut().zip(r.point) {
                    *sum += value * r.weight;
                }
            }
            if !changed {
                break;
            }
            for (i, p) in points.iter_mut().enumerate() {
                if mass[i] > 0. {
                    *p = sums[i].map(|x| x / mass[i]);
                }
            }
        }
        if points.len() == 6 {
            break;
        }
        let mut cost = [0.; 6];
        let mut peak = [0.; 6];
        for r in rows.iter_mut() {
            r.error = distance(&r.point, &points[r.cluster]);
            cost[r.cluster] += r.weight * r.error;
            peak[r.cluster] = f64::max(peak[r.cluster], r.error);
        }
        // Ignore tiny movements around one lighting condition. Split wherever
        // the remaining error has substantial temporal support.
        let Some(id) = (0..points.len())
            .filter(|&i| cost[i] > weight * 0.0028 && peak[i] > 0.016)
            .max_by(|&i, &j| cost[i].total_cmp(&cost[j]))
        else {
            break;
        };
        let split = rows
            .iter()
            .filter(|r| r.cluster == id)
            .max_by(|a, b| a.error.total_cmp(&b.error))
            .unwrap();
        points.push(split.point);
    }
    points
}

pub(crate) fn related(frames: &[Frame], obs: &[Observation]) -> Vec<ToneGroup> {
    let mut counts = BTreeMap::<usize, usize>::new();
    let mut rows = Vec::new();
    for (index, f) in frames.iter().enumerate() {
        if f.mean <= 0.05 || f.mean >= 0.98 || f.p95 - f.p05 <= 0.10 {
            continue;
        }
        *counts.entry(f.group).or_default() += 1;
        rows.push(Sample {
            index,
            weight: 1.,
            point: point(f),
            cluster: 0,
            error: 0.,
        });
    }
    if counts.len() < 2 {
        return vec![];
    }
    for r in &mut rows {
        r.weight = 1. / counts[&frames[r.index].group] as f64;
    }
    let points = partition(&mut rows);
    if points.len() < 2 {
        return vec![];
    }
    let mut out = Vec::new();
    for (id, p) in points.iter().enumerate() {
        let mut selected = BTreeMap::<usize, (usize, f64)>::new();
        let mut members = vec![];
        for r in rows.iter().filter(|r| r.cluster == id) {
            let error = distance(&r.point, p);
            let g = frames[r.index].group;
            let event = selected.entry(g).or_insert((r.index, error));
            if error < event.1 {
                *event = (r.index, error)
            }
            members.push(r.index);
        }
        let Some(&(anchor, _)) = selected.values().min_by(|a, b| a.1.total_cmp(&b.1)) else {
            continue;
        };
        let stops: Vec<_> = selected.values().map(|x| x.0).collect();
        let reference = model::group_reference(obs, &members);
        let style = model::style::extract(frames, obs, members.iter().copied());
        out.push(ToneGroup {
            anchor,
            members,
            stops,
            center: [p[0] / 0.85, p[3] / 4., p[4] / 4.],
            reference,
            style,
        });
    }
    out.sort_by(|a, b| {
        b.stops
            .len()
            .cmp(&a.stops.len())
            .then(a.anchor.cmp(&b.anchor))
    });
    out
}
