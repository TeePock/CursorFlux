//! Understated, native Arrow variants. All shapes start at the actual click point.
use crate::model::Settings;
use tiny_skia::{FillRule, LineJoin, Paint, PathBuilder, PixmapMut, Stroke, Transform};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Classic {
    Pure,
    Ink,
    Slim,
    Soft,
    Edge,
    Notch,
}
use Classic::*;
pub const ALL: [Classic; 6] = [Pure, Ink, Slim, Soft, Edge, Notch];
const PAPER: u32 = 0xfafcff;
const CARBON: u32 = 0x171b23;

impl Classic {
    pub fn from(name: &str) -> Option<Self> {
        ALL.iter().copied().find(|item| item.name() == name)
    }
    pub fn name(self) -> &'static str {
        match self {
            Pure => "PURE",
            Ink => "INK",
            Slim => "SLIM",
            Soft => "SOFT",
            Edge => "EDGE",
            Notch => "NOTCH",
        }
    }
    pub fn caption(self) -> &'static str {
        match self {
            Pure => "Белая стрелка с тонкой каймой",
            Ink => "Графит со светлым кантом",
            Slim => "Узкая вытянутая стрелка",
            Soft => "Скруглённые углы и хвост",
            Edge => "Светлая стрелка с гранью",
            Notch => "Графит с цветной насечкой",
        }
    }
    pub fn color(self) -> [u8; 3] {
        let col = match self {
            Pure => PAPER,
            Ink => CARBON,
            Slim => 0xe3e9f2,
            Soft => 0xf2f5fc,
            Edge => 0x659af5,
            Notch => 0x55dfce,
        };
        let [_, r, g, b] = col.to_be_bytes();
        [r, g, b]
    }
    pub fn accent_only(self) -> bool {
        matches!(self, Edge | Notch)
    }
    pub fn settings(self) -> Settings {
        let [r, g, b] = self.color();
        Settings {
            scheme: self.name().into(),
            pack_name: self.name().into(),
            accent: i32::from_be_bytes([255, r, g, b]),
            trail_enabled: false,
            ..Settings::default()
        }
    }
}
impl Settings {
    pub fn classic(&self) -> Option<Classic> {
        Classic::from(&self.scheme)
    }
    pub fn plain_arrow(&self) -> bool {
        self.classic().is_some() && self.effect_orbit.is_none()
    }
}

fn paint(color: u32, opacity: u8) -> Paint<'static> {
    let [_, r, g, b] = color.to_be_bytes();
    let mut p = Paint::default();
    p.set_color_rgba8(r, g, b, opacity);
    p
}

