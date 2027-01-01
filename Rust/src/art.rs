use crate::model::{Pack, ROLES, Res, Settings, validate};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};
pub fn hot(role: &str, n: u32, s: &Settings) -> (u16, u16) {
    let u = (n as f32 / 32.0 * 2.0).round() as u16;
    if role == "Arrow"
        && let Some(kind) = s.kind()
    {
        return kind.hot(n);
    }
    match role {
        "Arrow" if s.scheme == "ORBIT" => (n as u16 / 2, n as u16 / 2),
        "UpArrow" => (n as u16 / 2, u),
        "Hand" => ((n as f32 / 32.0 * 5.0).round() as u16, u),
        "Arrow" | "AppStarting" | "Help" | "NWPen" => (u, u),
        _ => (n as u16 / 2, n as u16 / 2),
    }
}
struct Painter {
    pix: Pixmap,
    x: f32,
    y: f32,
    sc: f32,
    color: [u8; 3],
    weight: f32,
}
impl Painter {
    fn paint(&self, edge: bool) -> Paint<'static> {
        let mut p = Paint::default();
        if edge {
            p.set_color_rgba8(13, 22, 28, 245)
        } else {
            p.set_color_rgba8(self.color[0], self.color[1], self.color[2], 255)
        }
        p.anti_alias = true;
        p
    }
    fn path(&self, pts: &[(f32, f32)], close: bool) -> tiny_skia::Path {
        let mut b = PathBuilder::new();
        b.move_to(self.x + pts[0].0 * self.sc, self.y + pts[0].1 * self.sc);
        for &(x, y) in &pts[1..] {
            b.line_to(self.x + x * self.sc, self.y + y * self.sc);
        }
        if close {
            b.close();
        }
        b.finish().unwrap()
    }
    fn stroke(&mut self, path: &tiny_skia::Path, edge: bool) {
        let mut s = Stroke::default();
        s.width = (self.weight + if edge { 1.3 } else { 0.0 }) * self.sc;
        s.line_cap = LineCap::Round;
        s.line_join = LineJoin::Round;
        let p = self.paint(edge);
        self.pix
            .stroke_path(path, &p, &s, Transform::identity(), None);
    }
    fn line(&mut self, pts: &[(f32, f32)]) {
        let p = self.path(pts, false);
        self.stroke(&p, true);
        self.stroke(&p, false);
    }
    fn polygon(&mut self, pts: &[(f32, f32)], filled: bool) {
        let p = self.path(pts, true);
        self.stroke(&p, true);
        if filled {
            let paint = self.paint(false);
            self.pix
                .fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        } else {
            self.stroke(&p, false);
        }
    }
    fn circle(&mut self, x: f32, y: f32, r: f32, fill: bool) {
        let p = PathBuilder::from_circle(self.x + x * self.sc, self.y + y * self.sc, r * self.sc)
            .unwrap();
        self.stroke(&p, true);
        if fill {
            let paint = self.paint(false);
            self.pix
                .fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        } else {
            self.stroke(&p, false);
        }
    }
    fn arc(&mut self, x: f32, y: f32, r: f32, phase: f32, len: f32) {
        let pts = (0..=24)
            .map(|i| {
                let a = (phase + len * i as f32 / 24.0).to_radians();
                (x + r * a.cos(), y + r * a.sin())
            })
            .collect::<Vec<_>>();
        self.line(&pts);
    }
    fn arrow(&mut self, z: f32, style: &str) {
        let v: Vec<(f32, f32)> = match style {
            "Outline" => vec![(0., 0.), (2., 18.), (7., 11.), (15., 10.)],
            "Compact" => vec![(0., 0.), (1.7, 15.), (6., 9.5), (12., 8.5)],
            "Diamond" => vec![(0., 0.), (2., 16.), (6.7, 10.), (14., 8.), (7.5, 5.5)],
            _ => vec![(0., 0.), (1.8, 17.), (6.8, 10.), (14., 9.)],
        };
        let pts = v
            .into_iter()
            .map(|(x, y)| (x * z, y * z))
            .collect::<Vec<_>>();
        self.polygon(&pts, style != "Outline");
    }
    fn double_arrow(&mut self, angle: f32) {
        let a = angle.to_radians();
        let rotate = |(x, y): (f32, f32)| (x * a.cos() - y * a.sin(), x * a.sin() + y * a.cos());
        for v in [
            vec![(-8., 0.), (8., 0.)],
            vec![(-4., -4.), (-8., 0.), (-4., 4.)],
            vec![(4., -4.), (8., 0.), (4., 4.)],
        ] {
            let v = v.into_iter().map(rotate).collect::<Vec<_>>();
            self.line(&v);
        }
    }
}
pub fn draw(role: &str, n: u32, s: &Settings, phase: f32) -> Pixmap {
    let (x, y) = hot(role, n, s);
    let style = s.style(role);
    let mut p = Painter {
        pix: Pixmap::new(n, n).unwrap(),
        x: x as f32,
        y: y as f32,
        sc: n as f32 / 32.0 * s.pointer_size as f32 / 20.0,
        color: s.rgb(),
        weight: if style == "Compact" {
            1.5
        } else if style == "Outline" {
            1.6
        } else {
            1.75
        },
    };
    if role == "Arrow"
        && let Some(kind) = s.classic()
    {
        crate::classic::draw(p.pix.as_mut(), kind, s, (x, y));
        return p.pix;
    }
    if role == "Arrow"
        && let Some(kind) = s.kind()
    {
        crate::motion::native(p.pix.as_mut(), kind, s);
        return p.pix;
    }
    if role == "Arrow" && s.scheme == "ORBIT" {
        p.circle(0., 0., if style == "Compact" { 2.0 } else { 2.6 }, true);
        return p.pix;
    }
    match role {
        "Arrow" => p.arrow(1., style),
        "Hand" => p.polygon(
            &[
                (0., 0.),
                (2., -0.25),
                (3., 1.),
                (3., 7.),
                (5., 5.),
                (7., 6.),
                (8., 7.),
                (10., 6.8),
                (12., 9.),
                (12., 13.),
                (9., 18.),
                (3., 18.),
                (-0.5, 14.),
                (-3.2, 9.5),
                (-1.5, 8.),
                (0., 10.),
            ],
            style != "Outline",
        ),
        "IBeam" => {
            p.line(&[(-4., -8.), (4., -8.)]);
            p.line(&[(0., -8.), (0., 8.)]);
            p.line(&[(-4., 8.), (4., 8.)]);
        }
        "Wait" => p.arc(0., 0., 6.5, phase, 240.),
        "AppStarting" => {
            p.arrow(0.78, style);
            p.arc(13., 14., 4.2, phase, 240.);
        }
        "Crosshair" => {
            for v in [
                [(-8., 0.), (-2., 0.)],
                [(2., 0.), (8., 0.)],
                [(0., -8.), (0., -2.)],
                [(0., 2.), (0., 8.)],
            ] {
                p.line(&v);
            }
            p.circle(0., 0., 0.75, true);
        }
        "SizeWE" => p.double_arrow(0.),
        "SizeNS" => p.double_arrow(90.),
        "SizeNWSE" => p.double_arrow(45.),
        "SizeNESW" => p.double_arrow(-45.),
        "SizeAll" => {
            p.double_arrow(0.);
            p.double_arrow(90.);
        }
        "No" => {
            p.circle(0., 0., 7., false);
            p.line(&[(-4.8, -4.8), (4.8, 4.8)]);
        }
        "UpArrow" => p.polygon(
            &[
                (0., 0.),
                (-5., 7.),
                (-2., 7.),
                (-2., 15.),
                (2., 15.),
                (2., 7.),
                (5., 7.),
            ],
            style != "Outline",
        ),
        "Help" => {
            p.arrow(0.72, style);
            p.arc(15., 9., 3.8, 190., 220.);
            p.line(&[(15., 12.), (15., 14.)]);
            p.circle(15., 17., 1., true);
        }
        "NWPen" => {
            p.polygon(
                &[(0., 0.), (4., 1.), (14., 11.), (11., 14.), (1., 4.)],
                style != "Outline",
            );
            p.line(&[(9., 8.), (12., 11.)]);
        }
        "Pin" => {
            p.circle(0., -3., 4.9, false);
            p.line(&[(-3.7, 0.5), (0., 8.), (3.7, 0.5)]);
            p.circle(0., -3., 1.5, true);
        }
        "Person" => {
            p.circle(0., -5., 3.4, false);
            p.arc(0., 7., 5.5, 185., 170.);
            p.line(&[(-5., 7.), (-5., 9.), (5., 9.), (5., 7.)]);
        }
        _ => p.arrow(1., style),
    }
    p.pix
}
fn put16(v: &mut Vec<u8>, n: u16) {
    v.extend(n.to_le_bytes());
}
fn put32(v: &mut Vec<u8>, n: u32) {
    v.extend(n.to_le_bytes());
}
fn dib(p: &Pixmap) -> Vec<u8> {
    let n = p.width() as usize;
    let mask_stride = ((n + 31) / 32) * 4;
    let mut d = Vec::with_capacity(40 + n * n * 4 + mask_stride * n);
    for v in [40, n as u32, (n * 2) as u32] {
        put32(&mut d, v);
    }
    put16(&mut d, 1);
    put16(&mut d, 32);
    for v in [0, (n * n * 4 + mask_stride * n) as u32, 0, 0, 0, 0] {
        put32(&mut d, v);
    }
    let data = p.data();
    for y in (0..n).rev() {
        for x in 0..n {
            let i = (y * n + x) * 4;
            let a = data[i + 3];
            let un = |v: u8| {
                if a == 0 {
                    0
                } else {
                    ((v as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8
                }
            };
            d.extend([un(data[i + 2]), un(data[i + 1]), un(data[i]), a]);
        }
    }
    for y in (0..n).rev() {
        let mut mask = vec![0; mask_stride];
        for x in 0..n {
            if data[(y * n + x) * 4 + 3] == 0 {
                mask[x / 8] |= 128 >> (x % 8);
            }
        }
        d.extend(mask);
    }
    d
}
pub fn cur(role: &str, s: &Settings, phase: f32) -> Vec<u8> {
    encode_cursor(|n| draw(role, n, s, phase), |n| hot(role, n, s))
}
pub fn encode_cursor(
    image: impl Fn(u32) -> Pixmap,
    hotspot: impl Fn(u32) -> (u16, u16),
) -> Vec<u8> {
    let sizes = [32, 48, 64];
    let frames = sizes.iter().map(|&n| dib(&image(n))).collect::<Vec<_>>();
    let mut f = Vec::new();
    put16(&mut f, 0);
    put16(&mut f, 2);
    put16(&mut f, 3);
    let mut offset = 54u32;
    for (i, &n) in sizes.iter().enumerate() {
        let (x, y) = hotspot(n);
        f.extend([n as u8, n as u8, 0, 0]);
        put16(&mut f, x);
        put16(&mut f, y);
        put32(&mut f, frames[i].len() as u32);
        put32(&mut f, offset);
        offset += frames[i].len() as u32;
    }
    for b in frames {
        f.extend(b);
    }
    f
}
fn chunk(buf: &mut Vec<u8>, tag: &[u8; 4], d: &[u8]) {
    buf.extend(tag);
    put32(buf, d.len() as u32);
    buf.extend(d);
    if d.len() % 2 > 0 {
        buf.push(0);
    }
}
pub fn ani(role: &str, s: &Settings) -> Vec<u8> {
    let n = 30u32;
    encode_animation(&[2; 30], |i| cur(role, s, 360. * i as f32 / n as f32))
}

// Windows ANI durations use sixtieths of a second.
pub fn encode_animation(rates: &[u32], frame: impl Fn(usize) -> Vec<u8>) -> Vec<u8> {
    let n = rates.len() as u32;
    let mut data = b"ACON".to_vec();
    let mut h = Vec::new();
    for a in [36, n, n, 0, 0, 0, 0, rates[0], 1] {
        put32(&mut h, a);
    }
    chunk(&mut data, b"anih", &h);
    if rates.iter().any(|r| *r != rates[0]) {
        let mut timing = Vec::new();
        for &rate in rates {
            put32(&mut timing, rate);
        }
        chunk(&mut data, b"rate", &timing);
    }
    let mut list = b"fram".to_vec();
    for i in 0..rates.len() {
        chunk(&mut list, b"icon", &frame(i));
    }
    chunk(&mut data, b"LIST", &list);
    let mut out = Vec::new();
    chunk(&mut out, b"RIFF", &data);
    out
}
pub fn generate(s: &Settings, pack: &Pack, dir: &Path) -> Res<BTreeMap<String, PathBuf>> {
    fs::create_dir_all(dir)?;
    let mut files = BTreeMap::new();
    for r in ROLES {
        let anim = matches!(r.key, "Wait" | "AppStarting");
        let out = if let Some(src) = pack.paths.get(r.key) {
            validate(src)?;
            let dest = dir.join(format!(
                "{}.{}",
                r.key,
                src.extension().unwrap().to_string_lossy().to_lowercase()
            ));
            fs::copy(src, &dest)?;
            dest
        } else {
            let path = dir.join(format!("{}.{}", r.key, if anim { "ani" } else { "cur" }));
            fs::write(
                &path,
                if anim {
                    ani(r.key, s)
                } else {
                    cur(r.key, s, 0.)
                },
            )?;
            path
        };
        validate(&out)?;
        files.insert(r.key.to_string(), out);
    }
    Ok(files)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn headers() {
        let s = Settings::default();
        let b = cur("Arrow", &s, 0.);
        assert_eq!(&b[..6], &[0, 0, 2, 0, 3, 0]);
        let a = ani("Wait", &s);
        assert_eq!(&a[..4], b"RIFF");
        assert_eq!(&a[8..12], b"ACON");
    }
}
