//! Single-layer full-range Dolby Vision profile 5.0. FFmpeg supplies the
//! current frame's decoded RPU; never reuse metadata from a preceding frame.
//! Output follows the same SDR shoulder as the HDR10 path. See 10_dolby.
use crate::Res;
use std::sync::OnceLock;

const TAG_ERROR: &str = "杜比视界 5.0 逐帧映射缺失或不受支持，已中止以避免误色";
type V = [f32; 3];
type M = [V; 3];
const LMS: M = [
    [3.0643968, -2.1659613, 0.1015574],
    [-0.6561313, 1.7855694, -0.1294395],
    [0.01736063, -0.04724453, 1.0298895],
];
const P709: M = [
    [1.660491, -0.5876411, -0.0728499],
    [-0.1245505, 1.1328999, -0.0083494],
    [-0.0181508, -0.1005789, 1.1187297],
];
const N: usize = 32768;
static PQ: OnceLock<Vec<f32>> = OnceLock::new();
static SRGB: OnceLock<Vec<f32>> = OnceLock::new();
fn grid(f: impl Fn(f64) -> f64) -> Vec<f32> {
    (0..=N + 1).map(|k| f(k as f64 / N as f64) as f32).collect()
}
fn pq(x: f64) -> f64 {
    let p = x.powf(32. / 2523.);
    100. * ((p - 3424. / 4096.).max(0.) / (2413. / 128. - 2392. / 128. * p)).powf(16384. / 2610.)
}
fn srgb(x: f64) -> f64 {
    if x <= 0.0031308 {
        12.92 * x
    } else {
        1.055 * x.powf(1. / 2.4) - 0.055
    }
}
#[inline]
fn lookup(data: &[f32], x: f32) -> f32 {
    let k = x.clamp(0., 1.) * N as f32;
    let i = k as usize;
    data[i] + (k - i as f32) * (data[i + 1] - data[i])
}
fn list(text: &str, key: &str) -> Res<Vec<f32>> {
    let raw = text
        .split_once(&format!("{key}="))
        .ok_or(TAG_ERROR)?
        .1
        .split([';', '\n', '\r'])
        .next()
        .ok_or(TAG_ERROR)?;
    raw.split(['{', '}', ',', ' ', '\t'])
        .filter(|x| !x.is_empty())
        .map(|v| {
            v.parse::<f32>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| TAG_ERROR.into())
        })
        .collect()
}
fn one(text: &str, key: &str) -> Res<f32> {
    let a = list(text, key)?;
    if a.len() != 1 {
        return Err(TAG_ERROR.into());
    }
    Ok(a[0])
}
fn matrix(t: &str, name: &str, denominator: f32) -> Res<M> {
    let m = list(t, name)?;
    if m.len() != 9 || m.iter().any(|v| v.abs() > 32.) {
        return Err(TAG_ERROR.into());
    }
    // showinfo prints six decimal places. On uncompressed profile-5 RPU
    // matrices this leaves enough precision to recover the integer numerator.
    let mut result = [[0.; 3]; 3];
    for (i, v) in m.into_iter().enumerate() {
        let exact = (v * denominator).round() / denominator;
        if (exact - v).abs() > 0.0000008 {
            return Err(TAG_ERROR.into());
        }
        result[i / 3][i % 3] = exact;
    }
    Ok(result)
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn mul(a: &M, b: V) -> V {
    [dot(a[0], b), dot(a[1], b), dot(a[2], b)]
}
struct Curve {
    split: [f32; 9],
    c: [V; 8],
    n: usize,
}
impl Curve {
    fn read(t: &str, k: usize, den: f32) -> Res<Self> {
        let s = t
            .split_once(&format!("channel {k}:"))
            .ok_or(TAG_ERROR)?
            .1
            .split("channel ")
            .next()
            .ok_or(TAG_ERROR)?;
        let knots = list(s, "pivots")?;
        let methods = list(s, "mapping_idc")?;
        let orders = list(s, "poly_order")?;
        let poly = list(s, "poly_coef")?;
        let n = methods.len();
        if !(1..=8).contains(&n)
            || knots.len() != n + 1
            || orders.len() != n
            || poly.len() != 3 * n
            || methods.iter().any(|v| *v != 0.)
            || knots.windows(2).any(|p| p[0] >= p[1])
            || knots[0] < 0.
            || knots[n] > 1023.
        {
            return Err(TAG_ERROR.into());
        }
        let mut c = [[0.; 3]; 8];
        let mut split = [1.; 9];
        for i in 0..=n {
            split[i] = knots[i] / 1024.;
        }
        for i in 0..n {
            if orders[i] != 1. && orders[i] != 2. {
                return Err(TAG_ERROR.into());
            }
            for j in 0..=orders[i] as usize {
                c[i][j] = poly[3 * i + j] / den;
            }
        }
        Ok(Self { split, c, n })
    }
    #[inline]
    fn eval(&self, x: f32) -> f32 {
        let v = x.clamp(self.split[0], self.split[self.n]);
        let i = if self.n == 1 {
            0
        } else {
            self.split[1..self.n].partition_point(|p| *p <= v)
        };
        let [c, b, a] = self.c[i];
        ((v * a + b) * v + c).clamp(0., 1.)
    }
}
pub(crate) struct Transform {
    curves: [Curve; 3],
    bias: V,
    nonlinear: M,
    linear: M,
}
impl Transform {
    pub(crate) fn parse(text: &str) -> Res<Self> {
        if !text.contains("Dolby Vision Metadata:") {
            return Err(TAG_ERROR.into());
        }
        for (key, expected) in [
            ("bl_bit_depth", 10.),
            ("bl_video_full_range_flag", 1.),
            ("disable_residual_flag", 1.),
            ("signal_eotf", 65535.),
            ("mapping_color_space", 0.),
            ("nlq_method_idc", -1.),
        ] {
            if one(text, key)? != expected {
                return Err(TAG_ERROR.into());
            }
        }
        let shift = one(text, "coef_log2_denom")?;
        if !(0.0..=32.0).contains(&shift) || shift.fract() != 0. {
            return Err(TAG_ERROR.into());
        }
        let den = 2.0_f32.powi(shift as i32);
        let curves = [
            Curve::read(text, 0, den)?,
            Curve::read(text, 1, den)?,
            Curve::read(text, 2, den)?,
        ];
        let bias = list(text, "ycc_to_rgb_offset")?
            .try_into()
            .map_err(|_| TAG_ERROR)?;
        let nonlinear = matrix(text, "ycc_to_rgb_matrix", 8192.)?;
        let to_lms = matrix(text, "rgb_to_lms_matrix", 16384.)?;
        let linear = std::array::from_fn(|i| {
            std::array::from_fn(|j| dot(LMS[i], [to_lms[0][j], to_lms[1][j], to_lms[2][j]]))
        });
        Ok(Self {
            curves,
            bias,
            nonlinear,
            linear,
        })
    }
    #[inline]
    fn color(&self, code: V, eotf: &[f32], oetf: &[f32]) -> V {
        let yuv = std::array::from_fn(|k| self.curves[k].eval(code[k]) - self.bias[k]);
        let lms = mul(&self.nonlinear, yuv).map(|x| lookup(eotf, x));
        let wide = mul(&self.linear, lms).map(|x| x.clamp(0., 100.));
        let rgb = mul(&P709, wide);
        let peak = rgb[0].max(rgb[1]).max(rgb[2]);
        // Mobius shoulder with knee 0.30 and peak 10 relative to 100 cd/m².
        let scale = if peak <= 0.3 {
            1.
        } else {
            let a = -0.81 / 9.49;
            let b = 4.09 / 9.;
            let k = (0.3 + b) * (0.3 + b) / (b - a);
            (peak + a) * k / ((peak + b) * peak)
        };
        rgb.map(|x| lookup(oetf, x * scale))
    }
    fn scan(&self, input: &[u8], range: std::ops::Range<usize>, mut emit: impl FnMut(usize, V)) {
        let eotf = PQ.get_or_init(|| grid(pq));
        let oetf = SRGB.get_or_init(|| grid(srgb));
        let n = input.len() / 6;
        const UNIT: f32 = 1023. / (65535. * 1024.);
        for i in range {
            let read = |j: usize| u16::from_le_bytes([input[j * 2], input[j * 2 + 1]]) as f32;
            let y = read(i) * UNIT;
            let chroma = |x: f32| {
                if x == 0. {
                    0.
                } else {
                    (x - 32768.) * UNIT + 0.5
                }
            };
            let u = chroma(read(i + n));
            let v = chroma(read(i + 2 * n));
            emit(i, self.color([y, u, v], eotf, oetf))
        }
    }
    pub(crate) fn planar(&self, input: &[u8], output: &mut [u8]) {
        let n = input.len() / 6;
        self.scan(input, 0..n, |i, [r, g, b]| {
            for (ch, v) in [g, b, r].into_iter().enumerate() {
                let offset = 2 * (i + ch * n);
                output[offset..offset + 2]
                    .copy_from_slice(&((v * 65535. + 0.5) as u16).to_le_bytes());
            }
        })
    }
    pub(crate) fn bitmap(&self, input: &[u8], width: usize, height: usize) -> Vec<u8> {
        let pitch = (3 * width + 3) & !3;
        let count = 54 + pitch * height;
        let mut data = vec![0u8; count];
        data[..2].copy_from_slice(b"BM");
        for (i, x) in [
            (2, count as i32),
            (10, 54),
            (14, 40),
            (18, width as i32),
            (22, -(height as i32)),
            (26, (24 << 16) + 1),
            (34, (count - 54) as i32),
        ] {
            data[i..i + 4].copy_from_slice(&x.to_le_bytes())
        }
        let convert = |start: usize, stripe: &mut [u8]| {
            let end = start + stripe.len() / pitch * width;
            self.scan(input, start..end, |index, [r, g, b]| {
                let i = index - start;
                let offset = i / width * pitch + (i % width) * 3;
                stripe[offset..offset + 3]
                    .copy_from_slice(&[b, g, r].map(|v| (v * 255. + 0.5) as u8));
            });
        };
        // Large P5 previews are compute-bound. Split on full scanlines, with
        // no copy of the planes and no extra workers for thumbnails.
        if width * height < 240_000 {
            convert(0, &mut data[54..])
        } else {
            let parts = std::thread::available_parallelism().map_or(2, |v| v.get().min(5));
            let rows = height.div_ceil(parts);
            std::thread::scope(|scope| {
                let mut chunks = data[54..].chunks_mut(rows * pitch);
                let first = chunks.next().unwrap();
                for (i, chunk) in chunks.enumerate() {
                    scope.spawn(move || convert((i + 1) * rows * width, chunk));
                }
                convert(0, first);
            });
        }
        data
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuses_missing_metadata() {
        assert!(Transform::parse("unknown").is_err());
        assert!(Transform::parse("Dolby Vision Metadata: bl_bit_depth=10;").is_err());
        assert!((pq(0.5080784215) - 1.).abs() < 1e-7);
    }
}
