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
    pub fn reaction(&self) -> Click {
        if !self.trail_enabled {
            return Click::Off;
        }
        let default = match self.signature() {
            Some(Pixel) => Click::Flash,
            Some(_) => Click::Original,
            None if self.orbit() && self.click_pulse => Click::Original,
            None => Click::Off,
        };
        let click = self.clicks.get(&self.scheme).copied().unwrap_or(default);
        if click == Click::Original && self.signature().is_none() && !self.orbit() {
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
            Pixel => {
                let rows = [
                    "....##........",
                    "...#ww#.......",
                    "...#wc#.......",
                    "...#wc#.......",
                    "...#wc###.....",
                    "...#wc#ww##...",
                    "...#wc#ww#w##.",
                    ".###wc#ww#w#w#",
                    "#ww#wwwwwwwww#",
                    "#cwwwwwwwwwwc#",
                    ".#cwwwwwwwwwc#",
                    "..#cwwwwwwwcc#",
                    "..#cwwwwwwccs#",
                    "...#cccccccs#.",
                    "....########..",
                    "....#cccccc#..",
                    "....#ssssss#..",
                    "....########..",
                ];
                for (j, row) in rows.iter().enumerate() {
                    for (i, b) in row.bytes().enumerate() {
                        let col = match b {
                            b'#' => INK,
                            b'w' => 0xfffdef,
                            b'c' => c,
                            b's' => 0xff852c,
                            _ => continue,
                        };
                        self.square(V((i as f32 - 4.5) * 2., j as f32 * 2. + 1.), 1.08, col, 1.);
                    }
                }
            }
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
            _ => {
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
            if dt > 110. || v.len() > 160. || dt < 0. {
                *self = Self::default()
            } else if v.len() > 0.45 {
                let target = v.1.atan2(v.0);
                let angle = self.direction.unwrap_or(target);
                let delta = target - angle;
                self.direction =
                    Some(angle + delta.sin().atan2(delta.cos()) * (1. - (-dt as f32 / 32.).exp()));
            }
        }
        if self.last_buttons.is_some_and(|b| buttons & !b != 0) {
            self.click_time = Some(t)
        }
        self.last_buttons = Some(buttons);
        while self.history.len() >= 64 || self.history.front().is_some_and(|s| t - s.time > 440.) {
            self.history.pop_front();
        }
        self.history.push_back(Sample { pos, time: t });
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
        let past = |a: f32| (m.lag(a * life * 1.65) * (1. / scale)).limit(92. * a);
        match k {
            Prism => {
                for i in [-1., 1.] {
                    let z = v.limit(23.) * 0.9
                        + v.perp().limit(14.) * (i * 0.42)
                        + V(i * (1.55 + push * 4.), 0.);
                    let pts = [z, z + V(5., 25.), z + V(11., 14.7), z + V(23., 14.)];
                    let col = if i < 0. { 0xff517e } else { c };
                    self.poly(&pts, col, 0.12 + speed * 0.15);
                    self.path(&pts, true, width, col, 0.78);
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
                let center = v.limit(18.) * 0.37;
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
                    for j in 1..=34 {
                        let a = j as f32 / 34.;
                        let angle = t * TAU * 1.65 - a * 6.2;
                        let z = past(a)
                            + V(10., 17.) * (a * (1. - speed) * 0.93)
                            + V(0.52, -0.9)
                                * (i * angle.sin() * (7. + speed * 4.) * (a * 5.).min(1.));
                        let w = (1. - a).powf(0.65) * (4.7 + 1.4 * i * angle.cos()) * width;
                        self.line(prev, z, w.max(0.4), col, 0.95);
                        self.line(prev, z, (w * 0.26).max(0.5), WHITE, 0.5);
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
                let b = u.local(-19., roll.sin() * 3.);
                let bank = roll.cos();
                for j in 0..10 {
                    let s = j as f32 / 10.;
                    let x = past(s) + u * (-27.);
                    let y = past(s + 0.055) + u * (-27.);
                    if (x - y).len() > 0.8 {
                        self.line(x, y, 1.5 * width, c, 1. - s);
                    }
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
                for i in 0..15 {
                    let n = i as f32;
                    let a = (t * 1.5 + n * 0.618).fract();
                    let z = past(a * 0.9) + V(10. * (n * 21.).sin(), 9. + 10. * n.cos());
                    if z.len() > 13. {
                        self.square(
                            z,
                            1.75 * width,
                            if i % 3 == 0 { WHITE } else { c },
                            (1. - a) * speed,
                        );
                    }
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
                let z = V(16., 17.) + v.limit(16.) * 0.23;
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
                    self.line(fin, fin + u.local(-13., i * 4.), width, 0x88e2ef, speed);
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
                for i in 0..11 {
                    let z = if i < 8 {
                        V::angle(i as f32 * PI / 4. + 0.26) * ((28. + (i % 4) as f32 * 4.) * spring)
                    } else {
                        past(0.98 - (i - 8) as f32 * 0.22)
                    };
                    if z.len() > 11. {
                        let r = 2. + (i % 3) as f32;
                        self.disk(z, r + 0.8, INK, 0.75);
                        self.disk(z, r, c, 1.);
                        self.disk(z - V(r * 0.31, r * 0.31), r * 0.31, WHITE, 0.95);
                    }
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
                    let split = 2.35 + 3.45 * speed - push * 2.35;
                    let a = d.local(0., i * split);
                    let b = d.local(-26., i * (9. + split));
                    let h = d.local(-18., i * (1. + split));
                    for j in 0..16 {
                        let q = j as f32 / 16.;
                        let x = past(q) + b;
                        let y = past(q + 0.0625) + b;
                        if (x - y).len() > 0.2 {
                            self.line(x, y, width, c, (1. - q) * 0.84);
                        }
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
                for i in 1..=10 {
                    let n = i as f32;
                    let pt = past(n * 0.1)
                        + V::angle(t * PI + n * 0.91) * (10. + n * 0.93) * (1. - speed * 0.51);
                    self.line(last, pt, width, c, 0.61);
                    self.glow(pt, 6., c, 0.25);
                    if i % 3 == 1 {
                        self.star(pt, 3.7, c, 1.)
                    } else {
                        self.disk(pt, 1.27, WHITE, 0.91)
                    }
                    last = pt;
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

fn base_scale(k: Kind, size: f32) -> f32 {
    let base = match k {
        Koi => 0.65,
        Dart => 0.855,
        Salem => 0.72,
        Glider => 0.80,
        Pixel => 0.77,
        Focus => 0.82,
        _ => 0.94,
    };
    base * if size < 17. {
        0.68 + (size - 12.) * 0.055
    } else {
        0.955 + (size - 17.) * 0.012
    }
}
pub fn native(pix: PixmapMut<'_>, k: Kind, s: &Settings) {
    let n = pix.width();
    let (x, y) = k.hot(n);
    let size = base_scale(k, s.pointer_size as f32);
    let mut b = Brush {
        pix,
        origin: V(x as f32, y as f32),
        scale: n as f32 / 32. * size,
        bgra: false,
        accent: s.accent as u32 & 0xffffff,
    };
    if k.moving_body() {
        b.body(k, &Motion::default(), 0., 10., 170., 1.);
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
                b.scale = base_scale(k, cfg.size);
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
        }
        let click = if cfg.kind.is_some() && !arrow && cfg.reaction == Click::Original {
            Click::Flash
        } else {
            cfg.reaction
        };
        b.burst(click, age);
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
