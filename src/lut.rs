//! Darktable 5.8 RGB color balance v5, calibrated for sRGB inputs.
//! Red varies fastest in the exported .cube.
use crate::Res;
use std::fmt::Write;

const N: usize = 17;
const PIX: usize = N * N * N;
const CH: usize = PIX * 3;
const TABLE: &[u8; CH * 2 * 4 * 12 * 2] = include_bytes!("../calibration/response.bin");
const ACTIVATE: &[u8; CH * 2] = include_bytes!("../calibration/active.bin");
pub type Grade = [f64; 4];
/// A film estimate remains a four-coordinate grade. The extra settings belong
/// to the editable photo recipe, and are never part of a film prediction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recipe {
    pub params: Grade,
    /// Global chroma and contrast in darktable's native (-1 … 1) units.
    pub tone: [f64; 2],
    pub opacity: u8,
}
impl Default for Recipe {
    fn default() -> Self {
        Self {
            params: [0.; 4],
            tone: [0.; 2],
            opacity: 100,
        }
    }
}
impl Recipe {
    pub fn validate(&self) -> Res<()> {
        validate(&self.params)?;
        if self.opacity > 100 {
            return Err("图层混合范围为 0 至 100%".into());
        }
        if !(-1.0..=1.0).contains(&self.tone[0]) || !(-0.5..=0.5).contains(&self.tone[1]) {
            return Err("全局彩度范围为 −100% 至 +100%，对比度为 −50% 至 +50%".into());
        }
        Ok(())
    }
    pub fn active(self) -> bool {
        self.opacity > 0 && (self.params[0] + self.params[2] > 0. || self.tone != [0.; 2])
    }
}
impl From<Grade> for Recipe {
    fn from(params: Grade) -> Self {
        Self {
            params,
            ..Self::default()
        }
    }
}
type Rgb = [f64; 3];
pub fn validate(p: &Grade) -> Res<()> {
    for (i, &x) in p.iter().enumerate() {
        if !(0.0..=if i % 2 == 0 { 0.08 } else { 360.0 }).contains(&x) {
            return Err("颜色强度应在 0 到 0.08 之间，色相应在 0 到 360 度之间".into());
        }
    }
    Ok(())
}
fn q(t: &[u8], i: usize) -> f64 {
    i16::from_le_bytes([t[i * 2], t[i * 2 + 1]]) as f64 / 32767.
}
fn plane(c: f64, h: f64, zone: usize) -> Vec<Rgb> {
    let mut out = vec![[0.; 3]; PIX];
    let angle = h / 30.;
    let left = angle.floor() as usize;
    for j in 0..4 {
        let w = (1. - (c / 0.02 - (j + 1) as f64).abs()).max(0.);
        if w == 0. {
            continue;
        }
        for (k, v) in [(left, 1. - angle.fract()), (left + 1, angle.fract())] {
            if v == 0. {
                continue;
            }
            let offset = ((zone * 4 + j) * 12 + k % 12) * CH;
            for (i, p) in out.iter_mut().enumerate() {
                for (ch, t) in p.iter_mut().enumerate() {
                    *t += w * v * q(TABLE, offset + i * 3 + ch);
                }
            }
        }
    }
    out
}
pub fn interpolate(grid: &[Rgb], rgb: Rgb) -> Rgb {
    let s = rgb.map(|v| v.clamp(0., 1.) * (N - 1) as f64);
    let i = s.map(|v| (v as usize).min(N - 2));
    let d = [s[0] - i[0] as f64, s[1] - i[1] as f64, s[2] - i[2] as f64];
    let start = i[0] + N * (i[1] + N * i[2]);
    let mut result = [0.; 3];
    for b in 0..2 {
        for g in 0..2 {
            for r in 0..2 {
                let w = [1. - d[0], d[0]][r] * [1. - d[1], d[1]][g] * [1. - d[2], d[2]][b];
                let p = grid[start + r + g * N + b * N * N];
                for j in 0..3 {
                    result[j] += p[j] * w;
                }
            }
        }
    }
    result
}
pub fn make(p: Grade) -> Res<Vec<Rgb>> {
    validate(&p)?;
    let enabled = p[0] + p[2] > 0.;
    let lo = plane(p[0], p[1], 0);
    let mut out = plane(p[2], p[3], 1);
    for (i, y) in out.iter_mut().enumerate() {
        let mut v = [0.; 3];
        for ch in 0..3 {
            let step = (i / N.pow(ch as u32)) % N;
            v[ch] = step as f64 / (N - 1) as f64 + y[ch];
        }
        let shadow = interpolate(&lo, v);
        for ch in 0..3 {
            let correction = if enabled { q(ACTIVATE, i * 3 + ch) } else { 0. };
            y[ch] = (v[ch] + shadow[ch] + correction).clamp(0., 1.);
        }
    }
    Ok(out)
}
pub fn cube(p: Grade) -> Res<String> {
    let mut s = format!(
        "# CCRE / display sRGB to display sRGB\n# Approximation for the colorbalancergb v5 module, darktable 5.8.0\n# {:?}\nTITLE \"CCRE sRGB\"\nLUT_3D_SIZE {N}\nDOMAIN_MIN 0.0 0.0 0.0\nDOMAIN_MAX 1.0 1.0 1.0\n",
        p
    );
    for [r, g, b] in make(p)? {
        writeln!(s, "{r:.8} {g:.8} {b:.8}").unwrap();
    }
    Ok(s)
}
pub fn style(recipe: Recipe, title: &str) -> Res<String> {
    recipe.validate()?;
    let p = recipe.params;
    if !recipe.active() {
        return Err(
            "当前配方为零。请先调整色轮、彩度或对比度，避免仅启用模块就改变高彩度颜色。".into(),
        );
    }
    let clean: String = title
        .trim()
        .chars()
        .filter(|c| !c.is_control() && *c != '|')
        .take(80)
        .collect();
    if clean.is_empty() {
        return Err("请填写样式名称".into());
    }
    let name = clean
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;");
    let bytes = parameters(recipe);
    let blending = blend(recipe.opacity);
    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<darktable_style version="1.0">
<info><name>{name}</name><description>CCRE · RGB 色彩平衡 · 暗部 {:.5} {:.2}° · 高光 {:.5} {:.2}° · 全局彩度 {:+.2}% · 对比度 {:+.2}% · 混合 {}% · darktable 5.8.0</description></info>
<style><plugin>
<num>0</num><module>5</module><operation>colorbalancergb</operation>
<op_params>{bytes}</op_params><enabled>1</enabled>
<blendop_params>{blending}</blendop_params>
<blendop_version>15</blendop_version><multi_priority>0</multi_priority>
<multi_name>CCRE · 样式</multi_name><multi_name_hand_edited>1</multi_name_hand_edited>
</plugin></style></darktable_style>
"#,
        p[0],
        p[1],
        p[2],
        p[3],
        recipe.tone[0] * 100.,
        recipe.tone[1] * 100.,
        recipe.opacity
    ))
}
pub const BLEND: &str =
    "gz08eJxjYGBgYAFiCQYYOOHEgAZY0QWAgBGLGANDgz0Ej1Q+dlAx68oBEMbFxwX+AwGIBgCbGCeh";
