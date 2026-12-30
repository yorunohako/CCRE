//! Overlay one RGB color balance instance on a snapshot from the live darkroom.
//! The snapshot remains immutable. A redo branch belongs only to the source.
use crate::{
    Res,
    lut::{self, Recipe},
};
use quick_xml::{
    Reader, Writer,
    events::{BytesStart, Event},
};
use std::collections::BTreeMap;
const OP: &str = "colorbalancergb";
const NAME: &str = "CCRE · 分色";
const ADJUSTED: &str = "CCRE · 分色与影调";
fn name_of(p: Recipe) -> &'static str {
    match (p.tone == [0.; 2], p.opacity == 100) {
        (true, true) => NAME,
        (false, true) => ADJUSTED,
        (true, false) => "CCRE · 分色混合",
        (false, false) => "CCRE · 影调混合",
    }
}
use crate::lut::bytes;
fn overlay(e: &BytesStart<'_>) -> Option<Recipe> {
    for (key, value) in [
        ("multi_name_hand_edited", "1"),
        ("modversion", "5"),
        ("enabled", "1"),
    ] {
        if attr(e, key).ok()? != value {
            return None;
        }
    }
    if !matches!(attr(e, "blendop_version").ok()?.as_str(), "13" | "15") {
        return None;
    }
    let mask = bytes(&attr(e, "blendop_params").ok()?, 420)?;
    let opacity = f32::from_le_bytes(mask[16..20].try_into().ok()?) as u8;
    if opacity == 0 || opacity > 100 || mask != bytes(&lut::blend(opacity), 420)? {
        return None;
    }
    let data = bytes(&attr(e, "params").ok()?, 132)?;
    let at = |j: usize| f32::from_le_bytes(data[4 * j..4 * j + 4].try_into().unwrap()) as f64;
    let recipe = Recipe {
        params: [1, 2, 7, 8].map(at),
        tone: [17, 31].map(at),
        opacity,
    };
    recipe.validate().ok()?;
    // A hand edit to an older split-only layer must not become our property.
    (recipe.active()
        && attr(e, "multi_name").ok()? == name_of(recipe)
        && bytes(&lut::parameters(recipe), 132)? == data)
        .then_some(recipe)
}
const UNSUPPORTED: &str = "此照片的 darktable 编辑记录不完整或格式不支持，请回到暗房检查后重新同步";
fn attr<'a>(item: &'a BytesStart<'a>, name: &str) -> Res<String> {
    let key = format!("darktable:{name}");
    let a = item
        .try_get_attribute(&key)
        .map_err(|_| UNSUPPORTED)?
        .ok_or(UNSUPPORTED)?;
    Ok(a.value.to_string())
}
fn integer(item: &BytesStart<'_>, name: &str) -> Res<usize> {
    attr(item, name)?
        .parse::<usize>()
        .ok()
        .filter(|n| *n < 1_000_000)
        .ok_or_else(|| UNSUPPORTED.into())
}
#[derive(Debug)]
pub struct History {
    xml: String,
    order: Vec<(String, usize)>,
    pub end: usize,
    pub rgb: usize,
    target: usize,
    add: bool,
    pub replace: bool,
    latest_overlay: Option<(usize, Recipe)>,
}
fn parse_order(s: &str) -> Res<Vec<(String, usize)>> {
    let tokens = s.trim().split(',').collect::<Vec<_>>();
    if tokens.len() > 8192
        || tokens.len() % 2 != 0
        || tokens.first() != Some(&"rawprepare")
        || tokens[tokens.len() - 2] != "gamma"
    {
        return Err("无法确定照片的模块顺序，已停止预览".into());
    }
    let mut order = Vec::new();
    for pair in tokens.chunks_exact(2) {
        let key = pair[0];
        let id = pair[1].parse::<usize>().map_err(|_| UNSUPPORTED)?;
        if id > 1_000_000
            || key.is_empty()
            || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err(UNSUPPORTED.into());
        }
        order.push((key.to_owned(), id));
    }
    Ok(order)
}
impl History {
    pub fn parse(xml: String, pipe: &str) -> Res<Self> {
        let order = parse_order(pipe)?;
        let mut reader = Reader::from_str(&xml);
        let mut inside = false;
        let mut end = None;
        let mut active = BTreeMap::new();
        let mut rgb = BTreeMap::new();
        let mut last = None;
        let mut has = false;
        loop {
            match reader.read_event().map_err(|_| UNSUPPORTED)? {
                Event::Start(e)
                    if e.name().as_ref() == "rdf:Description"
                        && e.try_get_attribute("darktable:history_end")
                            .ok()
                            .flatten()
                            .is_some() =>
                {
                    if end.is_some() || attr(&e, "xmp_version")? != "5" {
                        return Err(UNSUPPORTED.into());
                    }
                    end = Some(integer(&e, "history_end")?);
                }
                Event::Start(e) if e.name().as_ref() == "darktable:history" => {
                    if has {
                        return Err(UNSUPPORTED.into());
                    }
                    inside = true;
                    has = true;
                }
                Event::End(e) if e.name().as_ref() == "darktable:history" => inside = false,
                Event::Empty(e) if inside && e.name().as_ref() == "rdf:li" => {
                    let n = integer(&e, "num")?;
                    if n >= end.ok_or(UNSUPPORTED)? {
                        continue;
                    }
                    if last.is_some_and(|v| n <= v) {
                        return Err(UNSUPPORTED.into());
                    }
                    last = Some(n);
                    let op = attr(&e, "operation")?;
                    let i = integer(&e, "multi_priority")?;
                    let enabled = attr(&e, "enabled")? == "1";
                    if op == OP {
                        rgb.insert(i, (overlay(&e), n));
                    }
                    active.insert((op, i), enabled);
                }
                Event::Start(e) if inside && e.name().as_ref() == "rdf:li" => {
                    return Err(UNSUPPORTED.into());
                }
                Event::DocType(_) => return Err(UNSUPPORTED.into()),
                Event::Eof => break,
                _ => {}
            }
        }
        let end = end.ok_or(UNSUPPORTED)?;
        if !has || inside || end == 0 || last != Some(end - 1) {
            return Err(UNSUPPORTED.into());
        }
        for ((op, _), on) in active {
            if on
                && matches!(
                    op.as_str(),
                    "overlay" | "watermark" | "rasterfile" | "lut3d" | "neuralrestore"
                )
            {
                return Err(format!(
                    "照片使用了外部资源模块 {op}，隔离渲染无法保证一致。可以先导出样式，在 darktable 中应用。"
                ));
            }
        }
        let used = order
            .iter()
            .filter(|(op, _)| op == OP)
            .map(|(_, id)| *id)
            .collect::<Vec<_>>();
        if !used.contains(&0) || rgb.keys().any(|id| !used.contains(id)) {
            return Err("照片的 RGB 色彩平衡顺序与历史不一致".into());
        }
        let previous = rgb
            .iter()
            .filter(|(_, v)| v.0.is_some())
            .max_by_key(|(_, v)| v.1)
            .map(|(i, _)| *i);
        let add = previous.is_none() && !rgb.is_empty();
        let target = previous.unwrap_or_else(|| {
            if add {
                used.iter().max().copied().unwrap_or(0) + 1
            } else {
                0
            }
        });
        Ok(Self {
            xml,
            order,
            end,
            rgb: rgb.len(),
            target,
            add,
            replace: previous.is_some(),
            latest_overlay: previous.and_then(|i| rgb[&i].0.map(|g| (rgb[&i].1, g))),
        })
    }
    pub fn verify(&self, returned: &str, p: Recipe) -> bool {
        let Some((order, xml)) = returned.split_once('\n') else {
            return false;
        };
        if order != self.extended_order() {
            return false;
        }
        // Compare the last active step, not a substring in an older edit.
        let Ok(copy) = Self::parse(xml.to_owned(), order) else {
            return false;
        };
        copy.end == self.end + 1
            && copy.replace
            && copy.target == self.target
            && copy.latest_overlay.is_some_and(|(n, g)| {
                n == self.end && p.opacity == g.opacity && lut::parameters(g) == lut::parameters(p)
            })
    }
    fn extended_order(&self) -> String {
        let last = self.order.iter().rposition(|(name, _)| name == OP);
        let mut values = Vec::with_capacity(self.order.len() + 1);
        for (i, (name, id)) in self.order.iter().enumerate() {
            values.push(format!("{name},{id}"));
            if self.add && Some(i) == last {
                values.push(format!("{OP},{}", self.target));
            }
        }
        values.join(",")
    }
    pub fn compose(&self, p: Recipe) -> Res<Vec<u8>> {
        p.validate()?;
        if !p.active() {
            return Ok(self.xml.as_bytes().to_vec());
        }
        self.with_overlay(p)
    }
    /// A private pipe always has one editable step at its head. For an
    /// ungraded view, turn off a new instance or restore the original one.
    pub(super) fn layer(&self, p: Recipe) -> (usize, bool, Recipe) {
        let active = p.active();
        let effective = if active {
            p
        } else {
            self.latest_overlay.map(|v| v.1).unwrap_or_default()
        };
        (self.target, active || self.replace, effective)
    }
    pub(super) fn with_overlay(&self, p: Recipe) -> Res<Vec<u8>> {
        let mut input = Reader::from_str(&self.xml);
        let mut output = Writer::new(Vec::with_capacity(self.xml.len() + 2048));
        let mut history = false;
        let mut masks = false;
        let mut done = false;
        let mut seq = 0;
        let next = (self.end + 1).to_string();
        let names = self.extended_order();
        let mut header = false;
        loop {
            let event = input.read_event().map_err(|_| UNSUPPORTED)?;
            match &event {
                Event::Start(e)
                    if e.name().as_ref() == "rdf:Description"
                        && e.try_get_attribute("darktable:history_end")
                            .ok()
                            .flatten()
                            .is_some() =>
                {
                    let mut obj = BytesStart::new("rdf:Description");
                    for attr in e.attributes() {
                        let a = attr.map_err(|_| UNSUPPORTED)?;
                        match a.key.as_ref() {
                            "darktable:history_end"
                            | "darktable:history_current_hash"
                            | "darktable:history_auto_hash"
                            | "darktable:history_basic_hash" => continue,
                            "darktable:iop_order_list" if self.add => continue,
                            _ => obj.push_attribute(a),
                        }
                    }
                    obj.push_attribute(("darktable:history_end", next.as_str()));
                    if self.add {
                        obj.push_attribute(("darktable:iop_order_list", names.as_str()))
                    }
                    output
                        .write_event(Event::Start(obj))
                        .map_err(|_| UNSUPPORTED)?;
                    header = true;
                    continue;
                }
                Event::Start(e) if e.name().as_ref() == "darktable:history" => history = true,
                Event::End(e) if e.name().as_ref() == "darktable:history" => history = false,
                Event::Start(e) if e.name().as_ref() == "darktable:masks_history" => masks = true,
                Event::End(e) if e.name().as_ref() == "darktable:masks_history" => masks = false,
                Event::Empty(e) if (history || masks) && e.name().as_ref() == "rdf:li" => {
                    if integer(e, if masks { "mask_num" } else { "num" })? >= self.end {
                        continue;
                    }
                }
                Event::Start(e) if history && e.name().as_ref() == "rdf:Seq" => seq += 1,
                Event::End(e) if history && e.name().as_ref() == "rdf:Seq" => {
                    if done || seq != 1 {
                        return Err(UNSUPPORTED.into());
                    }
                    let mut item = BytesStart::new("rdf:li");
                    let bytes = lut::parameters(p);
                    let blending = lut::blend(p.opacity);
                    let i = self.target.to_string();
                    let n = self.end.to_string();
                    for pair in [
                        ("darktable:num", n.as_str()),
                        ("darktable:operation", OP),
                        ("darktable:enabled", "1"),
                        ("darktable:modversion", "5"),
                        ("darktable:params", bytes.as_str()),
                        ("darktable:multi_name", name_of(p)),
                        ("darktable:multi_name_hand_edited", "1"),
                        ("darktable:multi_priority", i.as_str()),
                        ("darktable:blendop_version", "15"),
                        ("darktable:blendop_params", blending.as_str()),
                    ] {
                        item.push_attribute(pair)
                    }
                    output
                        .write_event(Event::Empty(item))
                        .map_err(|_| UNSUPPORTED)?;
                    done = true;
                }
                Event::Eof => break,
                _ => {}
            }
            output.write_event(event).map_err(|_| UNSUPPORTED)?;
        }
        if !done || !header {
            return Err(UNSUPPORTED.into());
        }
        Ok(output.into_inner())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_append_to_active_history_and_preserve_existing_instances() {
        let s = r#"<x:xmpmeta><rdf:Description darktable:xmp_version="5" darktable:history_end="1" darktable:iop_order_version="4"><darktable:masks_history><rdf:Seq><rdf:li darktable:mask_num="1"/></rdf:Seq></darktable:masks_history><darktable:history><rdf:Seq><rdf:li darktable:num="0" darktable:operation="colorbalancergb" darktable:enabled="1" darktable:multi_priority="0" darktable:multi_name="First"/><rdf:li darktable:num="1" darktable:operation="exposure" darktable:enabled="1" darktable:multi_priority="0"/></rdf:Seq></darktable:history></rdf:Description></x:xmpmeta>"#;
        let base = History::parse(s.to_owned(), "rawprepare,0,colorbalancergb,0,gamma,0").unwrap();
        assert_eq!(base.compose(Recipe::default()).unwrap(), s.as_bytes());
        let p: Recipe = [0.04, 204., 0.03, 45.].into();
        let q = String::from_utf8(base.compose(p).unwrap()).unwrap();
        assert!(!q.contains("exposure") && !q.contains("mask_num"));
        assert!(q.contains("First") && q.contains("colorbalancergb,0,colorbalancergb,1,gamma,0"));
        let order = "rawprepare,0,colorbalancergb,0,colorbalancergb,1,gamma,0";
        let result = format!("{order}\n{q}");
        assert!(base.verify(&result, p));
        assert!(!base.verify(&result, [0.04, 204., 0.031, 45.].into()));
        let mut partial = lut::parameters(p);
        partial.replace_range(0..8, "0000803f");
        for s in [
            q.replace(NAME, "CCRE"),
            q.replace(NAME, "我的分色"),
            q.replace("darktable:enabled=\"1\"", "darktable:enabled=\"0\""),
            q.replace(
                "darktable:multi_name_hand_edited=\"1\"",
                "darktable:multi_name_hand_edited=\"0\"",
            ),
            q.replace(lut::BLEND, &"10".repeat(420)),
            q.replace(&lut::parameters(p), &partial),
        ] {
            assert!(!base.verify(&format!("{order}\n{s}"), p));
            let h = History::parse(s, order).unwrap();
            assert!(!h.replace && h.add && h.target == 2);
            assert!(
                String::from_utf8(h.compose(p).unwrap())
                    .unwrap()
                    .contains("colorbalancergb,2")
            );
        }
        let saved = q
            .replace(
                lut::BLEND,
                &bytes(lut::BLEND, 420)
                    .unwrap()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>(),
            )
            .replace("blendop_version=\"15\"", "blendop_version=\"13\"");
        assert!(base.verify(&format!("{order}\n{saved}"), p));
        let tone = Recipe {
            tone: [-0.96, 0.12],
            ..Recipe::default()
        };
        let adjusted = String::from_utf8(base.compose(tone).unwrap()).unwrap();
        assert!(adjusted.contains(ADJUSTED));
        assert!(base.verify(&format!("{order}\n{adjusted}"), tone));
        assert!(!base.verify(&format!("{order}\n{adjusted}"), p));
        let user_changed = adjusted.replace(ADJUSTED, NAME);
        assert!(!History::parse(user_changed, order).unwrap().replace);
        let restored = History::parse(adjusted, order).unwrap();
        let (id, enabled, original) = restored.layer(Recipe::default());
        assert_eq!(id, 1);
        assert!(enabled && lut::parameters(original) == lut::parameters(tone));
        let revised = String::from_utf8(restored.compose(p).unwrap()).unwrap();
        assert!(restored.verify(&format!("{order}\n{revised}"), p));
        let mixed = Recipe {
            opacity: 31,
            ..tone
        };
        let via = String::from_utf8(base.compose(mixed).unwrap()).unwrap();
        assert!(base.verify(&format!("{order}\n{via}"), mixed));
        assert!(!base.verify(&format!("{order}\n{via}"), tone));
        assert!(!base.verify(
            &format!("{order}\n{via}"),
            Recipe {
                opacity: 32,
                ..mixed
            }
        ));
        let custom_mask = via.replace(
            &lut::blend(31),
            &lut::blend(31).replacen("11000000", "13000000", 1),
        );
        assert!(!History::parse(custom_mask, order).unwrap().replace);
        let changed = via.replace(&lut::blend(31), &lut::blend(100));
        assert!(!History::parse(changed, order).unwrap().replace);
        let original = History::parse(via, order).unwrap().layer(Recipe::default());
        assert_eq!(original.2.opacity, 31);
        assert_eq!(
            base.compose(Recipe { opacity: 0, ..tone }).unwrap(),
            s.as_bytes()
        );
        let applied = History::parse(
            q,
            "rawprepare,0,colorbalancergb,0,colorbalancergb,1,gamma,0",
        )
        .unwrap();
        assert!(applied.replace);
        let t =
            String::from_utf8(applied.compose([0.036, 20., 0.031, 30.].into()).unwrap()).unwrap();
        assert!(!t.contains("colorbalancergb,2"));
        assert!(
            History::parse(
                s.replace("colorbalancergb", "overlay"),
                "rawprepare,0,colorbalancergb,0,gamma,0"
            )
            .is_err()
        );
    }
}
