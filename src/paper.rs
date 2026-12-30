//! Deterministic two-patch example from the methods paper. No external data.
use crate::color::{Accumulator, Area, Image16, display_rgb};
use crate::model::style::extract;

fn cart([s, a, h, b]: [f64; 4]) -> [f64; 4] {
    let (y, x) = a.to_radians().sin_cos();
    let (v, u) = b.to_radians().sin_cos();
    [s * x, s * y, h * u, h * v]
}

#[test]
fn two_patch_example() {
    let (w, h) = (64, 32);
    // Top and bottom halves. Input to the normal movie meter is planar GBR16LE.
    let pixels = [[0.25, 0.0, 0.02], [0.85, 0.0, -0.02]].map(display_rgb);
    let mut bytes = Vec::with_capacity(w * h * 6);
    for channel in [1, 2, 0] {
        for pixel in pixels {
            let code = (65535.0 * pixel[channel]).round() as u16;
            for _ in 0..w * h / 2 {
                bytes.extend(code.to_le_bytes());
            }
        }
    }
    let (frame, obs) = Accumulator::default()
        .measure(
            &Image16 { data: &bytes, w, h },
            0.0,
            0,
            Area::default(),
            false,
        )
        .unwrap();
    let style = extract(&[frame], &[obs], [0]).unwrap();
    assert_eq!((style.frames, style.groups), (1, 1));
    let mut last = 0.0;
    for (i, look) in style.levels.iter().enumerate() {
        let dark = look.bands[0][1];
        let bright = look.bands[6][1];
        assert!(dark > 0.0 && bright < 0.0 && dark - bright > last);
        last = dark - bright;
        println!(
            "tier {} | b25 {:+.6} | b85 {:+.6} | chroma {:+.3} | contrast {:+.3}",
            i + 1,
            dark,
            bright,
            look.tone[0],
            look.tone[1]
        );
    }
    let [lo, _, hi] = style.levels.map(|look| cart(look.grade));
    let dot = |x: [f64; 4], y: [f64; 4]| x.iter().zip(y).map(|(a, b)| a * b).sum::<f64>();
    let k = dot(hi, lo) / dot(lo, lo);
    let diff = std::array::from_fn(|i| hi[i] - k * lo[i]);
    let residual = dot(diff, diff).sqrt();
    println!("scale {k:.6} | residual {residual:.6}");
    assert!(residual > 1e-5);
}
