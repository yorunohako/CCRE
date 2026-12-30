use ccre::{
    color::{Accumulator, Area, Image16, oklab, rgb},
    lut, media,
    project::{self, Export},
};
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
};
#[test]
fn display_space_roundtrips_and_unmixed_colors_are_counted() {
    for x in [
        [0, 0, 0],
        [255, 255, 255],
        [120, 136, 181],
        [255, 0, 0],
        [0, 255, 255],
    ] {
        assert_eq!(rgb(oklab(x.map(|v| v as u16 * 257))), x)
    }
    let w = 160;
    let h = 90;
    let mut bytes = Vec::new();
    for c in [0, 0, 1] {
        for y in 0..h {
            for x in 0..w {
                let code: u16 = if (6..84).contains(&y) && (x <= 79) == (c == 0) {
                    65535
                } else {
                    0
                };
                bytes.extend(code.to_le_bytes());
            }
        }
    }
    let mut acc = Accumulator::default();
    let (frame, _) = acc
        .measure(
            &Image16 { data: &bytes, w, h },
            1.,
            0,
            Area::default(),
            true,
        )
        .unwrap();
    assert_eq!(frame.pixels, w * 78);
    let z = acc.finish();
    assert_eq!(z.palette.len(), 2);
    assert!((z.palette[0].area - 0.5).abs() < 1e-10);
    assert_eq!(z.hue.iter().filter(|v| v[0] > 0.49).count(), 2);
    assert_eq!(z.occur.iter().filter(|&&v| v > 0.99).count(), 4);
    assert_eq!(z.neutral, 0.);
}
#[test]
fn refuses_unverified_dolby_and_invalid_grades() {
    let header = "  Duration: 00:00:01.00, start: 0\n  Stream #0:0: Video: hevc (Main 10), yuv420p10le, 1920x1080, 24 fps\n DOVI configuration record: profile: 5, compatibility id: 0,\n[Parsed_showinfo] config in time_base: 1/1000, frame_rate: 24/1\n[Parsed_showinfo] n: 0 pts: 0 pts_time:0 fmt:yuv420p10le sar:1/1 s:1920x1080\n[Parsed_showinfo] color_range:tv color_space:bt2020nc color_primaries:bt2020 color_trc:smpte2084";
    assert!(
        media::parse(header, PathBuf::from("x.mkv"), 1)
            .unwrap_err()
            .contains("Dolby")
    );
    let ok = media::parse(
        &header.replace("5, compatibility id: 0", "8, compatibility id: 1"),
        PathBuf::from("x.mkv"),
        1,
    )
    .unwrap();
    assert_eq!(ok.profile, "pq");
    assert!(lut::style([0.; 4].into(), "neutral").is_err());
    assert!(lut::validate(&[0.01, f64::NAN, 0.02, 0.]).is_err());
    let grid = lut::make([0.; 4]).unwrap();
    for i in 0..101 {
        let v = i as f64 / 100.;
        let rgb = [v, 1. - v, (v * 0.4 + 0.3).min(1.)];
        for (x, y) in lut::interpolate(&grid, rgb).iter().zip(rgb) {
            assert!((x - y).abs() < 1e-12);
        }
    }
}
#[test]
fn photo_settings_survive_export_and_reject_unrepresentable_lut() {
    let input = |kind: &str, tone| Export {
        kind: kind.into(),
        title: "CCRE · 影调".into(),
        params: [0., 210., 0., 40.],
        tone,
        opacity: 35,
        data: Some(json!({"schema":"CCRE-1"})),
    };
    let t = [-0.325, 0.085];
    let (_, style) = input("dtstyle", t).encode().unwrap();
    let mask = style
        .split_once("<blendop_params>")
        .unwrap()
        .1
        .split_once("</blendop_params>")
        .unwrap()
        .0;
    assert!(style.contains("<blendop_version>15</blendop_version>"));
    assert!(style.contains("<multi_name>CCRE · 样式</multi_name>"));
    assert_eq!(&mask[..8], "11000000");
    assert!(mask[136..776].bytes().all(|b| b == b'0'));
    assert_eq!(&mask[32..40], "00000c42");
    let wire = style
        .split_once("<op_params>")
        .unwrap()
        .1
        .split_once("</op_params>")
        .unwrap()
        .0;
    assert_eq!(wire.len(), 264);
    let read = |i: usize| {
        let bytes: [u8; 4] = std::array::from_fn(|j| {
            let k = i * 8 + j * 2;
            u8::from_str_radix(&wire[k..k + 2], 16).unwrap()
        });
        f32::from_le_bytes(bytes)
    };
    assert_eq!([read(17), read(31)], t.map(|v| v as f32));
    assert_eq!([read(1), read(7)], [0.; 2]);
    let (_, text) = input("json", t).encode().unwrap();
    let state: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(state["export_opacity_percent"], 35);
    assert_eq!(state["export_tone"], json!({"chroma":t[0],"contrast":t[1]}));
    assert!(input("cube", t).encode().is_err());
    for bad in [
        [-1.001, 0.],
        [0., 0.51],
        [0., f64::INFINITY],
        [f64::NAN, 0.],
    ] {
        assert!(input("dtstyle", bad).encode().is_err());
    }
    let legacy: Export = serde_json::from_value(
        json!({"kind":"dtstyle","title":"CCRE","params":[0.03,230,0.015,33]}),
    )
    .unwrap();
    assert!(
        legacy
            .encode()
            .unwrap()
            .1
            .contains("<operation>colorbalancergb</operation>")
    );
}
#[test]
fn project_roundtrip_preserves_source_and_selection() {
    let dir = std::env::temp_dir().join(format!("ccre-project-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&dir).unwrap();
    let original = dir.join("sample.mkv");
    let path = dir.join("剪辑.ccre");
    fs::write(&original, b"ORIGINAL").unwrap();
    let project = json!({"schema":"CCRE-project-1","assets":[{"path":original,"marks":[{"time":6.23}],"clips":[{"start":5.3,"end":7.5,"title":"夜航"}]}]});
    let (ext, text) = Export {
        kind: "ccre".into(),
        title: "项目".into(),
        data: Some(project.clone()),
        params: [0.; 4],
        tone: [0.; 2],
        opacity: 100,
    }
    .encode()
    .unwrap();
    assert!(project::save(&original, ext, &text).is_err());
    assert_eq!(fs::read(&original).unwrap(), b"ORIGINAL");
    project::save(&path, ext, &text).unwrap();
    assert_eq!(project::open(&path).unwrap(), project);
    assert!(project::open(&original).is_err());
    let text = text.replace("夜航", "晨光");
    project::save(&path, ext, &text).unwrap();
    assert_eq!(
        project::open(&path).unwrap()["assets"][0]["clips"][0]["title"],
        "晨光"
    );
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn write_calibrated_outputs_for_render_readback() {
    let dir = std::env::temp_dir().join(format!("ccre-exports-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&dir).unwrap();
    let (ext, style) = Export {
        kind: "dtstyle".into(),
        title: "CCRE_photo".into(),
        data: None,
        params: [0.042, 210., 0., 40.],
        tone: [-0.325, 0.085],
        opacity: 35,
    }
    .encode()
    .unwrap();
    project::save(&dir.join("CCRE_photo.dtstyle"), ext, &style).unwrap();
    for (i, params) in [
        [0.042, 202., 0.039, 49.],
        [0.013, 234., 0.012, 83.],
        [0.046, 155., 0.052, 329.],
        [0.076, 12., 0.077, 17.],
        [0.034, 310., 0.00, 0.],
    ]
    .into_iter()
    .enumerate()
    {
        let title = format!("CCRE_QA_{i}");
        for kind in ["dtstyle", "cube"] {
            let (ext, text) = Export {
                kind: kind.into(),
                title: title.clone(),
                data: None,
                params,
                tone: [0.; 2],
                opacity: 100,
            }
            .encode()
            .unwrap();
            project::save(&dir.join(format!("{title}.{ext}")), ext, &text).unwrap();
        }
        fs::write(
            dir.join(format!("{title}.f32")),
            lut::make(params)
                .unwrap()
                .into_iter()
                .flat_map(|[r, g, b]| [r as f32, g as f32, b as f32, 1.0])
                .flat_map(f32::to_le_bytes)
                .collect::<Vec<_>>(),
        )
        .unwrap();
        fs::write(
            dir.join(format!("{title}.json")),
            serde_json::to_string(&params).unwrap(),
        )
        .unwrap();
    }
    let escaped = lut::style([0.04, 10., 0., 0.].into(), "暗部 & <高光>").unwrap();
    assert!(escaped.contains("暗部 &amp; &lt;高光&gt;"));
    fs::remove_dir_all(dir).unwrap();
}