pub fn draw(mut pix: PixmapMut<'_>, kind: Classic, s: &Settings, hot: (u16, u16)) {
    // Logical 32 px canvas. Do not scale the tip away from the CUR hotspot.
    let density = pix.width() as f32 / 32.;
    let size = s.pointer_size.clamp(12, 26) as f32;
    let scale = density * (0.78 + (size - 12.) * 0.035);
    let at = Transform::from_row(scale, 0., 0., scale, hot.0 as f32, hot.1 as f32);
    let mut path = PathBuilder::new();
    path.move_to(0., 0.);
    match kind {
        Pure | Edge => {
            for (x, y) in [
                (0., 17.8),
                (4.65, 13.4),
                (8.2, 21.1),
                (11.45, 19.65),
                (7.98, 12.05),
                (14.6, 12.05),
            ] {
                path.line_to(x, y)
            }
        }
        Ink => {
            for (x, y) in [
                (0.8, 18.3),
                (5.15, 14.2),
                (8.55, 21.15),
                (12.48, 19.22),
                (9.05, 12.34),
                (15.35, 12.05),
            ] {
                path.line_to(x, y)
            }
        }
        Slim => {
            for (x, y) in [
                (0., 16.8),
                (3.8, 12.8),
                (7.55, 21.25),
                (9.8, 20.25),
                (6.1, 11.86),
                (11.72, 11.86),
            ] {
                path.line_to(x, y)
            }
        }
        Soft => {
            path.line_to(0.94, 15.87);
            path.quad_to(1.05, 18.8, 3.05, 16.7);
            path.line_to(5.15, 14.5);
            path.line_to(8.15, 20.15);
            path.cubic_to(9.51, 22.72, 13.1, 20.66, 11.83, 18.28);
            path.line_to(8.98, 12.74);
            path.line_to(13.85, 12.37);
            path.quad_to(16.4, 12.18, 14.42, 10.55);
        }
        Notch => {
            for (x, y) in [
                (1.26, 17.92),
                (5.88, 13.67),
                (9.12, 20.22),
                (12.9, 18.38),
                (9.61, 11.77),
                (15.65, 11.2),
            ] {
                path.line_to(x, y)
            }
        }
    }
    path.close();
    let path = path.finish().unwrap();
    let [r, g, b] = s.rgb();
    let accent = u32::from_be_bytes([0, r, g, b]);
    let fill = match kind {
        Edge => PAPER,
        Notch => CARBON,
        _ => accent,
    };
    let [_, fr, fg, fb] = fill.to_be_bytes();
    let light = 299 * fr as u32 + 587 * fg as u32 + 114 * fb as u32 > 145000;
    let border = if light { 0x10141b } else { 0xffffff };
    let weight = match kind {
        Slim => 1.04,
        Pure => 1.18,
        Soft => 1.28,
        _ => 1.36,
    };
    let stroke = Stroke {
        width: 2. * weight * density / scale,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pix.stroke_path(
        &path,
        &paint(0x040915, 62),
        &stroke,
        at.post_translate(0.45 * density, 1.08 * density),
        None,
    );
    pix.stroke_path(&path, &paint(border, 255), &stroke, at, None);
    pix.fill_path(&path, &paint(fill, 255), FillRule::Winding, at, None);
    if kind.accent_only() {
        let points = if kind == Edge {
            [(0.58, 1.22), (12.75, 11.36), (7.19, 11.36), (4.88, 8.16)]
        } else {
            [(6.33, 13.24), (9.13, 11.87), (10.22, 14.05), (7.42, 15.42)]
        };
        let mut facet = PathBuilder::new();
        facet.move_to(points[0].0, points[0].1);
        for &(x, y) in &points[1..] {
            facet.line_to(x, y)
        }
        facet.close();
        pix.fill_path(
            &facet.finish().unwrap(),
            &paint(accent, 255),
            FillRule::Winding,
            at,
            None,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{art, model, motion::Click, overlay::Config};
    #[test]
    fn six_distinct_native_arrows_are_still_by_default() {
        let mut files = std::collections::HashSet::new();
        for classic in ALL {
            let mut s = classic.settings();
            assert!(s.plain_arrow());
            assert!(!Config::from(&s, true).enabled);
            assert_eq!(s.reaction(), Click::Off);
            assert!(files.insert(art::cur("Arrow", &s, 0.)));
            for n in [32, 48, 64] {
                for size in [12, 17, 26] {
                    s.pointer_size = size;
                    let image = art::draw("Arrow", n, &s, 0.);
                    let (x, y) = art::hot("Arrow", n, &s);
                    assert_eq!((x, y), ((n / 16) as u16, (n / 16) as u16));
                    assert!(image.pixel(x.into(), y.into()).unwrap().alpha() > 200);
                    assert!(
                        (0..n).all(|i| image.pixel(i, n - 1).unwrap().alpha() < 32
                            && image.pixel(n - 1, i).unwrap().alpha() < 32),
                        "{classic:?}: {size} at {n}"
                    );
                }
            }
        }
    }
    #[test]
    fn click_only_is_independent_of_motion_and_survives_reload() {
        let mut s = Ink.settings();
        s.trail_enabled = true;
        s.clicks.insert(s.scheme.clone(), Click::Ripple);
        let encoded = serde_json::to_string(&s).unwrap();
        let mut s: Settings = serde_json::from_str(&encoded).unwrap();
        let c = Config::from(&s, true);
        assert!(c.still && c.enabled && !c.orbit && c.kind.is_none());
        assert_eq!(c.reaction, Click::Ripple);
        s.effect_orbit = Some(false);
        assert!(!Config::from(&s, true).still);
        s.effect_orbit = Some(true);
        assert!(Config::from(&s, true).orbit);
    }
    #[test]
    fn classic_catalog_inherits_available_windows_companions() {
        let packs = model::catalog();
        let stock = &packs[crate::motion::BUILTINS];
        for kind in ALL {
            let p = packs.iter().find(|p| p.name == kind.name()).unwrap();
            assert!(!p.paths.contains_key("Arrow"));
            for (role, file) in &stock.paths {
                if role != "Arrow" && file.is_file() {
                    assert_eq!(p.paths.get(role), Some(file));
                }
            }
        }
    }
}
