use crate::{
    Res,
    lut::{self, Grade},
    media::local_file,
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    fs,
    fs::OpenOptions,
    io::Write,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

const PROJECT_MAX: u64 = 8 * 1024 * 1024;
static SERIAL: AtomicU64 = AtomicU64::new(1);
pub fn open(path: &Path) -> Res<Value> {
    let p = local_file(path, &["ccre"])?;
    if fs::metadata(&p).map_err(|e| e.to_string())?.len() > PROJECT_MAX {
        return Err("工程记录大于 8 MiB，无法打开".into());
    }
    let data = fs::read(p).map_err(|e| e.to_string())?;
    let state: Value = serde_json::from_slice(&data).map_err(|_| "工程文件格式错误")?;
    valid(&state)?;
    Ok(state)
}
fn valid(v: &Value) -> Res<()> {
    if v.get("schema").and_then(Value::as_str) != Some("CCRE-project-1") {
        return Err("CCRE 工程版本不兼容".into());
    }
    let assets = v["assets"].as_array().ok_or("工程缺少素材")?;
    if assets.len() > 256 {
        return Err("该工程素材超过 256 个".into());
    }
    for item in assets {
        let path = item["path"].as_str().ok_or("工程中的视频路径无效")?;
        if path.len() > 32767 || !Path::new(path).is_absolute() {
            return Err("工程包含无效路径".into());
        }
        for field in ["clips", "marks"] {
            if !item[field].as_array().is_some_and(|a| a.len() <= 4096) {
                return Err("工程中的标记或选段记录无效".into());
            }
        }
    }
    Ok(())
}
fn opaque() -> u8 {
    100
}
#[derive(Deserialize)]
pub struct Export {
    pub kind: String,
    pub title: String,
    pub params: Grade,
    #[serde(default)]
    pub tone: [f64; 2],
    #[serde(default = "opaque")]
    pub opacity: u8,
    pub data: Option<Value>,
}
impl Export {
    pub fn encode(self) -> Res<(&'static str, String)> {
        let recipe = lut::Recipe {
            params: self.params,
            tone: self.tone,
            opacity: self.opacity,
        };
        recipe.validate()?;
        let mut data = self.data.unwrap_or(Value::Null);
        match self.kind.as_str() {
            "dtstyle" => Ok(("dtstyle", lut::style(recipe, &self.title)?)),
            "cube" if self.tone != [0.; 2] || self.opacity != 100 => Err(
                "当前 3D LUT 只校准了两个色轮。请导出 darktable 样式保留影调和图层混合。".into(),
            ),
            "cube" => Ok(("cube", lut::cube(self.params)?)),
            "json" => {
                if data["schema"] != "CCRE-1" {
                    return Err("请先完成分析".into());
                }
                data["export_grade"] = serde_json::json!(self.params);
                data["export_opacity_percent"] = serde_json::json!(self.opacity);
                data["export_tone"] =
                    serde_json::json!({"chroma":self.tone[0],"contrast":self.tone[1]});
                Ok((
                    "json",
                    serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?,
                ))
            }
            "csv" => Ok(("csv", csv(&data)?)),
            "ccre" => {
                valid(&data)?;
                let text = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
                if text.len() as u64 > PROJECT_MAX {
                    return Err("工程内容过大，请减少素材或标记".into());
                }
                Ok(("ccre", text))
            }
            _ => Err("不支持该格式".into()),
        }
    }
}
fn csv(data: &Value) -> Res<String> {
    let frames = data["frames"].as_array().ok_or("请先完成分析")?;
    let keys = [
        "time", "range", "group", "scene", "pixels", "p05", "median", "p95", "mean", "contrast",
        "chroma", "neutral", "a", "b", "low", "high", "cut",
    ];
    let mut out="\u{feff}PTS_s,range_0,group_0,scene_0,pixels,L05,L50,L95,L_mean,L_local_delta,C_mean,neutral_fraction,a_mean,b_mean,shadow_fraction,highlight_fraction,cut_distance\r\n".to_string();
    for f in frames {
        let cells = keys.map(|k| f[k].as_f64().map(|x| x.to_string()).unwrap_or_default());
        out.push_str(&cells.join(","));
        out.push_str("\r\n");
    }
    Ok(out)
}
pub fn save(path: &Path, ext: &str, text: &str) -> Res<()> {
    if !path.is_absolute()
        || !path
            .extension()
            .and_then(|x| x.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case(ext))
    {
        return Err(format!("保存目标必须使用 .{ext} 扩展名"));
    }
    let tmp = path.with_extension(format!(
        "ccre-{}-{}.tmp",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| format!("无法新建文件 · {e}"))?;
    let saved = f.write_all(text.as_bytes()).and_then(|_| f.sync_all());
    drop(f);
    if let Err(e) = saved.and_then(|_| fs::rename(&tmp, path)) {
        let _ = fs::remove_file(tmp);
        return Err(format!("保存失败 · {e}"));
    }
    Ok(())
}
