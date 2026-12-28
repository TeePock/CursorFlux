//! Native cursor artwork and the companion layer share the same logical coordinates.
use crate::model::Settings;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, PixmapMut, Stroke, Transform};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Click {
    Original,
    Flash,
    Ripple,
    Sparks,
    #[serde(other)]
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Prism,
    Focus,
    Ribbon,
    Glider,
    Pixel,
    Salem,
    Koi,
    Slime,
    Dart,
    Nova,
}
use Kind::*;
pub const STYLES: [Kind; 10] = [
    Prism, Focus, Ribbon, Glider, Pixel, Salem, Koi, Slime, Dart, Nova,
];
pub const ANIMATED: usize = STYLES.len() + 2;
pub const BUILTINS: usize = ANIMATED + crate::classic::ALL.len();
impl Kind {
    pub fn from(s: &str) -> Option<Self> {
        STYLES.iter().copied().find(|k| k.name() == s)
    }
    pub fn name(self) -> &'static str {
        self.info().0
    }
    pub fn accent(self) -> u32 {
        self.info().1
    }
    pub fn description(self) -> &'static str {
        self.info().2
    }
    pub fn reaction(self) -> &'static str {
        self.info().3
    }
    fn info(self) -> (&'static str, u32, &'static str, &'static str) {
        match self {
            Prism => ("PRISM", 0x6cecff, "Стекло и цветные грани", "Грани"),
            Focus => ("FOCUS", 0xff765c, "Подвижная рамка прицела", "Захват"),
            Ribbon => ("RIBBON", 0xf191ff, "Две шёлковые ленты", "Петли"),
            Glider => ("GLIDER", 0x91c6ff, "Бумажный самолётик", "Бочка"),
            Pixel => ("PIXEL", 0xffce56, "Пиксельная перчатка", "Пиксели"),
            Salem => ("SALEM", 0xc6a1ff, "Кот ловит звезду", "Лапка"),
            Koi => ("KOI", 0xff6339, "Карп с гибким хвостом", "Рябь"),
            Slime => ("SLIME", 0xbaff57, "Упругая капля", "Брызги"),
            Dart => ("DART", 0x78edeb, "Двойное остриё", "Сжатие"),
            Nova => ("NOVA", 0xffde86, "След из созвездий", "Сияние"),
        }
    }
    // A rotating/deforming body needs a fixed, visible hardware aim point.
    pub fn moving_body(self) -> bool {
        matches!(self, Focus | Glider | Salem | Koi | Slime | Dart)
    }
    pub fn hot(self, n: u32) -> (u16, u16) {
        let (x, y) = match self {
            Prism => (3, 3),
            Dart => (5, 5),
            Pixel => (11, 2),
            Salem => (5, 5),
            Glider => (25, 7),
            Koi => (27, 5),
            _ => (16, 16),
        };
        (((x * n + 16) / 32) as u16, ((y * n + 16) / 32) as u16)
    }
}
impl Settings {
    pub fn kind(&self) -> Option<Kind> {
        Kind::from(&self.scheme)
    }
    pub fn signature(&self) -> Option<Kind> {
        self.kind()
            .filter(|_| self.effect_orbit.is_none() && self.trail_enabled)
    }
    pub fn has_pulse(&self) -> bool {
        self.orbit() || (self.scheme == "ORBIT" && self.without_trail())
    }
    pub fn select_click(&mut self, choice: Click) {
        self.clicks.insert(self.scheme.clone(), choice);
        // Old settings may have movement disabled without a separate no-trail preference.
        if !self.trail_enabled && choice != Click::Off {
            self.select_no_trail();
        } else if self.plain_arrow() {
            self.trail_enabled = choice != Click::Off;
        }
    }
    pub fn select_no_trail(&mut self) {
        self.no_trail.insert(self.scheme.clone());
        self.effect_orbit = None;
        self.trail_enabled = self.kind().is_some()
            || self.scheme == "ORBIT"
            || self
                .clicks
                .get(&self.scheme)
                .is_some_and(|c| *c != Click::Off);
        if self.plain_arrow() && self.reaction() == Click::Off {
            self.trail_enabled = false;
        }
    }
    pub fn reaction(&self) -> Click {
        if !self.trail_enabled {
            return Click::Off;
        }
        let default = match self.signature() {
            Some(Pixel) => Click::Flash,
            Some(_) => Click::Original,
            None if self.has_pulse() && self.click_pulse => Click::Original,
            None => Click::Off,
        };
        let click = self.clicks.get(&self.scheme).copied().unwrap_or(default);
        if click == Click::Original && self.signature().is_none() && !self.has_pulse() {
            Click::Flash
        } else {
            click
        }
    }
}
#[derive(Default, Copy, Clone, Debug)]
struct V(f32, f32);
impl std::ops::Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        V(self.0 + b.0, self.1 + b.1)
    }
}
impl std::ops::Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        V(self.0 - b.0, self.1 - b.1)
    }
}
impl std::ops::Mul<f32> for V {
    type Output = Self;
    fn mul(self, b: f32) -> Self {
        V(self.0 * b, self.1 * b)
    }
}
impl V {
    fn angle(a: f32) -> Self {
        V(a.cos(), a.sin())
    }
    fn perp(self) -> Self {
        V(-self.1, self.0)
    }
    fn len(self) -> f32 {
        self.0.hypot(self.1)
    }
    fn unit(self) -> Self {
        self * (1. / self.len().max(0.001))
    }
    fn limit(self, n: f32) -> Self {
        if self.len() > n {
            self.unit() * n
        } else {
            self
        }
    }
    fn local(self, x: f32, y: f32) -> Self {
        self * x + self.perp() * y
    }
}
const O: V = V(0., 0.);
const WHITE: u32 = 0xfffaff;
const INK: u32 = 0x131429;
struct Brush<'a> {
    pix: PixmapMut<'a>,
    origin: V,
    scale: f32,
    bgra: bool,
    accent: u32,
}
impl Brush<'_> {
    fn paint(&self, c: u32, a: f32) -> Paint<'static> {
        let mut p = Paint::default();
        let [_, mut r, g, mut b] = c.to_be_bytes();
        if self.bgra {
            std::mem::swap(&mut r, &mut b);
        }
        p.set_color_rgba8(r, g, b, (a.clamp(0., 1.) * 255.) as u8);
        p
    }
    fn path(&mut self, pts: &[V], close: bool, w: f32, col: u32, alpha: f32) {
        if pts.len() < 2 || alpha < 0.005 {
            return;
        }
        let mut builder = PathBuilder::new();
        for (i, p) in pts.iter().enumerate() {
            let V(x, y) = self.origin + *p * self.scale;
            if i == 0 {
                builder.move_to(x, y)
            } else {
                builder.line_to(x, y)
            }
        }
        if close {
            builder.close()
        }
        let Some(p) = builder.finish() else { return };
        let paint = self.paint(col, alpha);
        if w > 0. {
            let stroke = Stroke {
                width: (w * self.scale).max(0.65),
                line_join: LineJoin::Round,
                line_cap: LineCap::Round,
                ..Stroke::default()
            };
            self.pix
                .stroke_path(&p, &paint, &stroke, Transform::identity(), None);
        } else {
            self.pix
                .fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }
    fn poly(&mut self, p: &[V], col: u32, a: f32) {
        self.path(p, true, 0., col, a)
    }
    fn edge(&mut self, p: &[V], col: u32, w: f32) {
        self.path(p, true, w, INK, 0.93);
        self.poly(p, col, 1.)
    }
    fn line(&mut self, p: V, q: V, w: f32, c: u32, a: f32) {
        self.path(&[p, q], false, w, c, a)
    }
    fn disk(&mut self, z: V, r: f32, c: u32, a: f32) {
        if a < 0.005 || r <= 0. {
            return;
        }
        let V(x, y) = self.origin + z * self.scale;
        if let Some(path) = PathBuilder::from_circle(x, y, r * self.scale) {
            let paint = self.paint(c, a);
            self.pix.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }
    fn ring(&mut self, z: V, r: f32, c: u32, a: f32, w: f32) {
        let V(x, y) = self.origin + z * self.scale;
        if let Some(path) = PathBuilder::from_circle(x, y, r * self.scale) {
            let paint = self.paint(c, a);
            self.pix.stroke_path(
                &path,
                &paint,
                &Stroke {
                    width: w * self.scale,
                    ..Stroke::default()
                },
                Transform::identity(),
                None,
            );
        }
    }
    fn glow(&mut self, z: V, r: f32, c: u32, a: f32) {
        for i in 1..=6 {
            self.disk(z, r * i as f32 / 6., c, a * (7 - i) as f32 / 24.)
        }
    }
    fn star(&mut self, z: V, r: f32, c: u32, a: f32) {
        let points: [V; 8] = std::array::from_fn(|i| {
            z + V::angle(i as f32 * TAU / 8.) * r * if i % 2 == 0 { 1. } else { 0.25 }
        });
        self.poly(&points, c, a);
    }
    fn square(&mut self, z: V, r: f32, c: u32, a: f32) {
        self.poly(
            &[z + V(-r, -r), z + V(r, -r), z + V(r, r), z + V(-r, r)],
            c,
            a,
        )
    }
    // Use one sprite at every size. Integrate the area of each source cell
    // inside a destination pixel, so thin strokes cannot disappear or double
    // when the scale crosses a rounding boundary.
    fn pixel_glove(&mut self) {
        const ROWS: [&[u8; 14]; 18] = [
            b"....##........",
            b"...#ww#.......",
            b"...#wc#.......",
            b"...#wc#.......",
            b"...#wc###.....",
            b"...#wc#ww##...",
            b"...#wc#ww#w##.",
            b".###wc#ww#w#w#",
            b"#ww#wwwwwwwww#",
            b"#cwwwwwwwwwwc#",
            b".#cwwwwwwwwwc#",
            b"..#cwwwwwwwcc#",
            b"..#cwwwwwwccs#",
            b"...#cccccccs#.",
            b"....########..",
            b"....#cccccc#..",
            b"....#ssssss#..",
            b"....########..",
        ];
        const UNIT: usize = ROWS.len();
        const AREA: u32 = (UNIT * UNIT) as u32;
        // A screen pixel spans UNIT subpixels, a sprite cell spans height.
        let height = (PIXEL_HEIGHT * self.scale).round().max(1.) as usize;
        // Centre the narrow fingertip over the click pixel at sub-unit scales.
        let tip = 5 * height;
        let phase = if height < UNIT {
            (UNIT + UNIT / 2 - tip % UNIT) % UNIT
        } else {
            0
        };
        let width = (height * ROWS[0].len() + phase).div_ceil(UNIT);
        let left = self.origin.0 as i32 - ((tip + phase) / UNIT) as i32;
        let top = self.origin.1 as i32;
        let stride = self.pix.width() as usize;
        let bounds = self.pix.height() as i32;
        let colors = [INK, 0xfffdef, self.accent, 0xff852c].map(|color| {
            let [_, r, g, b] = color.to_be_bytes();
            if self.bgra { [b, g, r] } else { [r, g, b] }
        });
        let data = self.pix.data_mut();
        for y in 0..height {
            let py = top + y as i32;
            if !(0..bounds).contains(&py) {
                continue;
            }
            let y0 = y * UNIT;
            let y1 = y0 + UNIT;
            for x in 0..width {
                let px = left + x as i32;
                if !(0..stride as i32).contains(&px) {
                    continue;
                }
                let x0 = (x * UNIT).saturating_sub(phase);
                let x1 = ((x + 1) * UNIT - phase).min(ROWS[0].len() * height);
                let mut covered = 0;
                let mut rgb = [0; 3];
                for (sy, row) in ROWS
                    .iter()
                    .enumerate()
                    .take(y1.div_ceil(height))
                    .skip(y0 / height)
                {
                    let dy = y1.min((sy + 1) * height) - y0.max(sy * height);
                    for (sx, cell) in row
                        .iter()
                        .enumerate()
                        .take(x1.div_ceil(height))
                        .skip(x0 / height)
                    {
                        let color = match cell {
                            b'#' => colors[0],
                            b'w' => colors[1],
                            b'c' => colors[2],
                            b's' => colors[3],
                            _ => continue,
                        };
                        let dx = x1.min((sx + 1) * height) - x0.max(sx * height);
                        let weight = (dx * dy) as u32;
                        covered += weight;
                        for (sum, v) in rgb.iter_mut().zip(color) {
                            *sum += weight * u32::from(v);
                        }
                    }
                }
                if covered == 0 {
                    continue;
                }
                let offset = 4 * (py as usize * stride + px as usize);
                let src = [rgb[0], rgb[1], rgb[2], 255 * covered];
                for (out, sum) in data[offset..offset + 4].iter_mut().zip(src) {
                    *out = ((sum + u32::from(*out) * (AREA - covered) + AREA / 2) / AREA) as u8;
                }
            }
        }
    }
    fn head(&mut self, k: Kind) {
        let c = self.accent;
        match k {
            Prism => {
                let (l, m, r, h) = (V(5., 25.), V(11., 14.7), V(23., 14.), V(7.7, 10.6));
                self.edge(&[O, l, m, r], c, 3.);
                self.poly(&[O, h, r], 0xd4eaff, 1.);
                self.poly(&[m, h, l], 0x725ae5, 1.);
                self.poly(&[h, m, r], 0x1888ac, 0.77);
                self.path(&[O, l, m, r], true, 1.1, WHITE, 1.);
                self.path(&[l, h, r], false, 0.87, WHITE, 0.96);
                self.line(O, h, 1., WHITE, 1.);
            }
            Pixel => self.pixel_glove(),
            Ribbon => {
                let a = V(4., -13.);
                let b = V(6., 2.);
                let d = V(-3., 11.);
                let e = V(-6., -2.);
                self.edge(&[a, b, d, e], c, 3.);
                self.poly(&[a, b, d], 0x904cf7, 0.9);
                self.path(&[a, b, d, e], true, 1.15, WHITE, 1.);
                self.star(O, 5., WHITE, 1.);
            }
            Nova => {
                self.star(O, 15., INK, 1.);
                self.star(O, 12.6, c, 1.);
                self.star(O, 7., WHITE, 1.);
            }
            Glider | Dart => {
                self.disk(O, 1.45, INK, 1.);
                self.disk(O, 1.05, WHITE, 1.);
            }
            Koi | Salem | Slime => {}
            Focus => {
                self.disk(O, 3.35, INK, 1.);
                self.disk(O, 2.52, c, 1.);
                self.disk(O, 1.53, WHITE, 1.);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Sample {
    pos: V,
    time: f64,
    heading: V,
    distance: f32,
}
#[derive(Default)]
pub struct Motion {
    history: std::collections::VecDeque<Sample>,
    direction: Option<f32>,
    last_buttons: Option<u8>,
    click_time: Option<f64>,
}
impl Motion {
    pub fn step(&mut self, x: f32, y: f32, t: f64, buttons: u8) {
        let pos = V(x, y);
        if let Some(prev) = self.history.back() {
            let dt = t - prev.time;
            let v = pos - prev.pos;
            if !(0.0..=110.).contains(&dt) || v.len() > 360. {
                *self = Self::default()
            } else if v.len() > 0.45 {
                let target = v.1.atan2(v.0);
                let angle = self.direction.unwrap_or(target);
                let delta = target - angle;
                self.direction = Some(if delta.cos() < -0.85 {
                    target
                } else {
                    angle + delta.sin().atan2(delta.cos()) * (1. - (-dt as f32 / 22.).exp())
                });
            }
        }
        if self.last_buttons.is_some_and(|b| buttons & !b != 0) {
            self.click_time = Some(t)
        }
        self.last_buttons = Some(buttons);
        while self.history.len() >= 64 || self.history.front().is_some_and(|s| t - s.time > 440.) {
            self.history.pop_front();
        }
        let distance = self
            .history
            .back()
            .map_or(0., |p| (p.distance + (pos - p.pos).len()) % 65536.);
        self.history.push_back(Sample {
            pos,
            time: t,
            distance,
            heading: V::angle(self.direction.unwrap_or(-PI / 4.)),
        });
    }
    pub fn settled(&self) -> bool {
        self.history.front().is_none_or(|a| {
            self.history
                .iter()
                .all(|b| b.pos.0 == a.pos.0 && b.pos.1 == a.pos.1)
        })
    }
    fn age(&self) -> f32 {
        match (self.history.back(), self.click_time) {
            (Some(p), Some(t)) => ((p.time - t) / 1000.) as f32,
            _ => 10.,
        }
    }
    // Samples stay in desktop pixels. Only translate to the DIB at draw time.
    // In particular, never clamp an old position to a radius around today's tip.
    fn trail(&self, life: f32, scale: f32) -> impl Iterator<Item = (Sample, V, f32)> + '_ {
        let now = self.history.back();
        self.history.iter().rev().map_while(move |s| {
            let last = now?;
            let age = (last.time - s.time) as f32;
            (age < life).then(|| (*s, (s.pos - last.pos) * (1. / scale), 1. - age / life))
        })
    }
    // Space particles by distance travelled, with a phase fixed to the stroke,
    // rather than redistributing all particles from the newest position.
    fn marks(&self, life: f32, scale: f32, gap: f32) -> impl Iterator<Item = (V, f32, i32)> + '_ {
        let step = gap * scale;
        let mut newer = None;
        self.trail(life, scale)
            .flat_map(move |(sample, point, fade)| {
                let (to, alpha) = newer.replace((point, fade)).unwrap_or((point, fade));
                let delta: V = to - point;
                let length = delta.len() * scale;
                let start = (sample.distance / step).floor() as i32 + 1;
                let end = ((sample.distance + length) / step).floor() as i32;
                (start..=end).map(move |id| {
                    let q =
                        ((id as f32 * step - sample.distance) / length.max(0.001)).clamp(0., 1.);
                    (point + delta * q, fade + (alpha - fade) * q, id)
                })
            })
    }
    fn lag(&self, ms: f32) -> V {
        let Some(now) = self.history.back() else {
            return O;
        };
        let mut next = now;
        let t = now.time - ms as f64;
        for s in self.history.iter().rev() {
            if s.time <= t {
                let a = ((t - s.time) / (next.time - s.time).max(0.01)) as f32;
                return s.pos + (next.pos - s.pos) * a - now.pos;
            }
            next = s;
        }
        next.pos - now.pos
    }
}

impl Brush<'_> {
    fn body(&mut self, k: Kind, m: &Motion, t: f32, age: f32, life: f32, width: f32) {
        let c = self.accent;
        let v = m.lag(62.) * (1. / self.scale);
        let speed = (v.len() / 17.).min(1.);
        let u = V::angle(m.direction.unwrap_or(-PI / 4.));
        let phase = (age / 0.4).min(1.);
        let wave = (phase * PI).sin().max(0.);
        let expand = 1. - (1. - phase).powi(3);
        let fall = 1. - phase * phase;
        let push = (-age * 15.).exp();
        let scale = self.scale;

        match k {
            Prism => {
                if life > 0. {
                    for i in [-1., 1.] {
                        let z = m.lag(life * (0.13 + i * 0.046)) * (1. / scale)
                            + V(i * (1.55 + push * 4.), 0.);
                        let pts = [z, z + V(5., 25.), z + V(11., 14.7), z + V(23., 14.)];
                        let col = if i < 0. { 0xff517e } else { c };
                        self.poly(&pts, col, 0.12 + speed * 0.15);
                        self.path(&pts, true, width, col, 0.78);
                    }
                }
                if fall > 0. {
                    for i in 0..9 {
                        let d = V::angle(i as f32 * TAU / 9. + 0.33);
                        let z = d * (6. + expand * (21. + (i % 3) as f32 * 6.));
                        let b = V::angle(i as f32 * 2. + age * 7.) * (fall * 3.1);
                        let col = [0xff80a5, c, 0xc3b1ff][i % 3];
                        self.poly(
                            &[z + b * 1.6, z + b.local(-1., 0.74), z + b.local(-0.7, -0.8)],
                            col,
                            fall,
                        );
                        self.line(z + b * 1.6, z + b.local(-1., 0.74), 0.9, WHITE, fall);
                    }
                }
            }
            Focus => {
                let r = 13. + speed * 3.6 - push * 7. + wave * 1.6;
                let center = O;
                for i in 0..4 {
                    let e = V::angle(i as f32 * PI / 2.);
                    let z = center + e.local(r, r);
                    let arm = [z - e * 7., z - e * 1., z - e.perp(), z - e.perp() * 7.];
                    self.path(&arm, false, 2. * width + 1.6, INK, 0.84);
                    self.path(&arm, false, 2. * width, c, 1.);
                    self.line(e * 5., e * 8., 1.4, c, 1.);
                    self.line(center + e * r, center + e * (r + 3.), 1.3, c, 1.);
                    if fall > 0. {
                        let a = 15. + expand * 17.;
                        self.line(e * a, e * (a + fall * 8.), 1.6, WHITE, fall);
                        self.line(e * a, e.perp() * a, 1., c, fall * 0.76);
                    }
                }
            }
            Ribbon => {
                for i in [-1., 1.] {
                    let col = if i > 0. { c } else { 0x9683ff };
                    let mut prev = O;
                    for (s, pos, fade) in m.trail(life, scale) {
                        let angle = s.distance * 0.078;
                        let z = pos + V(0.52, -0.9) * (i * angle.sin() * 8.);
                        let w = fade.powf(0.65) * (4.7 + 1.4 * i * angle.cos()) * width;
                        if (prev - z).len() > 0.1 {
                            self.line(prev, z, w.max(0.4), col, fade.sqrt());
                            self.line(prev, z, (w * 0.26).max(0.5), WHITE, 0.5 * fade);
                        }
                        prev = z;
                    }
                    if fall > 0. {
                        let axis = V::angle(0.66 + age * 2.) * i;
                        let arr: [V; 41] = std::array::from_fn(|j| {
                            let a = TAU * j as f32 / 40.;
                            axis.local(13. * a.sin(), 17. * (1. - a.cos())) * expand
                        });
                        self.path(&arr, false, fall * 2.7, col, fall);
                        self.star(arr[20], 4. * fall, WHITE, fall);
                    }
                }
            }
            Glider => {
                let roll = TAU * phase * phase * (3. - 2. * phase);
                let a = u * (-25.);
                let b = u * -19.;
                let bank = roll.cos();
                let mut prev = b;
                for (s, pos, fade) in m.trail(life, scale) {
                    // Each dash belongs to the fold's position and heading at emission.
                    let end = pos - s.heading * 19.;
                    let segment = end - prev;
                    let len = segment.len();
                    if len > 0.15 {
                        let count = (len / 4.).ceil() as usize;
                        for j in 0..count {
                            let q = j as f32 / count as f32;
                            if (s.distance / scale + len * (1. - q)).rem_euclid(12.) < 8.
                                || (prev - b).len() < 1.
                            {
                                self.line(
                                    prev + segment * q,
                                    prev + segment * ((j + 1) as f32 / count as f32),
                                    1.65 * width,
                                    c,
                                    fade,
                                );
                            }
                        }
                    }
                    prev = end;
                }
                self.edge(&[O, b, u.local(-24., 5.)], 0x526fa9, 1.75);
                for i in [-1., 1.] {
                    let tip = a + u.perp() * (i * bank * 12.);
                    self.edge(&[O, tip, b], if i < 0. { WHITE } else { c }, 1.6);
                }
                self.line(O, b, 1.1, 0x537ed9, 1.);
                if fall > 0. {
                    for j in [0., PI] {
                        let pts: [V; 19] = std::array::from_fn(|i| {
                            a * 0.5 + V::angle(j + roll + 2.55 * i as f32 / 18.) * 24.
                        });
                        self.path(&pts, false, 1.5, c, fall);
                        self.star(pts[18], 4., WHITE, fall);
                    }
                }
            }
            Pixel => {
                // Emit from the cuff. Offsets depend on the sample, never the current heading.
                for (pos, fade, id) in m.marks(life, scale, 8.) {
                    let n = id as f32 * 2.45;
                    let z = pos + V(5. + 5. * n.sin(), 32. + 3. * (n * 0.63).cos());
                    self.square(z, 1.85 * width, if n.cos() > 0.6 { WHITE } else { c }, fade);
                }
                if fall > 0. {
                    for i in 0..8 {
                        let z = V::angle(i as f32 * PI / 4.) * (9. + expand * 16.);
                        self.square(z, 2.4 * fall, if i % 2 == 0 { c } else { WHITE }, fall);
                    }
                }
            }
            Salem => {
                self.star(O, 6.1, 0xffdb76, 1.);
                let z = V(16., 17.);
                let face = [
                    V(-14., 3.),
                    V(-13., -15.),
                    V(-5., -10.),
                    V(5., -10.),
                    V(13., -15.),
                    V(14., 3.),
                    V(12., 8.),
                    V(6., 11.),
                    V(-6., 11.),
                    V(-12., 8.),
                ]
                .map(|q| q + z);
                self.edge(&face, 0x241933, 3.2);
                self.path(&face, true, 1.45, c, 1.);
                for i in [-1., 1.] {
                    self.poly(
                        &[
                            z + V(i * 11., -12.),
                            z + V(i * 11., -6.),
                            z + V(i * 7., -9.),
                        ],
                        0xff94be,
                        1.,
                    );
                    let eye = z + V(i * 5.7, 0.);
                    if age < 0.21 {
                        self.path(
                            &[eye + V(-2.6, 1.), eye + V(0., -1.6), eye + V(2.6, 1.)],
                            false,
                            1.6,
                            0xffdc78,
                            1.,
                        );
                    } else {
                        self.disk(eye, 3.1, 0xffdb76, 1.);
                        let pupil = eye + u * speed;
                        self.line(pupil - V(0., 1.2), pupil + V(0., 1.2), 2., INK, 1.);
                        self.disk(pupil - V(0.9, 1.), 0.7, WHITE, 1.);
                    }
                    for j in [-1., 1.] {
                        self.line(z + V(10. * i, 4.), z + V(18. * i, 4. + j * 2.), 1., c, 0.92);
                    }
                }
                self.poly(
                    &[z + V(-2., 3.), z + V(2., 3.), z + V(0., 5.)],
                    0xffb5c5,
                    1.,
                );
                let paw = z + V(-10. - 4. * wave, 11. - 18. * wave);
                self.disk(paw, 5.9, c, 1.);
                self.disk(paw, 4.7, INK, 1.);
                self.disk(paw + V(0., 1.2), 1.85, 0xff9ec2, 1.);
                for i in [-1., 0., 1.] {
                    self.disk(paw + V(i * 2.44, -1.7), 1., 0xff9ec2, 1.);
                }
                if fall > 0. {
                    for i in 0..3 {
                        self.star(
                            V::angle(3.4 + i as f32 * 0.82) * (12. + expand * 10.),
                            4. * fall,
                            0xffd989,
                            fall,
                        );
                    }
                }
            }
            Koi => {
                let sway = if self.bgra { 0.0045 } else { 0. };
                let bend = |x: f32| u.local(-x, (t * 12. - x * 0.15).sin() * x * x * sway);
                let tail = (bend(27.) - bend(24.)).unit();
                for i in [-1., 1.] {
                    let tip = bend(27.) + tail.local(14., i * 9.);
                    self.edge(
                        &[bend(25.), tip, bend(27.) + tail.local(11., i * 2.)],
                        0xffd3aa,
                        1.6,
                    );
                    self.line(bend(27.), tip, 1.4, c, 0.96);
                    let fin = bend(13.) + u.local(-7. + (t * 11.).sin() * 2., 11. * i);
                    self.edge(&[bend(8.), fin, bend(18.)], 0xffd4bd, 1.25);
                    if life > 0. {
                        let wake: [V; 9] = std::array::from_fn(|j| {
                            let q = j as f32 / 8.;
                            fin + u.local(-15. * q, i * (3.8 * (q * PI).sin() + 1.4 * q))
                        });
                        self.path(&wake, false, width, 0x88e2ef, speed * 0.78);
                    }
                }
                let body: [V; 42] = std::array::from_fn(|j| {
                    let x = if j < 21 { j } else { 41 - j } as f32 * 1.45;
                    bend(x)
                        + u.perp()
                            * ((PI * x / 31.).sin().max(0.).sqrt()
                                * (9.6 - x * 0.25)
                                * if j < 21 { 1. } else { -1. })
                });
                self.edge(&body, 0xfff4df, 2.);
                for (x, y, r) in [
                    (6., 0., 4.3),
                    (13., 2., 3.55),
                    (18., -1., 3.1),
                    (22., 0., 2.2),
                    (25., 0., 1.8),
                ] {
                    self.disk(bend(x) + u.perp() * y, r, c, 1.);
                }
                for i in [-1., 1.] {
                    let eye = bend(6.) + u.perp() * (5. * i);
                    self.disk(eye, 1.57, INK, 1.);
                    self.disk(eye + u * 0.5, 0.57, WHITE, 1.);
                }
                if fall > 0. {
                    for delay in [0., 0.18] {
                        if phase > delay {
                            self.ring(O, (phase - delay) * 46., 0x80eaff, fall, 1.45);
                        }
                    }
                }
            }
            Slime => {
                let spring = (PI * phase).sin().max(0.);
                let mut drop = |z: V, r: f32, a: f32| {
                    if z.len() > 11. {
                        self.disk(z, r + 0.8, INK, a * 0.75);
                        self.disk(z, r, c, a);
                        self.disk(z - V(r * 0.31, r * 0.31), r * 0.31, WHITE, a * 0.95);
                    }
                };
                for i in 0..8 {
                    let z = V::angle(i as f32 * PI / 4. + 0.26)
                        * ((28. + (i % 4) as f32 * 4.) * spring);
                    drop(z, 2. + (i % 3) as f32, 1.);
                }
                for (pos, fade, _) in m.marks(life, scale, 20.) {
                    drop(pos, 1.5 + 3. * fade, fade.sqrt());
                }
                let outline: [V; 46] = std::array::from_fn(|i| {
                    let a = TAU * i as f32 / 46.;
                    let e = V::angle(a);
                    let dot = (e.0 * v.0 + e.1 * v.1) / v.len().max(1.);
                    e * ((13. - 4. * spring) * (1. + 0.083 * (4. * a + TAU * t).sin()))
                        + v.limit(26.) * dot.max(0.).powi(4)
                });
                self.edge(&outline, c, 2.2);
                self.path(
                    &outline[26..32]
                        .iter()
                        .map(|z| *z * 0.76)
                        .collect::<Vec<_>>(),
                    false,
                    2.55,
                    WHITE,
                    0.95,
                );
            }
            Dart => {
                let d = V::angle(-2.28);
                for i in [-1., 1.] {
                    // Both fins share a fixed nose and one transform. The click flexes
                    // the inner edges, never the attachment points of either wake.
                    let a = O;
                    let b = d.local(-26., i * 11.5);
                    let h = d.local(-18., i * (3.4 - push * 3.2));
                    let mut prev = b;
                    for (_, pos, fade) in m.trail(life, scale) {
                        let end = pos + b;
                        if (prev - end).len() > 0.1 {
                            self.line(
                                prev,
                                end,
                                width * 1.35,
                                if i > 0. { c } else { 0x9caaff },
                                fade * 0.9,
                            );
                        }
                        prev = end;
                    }
                    self.edge(&[a, b, h], if i > 0. { c } else { 0x9caaff }, 2.);
                    self.line(a, b, 1., WHITE, 1.);
                    if fall > 0. {
                        let z = d.local(25., 13. * i) * expand;
                        self.path(
                            &[z - d * 8., z, z - d.perp() * (8. * i)],
                            false,
                            1.5,
                            c,
                            fall,
                        );
                    }
                }
            }
            Nova => {
                let mut last = O;
                for (pos, fade, id) in m.marks(life, scale, 14.) {
                    self.line(last, pos, width, c, 0.72 * fade);
                    self.glow(pos, 6., c, 0.25 * fade);
                    if id % 3 == 1 {
                        self.star(pos, 3.7, c, fade)
                    } else {
                        self.disk(pos, 1.27, WHITE, 0.91 * fade)
                    }
                    last = pos;
                }
                self.glow(O, 22., c, 0.32);
                if fall > 0. {
                    self.star(O, 14. + wave * 15., c, fall);
                    for i in 0..8 {
                        let dir = V::angle(TAU * i as f32 / 8. + 0.39);
                        let z = dir * ((27. + (i % 2) as f32 * 12.) * expand);
                        self.star(z, 4.8 * fall, WHITE, fall);
                        self.line(z * 0.55, z, 1.35, c, fall);
                    }
                }
            }
        }
    }
}
impl Brush<'_> {
    fn burst(&mut self, click: Click, age: f32) {
        let t = (age / 0.4).min(1.);
        if t >= 1. {
            return;
        }
        let a = 1. - t * t;
        let r = 1. - (1. - t).powi(3);
        let c = self.accent;
        match click {
            Click::Flash => {
                let f = (1. - t).powi(2);
                self.glow(O, 15. + 6. * r, c, f * 0.57);
                for i in 0..6 {
                    let u = V::angle(i as f32 * TAU / 6. + 0.26);
                    self.line(u * (4. + 12. * r), u * (10. + 10. * r), 1.85, c, f);
                    self.line(u * (4. + 12. * r), u * (8. + 10. * r), 0.94, WHITE, f);
                }
            }
            Click::Ripple => self.ring(O, 4. + 32. * r, c, a, 1.3 + a),
            Click::Sparks => {
                for i in 0..9 {
                    let u = V::angle(i as f32 * TAU / 9. + 0.3 * t);
                    let z = u * (5. + (23. + (i % 3) as f32 * 6.) * r);
                    self.star(z, 4.2 * a, if i % 2 == 0 { c } else { WHITE }, a);
                    self.glow(z, 7., c, 0.44 * a);
                }
            }
            _ => {}
        }
    }
}

// The glove and its cuff particles use a 36-unit design grid.
const PIXEL_HEIGHT: f32 = 36.;
fn base_scale(k: Kind, size: f32, density: f32) -> f32 {
    let base = match k {
        Koi => 0.65,
        Dart => 0.855,
        Salem => 0.72,
        Glider => 0.80,
        Pixel => return (size.clamp(12., 26.) * density).round() / PIXEL_HEIGHT,
        Focus => 0.82,
        _ => 0.94,
    };
    density
        * base
        * if size < 17. {
            0.68 + (size - 12.) * 0.055
        } else {
            0.955 + (size - 17.) * 0.012
        }
}
pub fn native(pix: PixmapMut<'_>, k: Kind, s: &Settings) {
    let n = pix.width();
    let (x, y) = k.hot(n);
    let mut b = Brush {
        pix,
        origin: V(x as f32, y as f32),
        scale: base_scale(k, s.pointer_size as f32, n as f32 / 32.),
        bgra: false,
        accent: s.accent as u32 & 0xffffff,
    };
    if k.moving_body() {
        b.body(k, &Motion::default(), 0., 10., 0., 1.);
    }
    b.head(k);
}
impl Motion {
    pub fn render(&self, pix: PixmapMut<'_>, cfg: crate::overlay::Config, arrow: bool) {
        let midpoint = pix.width() as f32 / 2.;
        let mut b = Brush {
            pix,
            origin: V(midpoint, midpoint),
            scale: cfg.size / 17.,
            bgra: true,
            accent: u32::from_be_bytes([0, cfg.rgb[0], cfg.rgb[1], cfg.rgb[2]]),
        };
        let age = self.age() * 400. / cfg.click_ms as f32;
        if let Some(k) = cfg.kind.filter(|_| arrow) {
            let t = self
                .history
                .back()
                .map(|s| (s.time * 0.001) as f32)
                .unwrap_or_default();
            if !k.moving_body() {
                b.scale = base_scale(k, cfg.size, 1.);
            }
            b.body(
                k,
                self,
                t,
                if cfg.reaction == Click::Original {
                    age
                } else {
                    10.
                },
                cfg.life,
                (cfg.width / 2.4).sqrt(),
            );
            // Commit the tip, silhouette, reaction and trail in one layered-window frame.
            b.head(k);
        }
        let click = if cfg.kind.is_some() && !arrow && cfg.reaction == Click::Original {
            Click::Flash
        } else {
            cfg.reaction
        };
        if cfg.still && click == Click::Original && age < 0.4 {
            let wave = (PI * age / 0.4).sin();
            b.ring(O, 13.8 + cfg.strength * wave, b.accent, wave, cfg.width);
        } else {
            b.burst(click, age);
        }
    }
    pub fn bursting(&self, cfg: crate::overlay::Config) -> bool {
        self.age() < cfg.click_ms as f32 / 1000.
            && matches!(
                cfg.reaction,
                Click::Flash | Click::Ripple | Click::Sparks | Click::Original
            )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{art, overlay::Config};
    fn settings(kind: Kind) -> Settings {
        Settings {
            scheme: kind.name().into(),
            pack_name: kind.name().into(),
            accent: (kind.accent() | 0xff000000) as i32,
            ..Default::default()
        }
    }
    #[test]
    fn legacy_defaults_and_per_scheme_reactions() {
        let mut s: Settings =
            serde_json::from_str(r#"{"Scheme":"ORBIT","ClickPulse":false}"#).unwrap();
        assert_eq!(s.reaction(), Click::Off);
        s.scheme = "PIXEL".into();
        assert_eq!(s.reaction(), Click::Flash);
        s.clicks.insert(s.scheme.clone(), Click::Sparks);
        s.scheme = "NOVA".into();
        assert_eq!(s.reaction(), Click::Original);
        s.clicks.insert(s.scheme.clone(), Click::Ripple);
        let mut copy: Settings = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
        assert_eq!(copy.reaction(), Click::Ripple);
        copy.scheme = "PIXEL".into();
        assert_eq!(copy.reaction(), Click::Sparks);
        copy.trail_enabled = false;
        assert_eq!(copy.signature(), None);
        assert_eq!(copy.reaction(), Click::Off);
    }
    fn pixel_height(p: &tiny_skia::Pixmap) -> u32 {
        p.pixels()
            .chunks_exact(p.width() as usize)
            .filter(|row| row.iter().any(|pixel| pixel.alpha() >= 128))
            .count() as u32
    }
    #[test]
    fn pixel_small_sizes_preserve_the_original_glove_and_cuff() {
        // At 18 px every design cell is a full pixel. Reducing the glove should
        // preserve the proportions of the opaque outline, light fill and cuff.
        let mut s = settings(Pixel);
        let channels = |p: &tiny_skia::Pixmap| {
            let mut total = [0f64; 4];
            for px in p.data().as_chunks::<4>().0 {
                for (n, v) in total.iter_mut().zip(px) {
                    *n += f64::from(*v);
                }
            }
            total
        };
        s.pointer_size = 18;
        let reference = channels(&art::draw("Arrow", 32, &s, 0.));
        for size in 12..=26 {
            s.pointer_size = size;
            let p = art::draw("Arrow", 32, &s, 0.);
            let ratio = (f64::from(size) / 18.).powi(2);
            for (base, scaled) in reference.into_iter().zip(channels(&p)) {
                assert!(
                    (base * ratio - scaled).abs() < 0.5 * f64::from(size * size),
                    "changed design at {size}px"
                );
            }
            let overlay = render_frame(&Motion::default(), &s);
            let (hx, hy) = Pixel.hot(32);
            for y in 0..32 {
                for x in 0..32 {
                    let a = p.pixel(x, y).unwrap();
                    let b = overlay
                        .pixel(320 + x - u32::from(hx), 320 + y - u32::from(hy))
                        .unwrap();
                    assert_eq!(
                        [a.red(), a.green(), a.blue(), a.alpha()],
                        [b.blue(), b.green(), b.red(), b.alpha()],
                        "overlay at {size}px"
                    );
                }
            }
        }
    }

    #[test]
    fn pixel_slider_matches_glove_height_in_every_mode() {
        let mut s = settings(Pixel);
        for size in 12..=26 {
            s.pointer_size = size;
            for n in [32, 48, 64] {
                let p = art::draw("Arrow", n, &s, 0.);
                let (x, y) = art::hot("Arrow", n, &s);
                assert_eq!(
                    pixel_height(&p),
                    (size * n + 16) / 32,
                    "native {size}px at {n}"
                );
                assert_eq!(p.pixel(x.into(), y.into()).unwrap().alpha(), 255);
                assert!(p.pixel(x.into(), y as u32 - 1).unwrap().alpha() == 0);
            }
            for hidden in [false, true] {
                if hidden {
                    s.select_no_trail()
                } else {
                    s.no_trail.clear()
                }
                let p = render_frame(&Motion::default(), &s);
                assert_eq!(pixel_height(&p), size, "overlay {size}px, hidden={hidden}");
                assert_eq!(p.pixel(320, 320).unwrap().alpha(), 255);
                assert_eq!(p.pixel(320, 319).unwrap().alpha(), 0);
            }
        }
    }

    #[test]
    fn every_arrow_has_a_visible_hotspot_and_fits_in_cur() {
        for k in STYLES {
            let mut s = settings(k);
            for size in [12, 17, 26] {
                s.pointer_size = size;
                for n in [32, 48, 64] {
                    let p = art::draw("Arrow", n, &s, 0.);
                    let (x, y) = k.hot(n);
                    let a = p.pixel(x.into(), y.into()).unwrap().alpha();
                    assert!(a > 0, "{k:?} n={n} size={size} transparent hotspot");
                    let border = (0..n)
                        .filter(|i| {
                            [(*i, 0), (*i, n - 1), (0, *i), (n - 1, *i)]
                                .iter()
                                .any(|&(x, y)| p.pixel(x, y).unwrap().alpha() > 180)
                        })
                        .count();
                    assert!(
                        border < 3,
                        "{k:?} n={n} size={size} clipped border {border}"
                    );
                }
            }
        }
    }
    #[test]
    fn every_signature_has_four_distinct_reactions_and_off() {
        let mut m = Motion::default();
        for i in 0..60 {
            m.step(i as f32 * 2., 1., i as f64 * 8., u8::from(i >= 47));
        }
        let mut frames = std::collections::HashSet::new();
        for k in STYLES {
            let mut s = settings(k);
            for choice in [
                Click::Off,
                Click::Original,
                Click::Flash,
                Click::Ripple,
                Click::Sparks,
            ] {
                s.clicks.insert(s.scheme.clone(), choice);
                let mut p = tiny_skia::Pixmap::new(352, 352).unwrap();
                let c = Config::from(&s, true);
                assert_eq!(m.bursting(c), choice != Click::Off);
                m.render(p.as_mut(), c, true);
                assert!(p.data().iter().any(|b| *b != 0), "{k:?} {choice:?}");
                assert!(
                    frames.insert(p.take()),
                    "duplicated animation {k:?} {choice:?}"
                );
            }
        }
    }
    #[test]
    fn disabled_450_pointers_can_enable_clicks_without_restarting_trails() {
        for name in ["DART", "PIXEL", "ION", "ORBIT", "SYSTEM", "INK"] {
            let mut s = Settings {
                scheme: name.into(),
                trail_enabled: false,
                ..Default::default()
            };
            assert_eq!(s.reaction(), Click::Off);
            s.select_click(Click::Ripple);
            let restored: Settings =
                serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
            let cfg = Config::from(&restored, true);
            assert!(cfg.enabled && !cfg.orbit && cfg.life == 0.);
            assert_eq!(cfg.reaction, Click::Ripple);
            s.select_click(Click::Off);
            assert_eq!(s.reaction(), Click::Off);
        }
    }
    #[test]
    fn orbit_keeps_its_pulse_without_a_permanent_ring() {
        let mut s = Settings {
            scheme: "ORBIT".into(),
            ..Default::default()
        };
        s.select_no_trail();
        let c = Config::from(&s, true);
        assert!(c.still && !c.orbit && c.reaction == Click::Original);
        let mut m = Motion::default();
        m.step(0., 0., 0., 0);
        assert!(render_frame(&m, &s).data().iter().all(|v| *v == 0));
        m.step(0., 0., 8., 1);
        m.step(0., 0., 88., 1);
        assert!(render_frame(&m, &s).data().iter().any(|v| *v != 0));
    }
    fn render_frame(m: &Motion, s: &Settings) -> tiny_skia::Pixmap {
        let mut p = tiny_skia::Pixmap::new(640, 640).unwrap();
        m.render(p.as_mut(), Config::from(s, true), true);
        p
    }

    #[test]
    fn dart_turn_keeps_both_wakes_on_the_vertical_leg() {
        let mut m = Motion::default();
        let mut s = settings(Dart);
        s.trail_milliseconds = 330;
        let mut t = 0.;
        // Negative desktop coordinates on a secondary display. Move down, then left.
        for i in 0..=12 {
            m.step(-640., -400. + i as f32 * 15., t, 0);
            t += 8.;
        }
        let before = render_frame(&m, &s);
        for i in 1..=9 {
            m.step(-640. - i as f32 * 16., -220., t, 0);
            t += 8.;
        }
        let after = render_frame(&m, &s);
        for row in [200, 235, 268] {
            let peaks = |p: &tiny_skia::Pixmap, dx: u32| {
                (0..40)
                    .filter(|x| p.pixel(320 + dx + x, row).unwrap().alpha() > 25)
                    .collect::<Vec<_>>()
            };
            let a = peaks(&before, 0);
            let b = peaks(&after, 144);
            assert!(a.len() >= 2 && a.last().unwrap() - a[0] > 12, "{a:?}");
            for x in a {
                assert!(
                    b.iter().any(|q| q.abs_diff(x) <= 1),
                    "wake slid at {x},{row} {b:?}"
                );
            }
            assert!(peaks(&after, 0).is_empty(), "old path followed the pointer");
        }
    }
    #[test]
    fn no_trail_keeps_the_tip_and_all_reactions() {
        for k in STYLES {
            let mut s = settings(k);
            s.no_trail.insert(s.scheme.clone());
            let mut m = Motion::default();
            for i in 0..=18 {
                m.step(i as f32 * 10., 0., i as f64 * 8., 0);
            }
            let p = render_frame(&m, &s);
            assert!(
                p.pixel(320, 320).unwrap().alpha() > 0,
                "missing hotspot {k:?}"
            );
            assert!(
                p.pixels()
                    .iter()
                    .enumerate()
                    .all(|(i, c)| c.alpha() == 0 || (i % 640).abs_diff(320) < 65),
                "trail {k:?}"
            );
            let mut clicked = m;
            clicked.step(180., 0., 152., 1);
            clicked.step(180., 0., 224., 1);
            s.clicks.insert(s.scheme.clone(), Click::Off);
            let quiet = render_frame(&clicked, &s);
            for choice in [Click::Original, Click::Flash, Click::Ripple, Click::Sparks] {
                s.clicks.insert(s.scheme.clone(), choice);
                assert_ne!(Config::from(&s, true).reaction, Click::Off);
                assert!(
                    quiet.data() != render_frame(&clicked, &s).data(),
                    "{k:?} {choice:?}"
                );
            }
        }
    }
    #[test]
    fn desktop_marks_survive_a_right_angle_turn() {
        let mut m = Motion::default();
        for i in 0..=10 {
            m.step(300., 10. + i as f32 * 14., i as f64 * 8., 0);
        }
        let points = |m: &Motion| {
            let origin = m.history.back().unwrap().pos;
            m.marks(240., 0.9, 8.)
                .map(|(p, _, id)| (id, origin + p * 0.9))
                .collect::<Vec<_>>()
        };
        let vertical = points(&m);
        assert!(vertical.len() > 12);
        m.step(200., 150., 88., 0);
        let turn = points(&m);
        for (i, p) in vertical {
            assert!(turn.iter().any(|&(j, q)| i == j && (p - q).len() < 0.01));
        }
    }
    #[test]
    fn held_button_does_not_repeat_and_teleports_clear_history() {
        let mut m = Motion::default();
        let c = Config::from(&settings(Nova), true);
        m.step(0., 0., 0., 0);
        m.step(1., 1., 8., 1);
        assert!(m.bursting(c));
        for n in 2..70 {
            m.step(1., 1., n as f64 * 8., 1);
        }
        assert!(!m.bursting(c));
        m.step(1., 1., 560., 3);
        assert!(m.bursting(c));
        m.step(1200., 500., 568., 0);
        assert!(!m.bursting(c));
        assert_eq!(m.lag(200.).len(), 0.);
    }
}