// darktable serializes the live history as hex and the saved sidecar as
// hex or a size hint followed by a base64 zlib stream. Limit inflation to
// one module. Unrecognized data never authorizes replacement.
pub(crate) fn bytes(value: &str, size: usize) -> Option<Vec<u8>> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use std::io::Read;
    if value.len() > size * 4 + 64 || !value.is_ascii() {
        return None;
    }
    let data = if let Some(z) = value.strip_prefix("gz") {
        if !z.get(..2)?.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let encoded = STANDARD.decode(&z[2..]).ok()?;
        let mut buf = Vec::with_capacity(size);
        let mut decoder = flate2::read::ZlibDecoder::new(encoded.as_slice());
        (&mut decoder)
            .take(size as u64 + 1)
            .read_to_end(&mut buf)
            .ok()?;
        if decoder.total_in() != encoded.len() as u64 {
            return None;
        }
        buf
    } else {
        if value.len() != size * 2 {
            return None;
        }
        (0..size)
            .map(|i| u8::from_str_radix(&value[2 * i..2 * i + 2], 16).ok())
            .collect::<Option<Vec<u8>>>()?
    };
    (data.len() == size).then_some(data)
}
// In darktable 5.8 even a uniform mask is rewritten to a v15 flexi mask on
// opening the duplicate. Emit the final no-form representation immediately.
// Older presets with blending disabled share this exact v15 payload.
pub(crate) fn blend(opacity: u8) -> String {
    if opacity == 100 {
        return BLEND.to_owned();
    }
    let mut raw = bytes(BLEND, 420).expect("built-in darktable RGB blend template");
    raw[..4].copy_from_slice(&(1u32 | 16).to_le_bytes());
    // No legacy parametric channels or boosts on a uniform v15 mask.
    raw[68..388].fill(0);
    raw[16..20].copy_from_slice(&(opacity as f32).to_le_bytes());
    let mut out = String::with_capacity(840);
    for b in raw {
        write!(out, "{b:02x}").unwrap();
    }
    out
}
pub fn parameters(recipe: Recipe) -> String {
    let mut a = [0f32; 32];
    a[12] = 1.;
    a[14] = 1.;
    a[28] = 0.1845;
    a[30] = 0.1845;
    a[17] = recipe.tone[0] as f32;
    a[31] = recipe.tone[1] as f32;
    for (j, v) in [1, 2, 7, 8].into_iter().zip(recipe.params) {
        a[j] = v as f32;
    }
    let mut bytes = String::with_capacity(264);
    for b in a
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .chain(1_i32.to_le_bytes())
    {
        write!(bytes, "{b:02x}").unwrap();
    }
    bytes
}
