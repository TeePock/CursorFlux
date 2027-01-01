mod animation;
pub(super) use animation::LIMIT;
use animation::Track;
pub(super) const PREVIEW_AREA: R = R(855, 150, 214, 216);
use super::*;
use std::path::Path;
use tiny_skia::{Pixmap, PremultipliedColorU8 as Pixel};
pub(super) const OPEN: R = R(646, 319, 146, 34);
const BOARD: R = R(294, 163, 512, 512);
const N: i32 = 64;
type Pt = (i32, i32);
const CLEAR: Pixel = Pixel::TRANSPARENT;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Tool {
    Pen,
    Erase,
    Fill,
    Sample,
    Move,
    Hot,
    Line,
    BoxShape,
    Oval,
}
use Tool::*;
const TOOLS: [Tool; 6] = [Pen, Erase, Fill, Sample, Move, Hot];
#[derive(Clone)]
struct Frame {
    img: Pixmap,
    hot: Pt,
}
fn blank() -> Pixmap {
    Pixmap::new(64, 64).unwrap()
}
fn cells(p: Pt) -> usize {
    (p.1 * 64 + p.0) as usize
}
fn inside((x, y): Pt) -> bool {
    (0..N).contains(&x) && (0..N).contains(&y)
}
fn pixel(x: i32, y: i32) -> Option<Pt> {
    BOARD
        .hit(x, y)
        .then_some(((x - BOARD.0) / 8, (y - BOARD.1) / 8))
}

// Integrate premultiplied colors over the target cell to avoid dark transparent edges.
fn resize(src: &Pixmap, w: u32, h: u32) -> Pixmap {
    let (sw, sh) = (src.width(), src.height());
    if (w, h) == (sw, sh) {
        return src.clone();
    }
    let mut out = Pixmap::new(w, h).unwrap();
    for y in 0..h {
        for x in 0..w {
            let dst = &mut out.pixels_mut()[(y * w + x) as usize];
            if w >= sw && h >= sh {
                *dst = src.pixel(x * sw / w, y * sh / h).unwrap();
                continue;
            }
            let mut sums = [0u64; 4];
            let (x0, x1, y0, y1) = (x * sw, (x + 1) * sw, y * sh, (y + 1) * sh);
            for j in y0 / h..y1.div_ceil(h) {
                for i in x0 / w..x1.div_ceil(w) {
                    let a = (x1.min((i + 1) * w) - x0.max(i * w))
                        * (y1.min((j + 1) * h) - y0.max(j * h));
                    let pos = ((j * sw + i) * 4) as usize;
                    for (s, &v) in sums.iter_mut().zip(&src.data()[pos..pos + 4]) {
                        *s += v as u64 * a as u64
                    }
                }
            }
            let area = u64::from(sw) * u64::from(sh);
            let [r, g, b, a] = sums.map(|v| ((v + area / 2) / area) as u8);
            *dst = Pixel::from_rgba(r, g, b, a).unwrap();
        }
    }
    out
}
fn fit(src: &Pixmap) -> Frame {
    let m = src.width().max(src.height());
    let dim = |n: u32| ((n * 64 + m / 2) / m).max(1);
    let (w, h) = (dim(src.width()), dim(src.height()));
    let small = resize(src, w, h);
    let mut img = blank();
    let (x, y) = ((64 - w) / 2, (64 - h) / 2);
    for j in 0..h {
        let i = ((y + j) * 64 + x) as usize;
        img.pixels_mut()[i..i + w as usize]
            .copy_from_slice(&small.pixels()[(j * w) as usize..((j + 1) * w) as usize]);
    }
    let hot = img
        .pixels()
        .iter()
        .position(|v| v.alpha() > 100)
        .map_or((32, 32), |i| (i as i32 % 64, i as i32 / 64));
    Frame { img, hot }
}
fn read_png(path: &Path) -> Res<Frame> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(32 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 32 * 1024 * 1024
        || bytes.len() < 33
        || &bytes[..8] != b"\x89PNG\r\n\x1a\n"
        || &bytes[12..16] != b"IHDR"
    {
        return Err("PNG".into());
    }
    let dim = |i| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
    let (w, h) = (dim(16), dim(20));
    if w == 0 || h == 0 || w > 32768 || h > 32768 || w * h > 25_000_000 {
        return Err("Dimensions".into());
    }
    Ok(fit(&Pixmap::decode_png(&bytes)?))
}
impl Frame {
    fn cur(&self) -> Vec<u8> {
        art::encode_cursor(
            |n| resize(&self.img, n, n),
            |n| {
                (
                    (self.hot.0 as u32 * n / 64) as u16,
                    (self.hot.1 as u32 * n / 64) as u16,
                )
            },
        )
    }
    fn map(&self, f: impl Fn(Pt) -> Pt) -> Frame {
        let mut img = blank();
        for y in 0..64 {
            for x in 0..64 {
                let p = f((x, y));
                if inside(p) {
                    img.pixels_mut()[cells(p)] = self.img.pixels()[cells((x, y))];
                }
            }
        }
        let (x, y) = f(self.hot);
        Frame {
            img,
            hot: (x.clamp(0, 63), y.clamp(0, 63)),
        }
    }
    fn fill(&mut self, p: Pt, color: Pixel) {
        let data = self.img.pixels_mut();
        let old = data[cells(p)];
        if old == color {
            return;
        }
        let mut todo = vec![p];
        while let Some((x, y)) = todo.pop() {
            if !inside((x, y)) || data[cells((x, y))] != old {
                continue;
            }
            data[cells((x, y))] = color;
            todo.extend([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]);
        }
    }
}
pub(super) struct Editor {
    frame: Frame,
    pending: Option<animation::Import>,
    track: Track,
    playing: bool,
    preview: usize,
    epoch: Instant,
    undo: Vec<(Frame, Track)>,
    redo: Vec<(Frame, Track)>,
    stroke: Option<(Pt, Tool)>,
    tool: Tool,
    brush: i32,
    ink: Pixel,
    grid: bool,
    role: usize,
    en: bool,
    hover: Pt,
    message: String,
    confirm: bool,
    focus: Option<usize>,
    scale_base: Option<(Frame, i32)>,
}
impl Editor {
    pub(super) fn example_animation(&mut self, data: &[u8]) {
        let (track, hot) = animation::decode_animation(data).unwrap();
        self.install(track, hot);
    }
    pub(super) fn probe(&self, p: Pt) -> bool {
        self.frame.hot == p && self.frame.img.pixels()[cells(p)] == self.ink
    }
    fn new(frame: Frame, role: usize, en: bool) -> Self {
        Self {
            pending: None,
            track: Track::single(&frame.img),
            playing: false,
            preview: 0,
            epoch: Instant::now(),
            frame,
            undo: vec![],
            redo: vec![],
            stroke: None,
            tool: Pen,
            brush: 1,
            ink: Pixel::from_rgba(72, 224, 208, 255).unwrap(),
            grid: true,
            role,
            en,
            hover: (-1, -1),
            message: String::new(),
            confirm: false,
            focus: None,
            scale_base: None,
        }
    }
    fn t<'a>(&self, ru: &'a str, en: &'a str) -> &'a str {
        if self.en { en } else { ru }
    }
    fn begin(&mut self) {
        self.scale_base = None;
        self.confirm = false;
        self.message.clear();
        if self.undo.len() >= 64 {
            self.undo.remove(0);
        }
        self.undo.push((self.frame.clone(), self.track.clone()));
        while self
            .undo
            .iter()
            .map(|(_, track)| track.len())
            .sum::<usize>()
            > 2048
        {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
    fn history(&mut self, back: bool) {
        self.scale_base = None;
        self.message.clear();
        self.confirm = false;
        let (from, to) = if back {
            (&mut self.undo, &mut self.redo)
        } else {
            (&mut self.redo, &mut self.undo)
        };
        if let Some((frame, track)) = from.pop() {
            to.push((
                std::mem::replace(&mut self.frame, frame),
                std::mem::replace(&mut self.track, track),
            ));
            self.playing = self.track.len() > 1;
            self.reset_preview();
        }
    }
    fn load(&mut self, path: &Path) {
        self.import_images(&[path.to_owned()], false)
    }
    fn scale(&mut self, delta: i32) {
        let (base, last) = self
            .scale_base
            .take()
            .unwrap_or_else(|| (self.frame.clone(), 64));
        let n = (last + delta).clamp(8, 192);
        self.begin();
        let img = resize(&base.img, n as u32, n as u32);
        let shift = (64 - n) / 2;
        let mut out = blank();
        for y in 0..64 {
            for x in 0..64 {
                if x >= shift && y >= shift && x - shift < n && y - shift < n {
                    let px = img.pixel((x - shift) as u32, (y - shift) as u32).unwrap();
                    out.pixels_mut()[cells((x, y))] = px;
                }
            }
        }
        let hot = |v: i32| (shift + v * n / 64).clamp(0, 63);
        self.frame = Frame {
            img: out,
            hot: if self.track.len() > 1 {
                base.hot
            } else {
                (hot(base.hot.0), hot(base.hot.1))
            },
        };
        self.scale_base = Some((base, n));
    }
    fn start(&mut self, p: Pt, tool: Tool) {
        if tool == Sample {
            let px = self.frame.img.pixels()[cells(p)];
            if px.alpha() > 0 {
                self.ink = px;
                self.tool = Pen;
            }
            return;
        }
        self.begin();
        if tool == Fill {
            self.frame.fill(p, self.ink);
            return;
        }
        self.stroke = Some((p, tool));
        self.drag(p);
    }
    fn segment(&mut self, a: Pt, p: Pt, tool: Tool) {
        let steps = (p.0 - a.0).abs().max((p.1 - a.1).abs()).max(1);
        for i in 0..=steps {
            let pos =
                |x: i32, y: i32| x + ((y - x) as f32 * i as f32 / steps as f32).round() as i32;
            let (x, y) = (pos(a.0, p.0), pos(a.1, p.1));
            let r = self.brush / 2;
            for dy in -r..=r {
                for dx in -r..=r {
                    let q = (x + dx, y + dy);
                    if inside(q) && dx * dx + dy * dy <= r * (r + 1) {
                        self.frame.img.pixels_mut()[cells(q)] =
                            if tool == Erase { CLEAR } else { self.ink };
                    }
                }
            }
        }
    }
    fn drag(&mut self, p: Pt) {
        let Some((a, tool)) = self.stroke else { return };
        match tool {
            Hot => self.frame.hot = p,
            Move => {
                self.frame = self
                    .undo
                    .last()
                    .unwrap()
                    .0
                    .map(|(x, y)| (x + p.0 - a.0, y + p.1 - a.1))
            }
            Pen | Erase => {
                self.segment(a, p, tool);
                self.stroke = Some((p, tool));
            }
            Line | BoxShape | Oval => {
                self.frame = self.undo.last().unwrap().0.clone();
                if tool == Line || p.0 == a.0 || p.1 == a.1 {
                    self.segment(a, p, tool);
                } else if tool == BoxShape {
                    let b = (p.0, a.1);
                    let d = (a.0, p.1);
                    for (from, to) in [(a, b), (b, p), (p, d), (d, a)] {
                        self.segment(from, to, tool);
                    }
                } else {
                    let (rx, ry) = ((p.0 - a.0) as f32 / 2., (p.1 - a.1) as f32 / 2.);
                    let point = |i: usize| {
                        let t = std::f32::consts::TAU * i as f32 / 128.;
                        (
                            a.0 + (rx * (1. + t.cos())).round() as i32,
                            a.1 + (ry * (1. + t.sin())).round() as i32,
                        )
                    };
                    for i in 0..128 {
                        self.segment(point(i), point(i + 1), tool);
                    }
                }
            }
            _ => {}
        }
        if tool == Move && self.track.len() > 1 {
            self.frame.hot = self.undo.last().unwrap().0.hot;
        }
    }
}

const ACTIONS: [R; 15] = [
    R(586, 22, 148, 40),
    R(744, 22, 110, 40),
    R(864, 22, 103, 40),
    R(977, 22, 109, 40),
    R(40, 552, 192, 42),
    R(294, 101, 104, 38),
    R(406, 101, 104, 38),
    R(690, 101, 116, 38),
    R(858, 471, 99, 39),
    R(967, 471, 99, 39),
    R(858, 523, 208, 39),
    R(858, 629, 99, 40),
    R(967, 629, 99, 40),
    R(24, 767, 172, 46),
    R(852, 767, 234, 46),
];
fn tool_rect(i: usize) -> R {
    R(40, 145 + 46 * i as i32, 192, 38)
}
fn brush_rect(i: usize) -> R {
    R(40 + i as i32 * 50, 475, 42, 37)
}
fn swatch(i: usize) -> R {
    R(40 + 40 * (i % 5) as i32, 603 + 36 * (i / 5) as i32, 32, 32)
}
const PALETTE: [[u8; 3]; 10] = [
    [255, 255, 255],
    [20, 23, 31],
    [72, 224, 208],
    [92, 162, 255],
    [174, 132, 255],
    [255, 97, 128],
    [255, 145, 72],
    [255, 212, 97],
    [156, 235, 111],
    [254, 141, 215],
];
fn shape(i: usize) -> R {
    R(529 + i as i32 * 49, 101, 43, 38)
}
fn controls() -> impl Iterator<Item = R> {
    ACTIONS
        .into_iter()
        .chain((0..6).map(tool_rect))
        .chain((0..4).map(brush_rect))
        .chain((0..10).map(swatch))
        .chain((0..3).map(shape))
        .chain(animation::BAR)
}
impl Editor {
    pub(super) unsafe fn draw_preview(&self, c: &Canvas) {
        unsafe {
            for (i, bg) in [rgb(238, 242, 248), BG].into_iter().enumerate() {
                let y = 152 + i as i32 * 112;
                c.round(R(858, y, 208, 100), 12, bg, STROKE);
                for (cx, n) in [(887, 32), (946, 48), (1024, 64)] {
                    c.blit(
                        R(cx - n / 2, y + 50 - n / 2, n, n),
                        &resize(self.image(self.preview), n as u32, n as u32),
                    );
                }
            }
        }
    }
    pub(super) unsafe fn draw(&self, c: &Canvas) {
        unsafe {
            let label = |r: R, s: &str| c.text(r, s, 12, MUTED, true, DT_LEFT);
            let btn = |r: R, s: &str, on: bool, primary: bool| {
                c.button(r, s, on, primary, r.hit(self.hover.0, self.hover.1))
            };
            c.text(
                R(25, 13, 328, 52),
                self.t("Редактор курсора", "Cursor editor"),
                27,
                TEXT,
                true,
                DT_LEFT,
            );
            c.text(
                R(354, 20, 210, 41),
                crate::language::label(ROLES[self.role].label, self.en),
                15,
                ACC,
                true,
                DT_LEFT,
            );
            c.line(24, 82, 1086, 82, STROKE, 1);
            for r in [R(24, 100, 224, 584), R(838, 100, 248, 584)] {
                c.round(r, 16, PANEL, STROKE);
            }
            label(R(41, 110, 190, 28), self.t("ИНСТРУМЕНТЫ", "TOOLS"));
            let tools = if self.en {
                ["Brush", "Eraser", "Fill", "Eyedropper", "Move", "Hotspot"]
            } else {
                [
                    "Кисть",
                    "Ластик",
                    "Заливка",
                    "Пипетка",
                    "Перемещение",
                    "Точка клика",
                ]
            };
            for (i, t) in tools.iter().enumerate() {
                btn(tool_rect(i), t, self.tool == TOOLS[i], false);
            }
            label(R(41, 436, 180, 30), self.t("КИСТЬ  /  PX", "BRUSH  /  PX"));
            for i in 0..4 {
                let n = i as i32 * 2 + 1;
                btn(brush_rect(i), &n.to_string(), self.brush == n, false);
            }
            label(R(41, 517, 190, 32), self.t("ЦВЕТ", "COLOR"));
            let col = self.ink.demultiply();
            let (r, g, b) = (col.red(), col.green(), col.blue());
            c.round(ACTIONS[4], 10, TILE, STROKE);
            c.round(R(51, 561, 25, 24), 6, rgb(r, g, b), MUTED);
            c.text(
                R(84, 552, 140, 42),
                &format!("#{r:02X}{g:02X}{b:02X}   …"),
                15,
                TEXT,
                true,
                DT_CENTER,
            );
            for (i, [r, g, b]) in PALETTE.into_iter().enumerate() {
                let a = swatch(i);
                if self.ink == Pixel::from_rgba(r, g, b, 255).unwrap() {
                    c.ellipse(a, SELECT, ACC);
                }
                c.ellipse(R(a.0 + 4, a.1 + 4, 24, 24), rgb(r, g, b), STROKE);
            }
            let names = if self.en {
                [
                    "Open PNG / GIF",
                    "New",
                    "Undo",
                    "Redo",
                    "",
                    "−  Size",
                    "+  Size",
                    "Grid",
                    "Rotate",
                    "Flip",
                    "Center image",
                    "PNG",
                    if self.track.len() > 1 { "ANI" } else { "CUR" },
                    "Back",
                    "Save as new pack",
                ]
            } else {
                [
                    "PNG / GIF…",
                    "Новый",
                    "Отменить",
                    "Повторить",
                    "",
                    "−  Размер",
                    "+  Размер",
                    "Сетка",
                    "Повернуть",
                    "Отразить",
                    "По центру",
                    "PNG",
                    if self.track.len() > 1 { "ANI" } else { "CUR" },
                    "Назад",
                    "Создать набор",
                ]
            };
            for (i, &rect) in ACTIONS.iter().enumerate() {
                if i != 4 {
                    let name = if i == 13 && self.pending.is_some() {
                        self.t("Отмена", "Cancel")
                    } else if i == 13 && self.confirm {
                        self.t("Выйти без записи", "Discard edits")
                    } else {
                        names[i]
                    };
                    btn(
                        rect,
                        name,
                        i == 7 && self.grid || i == 13 && self.confirm,
                        i == 14,
                    );
                }
            }
            for (i, t) in [Line, BoxShape, Oval].iter().enumerate() {
                let r = shape(i);
                let on = self.tool == *t;
                btn(r, "", on, false);
                let k = if on { ACC } else { TEXT };
                match i {
                    0 => c.line(r.0 + 13, 128, r.0 + 30, 111, k, 2),
                    1 => {
                        for (x, y, u, v) in [
                            (13, 113, 30, 113),
                            (30, 113, 30, 127),
                            (30, 127, 13, 127),
                            (13, 127, 13, 113),
                        ] {
                            c.line(r.0 + x, y, r.0 + u, v, k, 2);
                        }
                    }
                    _ => c.ellipse(R(r.0 + 12, 112, 19, 16), if on { SELECT } else { TILE }, k),
                }
            }
            c.round(R(286, 155, 528, 528), 12, TILE, STROKE);
            // Compose transparency before stretching, so the canvas stays crisp at fractional DPI.
            let mut board = self.frame.img.clone();
            for (i, v) in board.pixels_mut().iter_mut().enumerate() {
                let bg = if (i % 64 / 4 + i / 64 / 4) % 2 == 0 {
                    52
                } else {
                    43
                };
                let blend = |ch: u8, b: u32| ch + (b * (255 - v.alpha() as u32) / 255) as u8;
                *v = Pixel::from_rgba(
                    blend(v.red(), bg),
                    blend(v.green(), bg + 7),
                    blend(v.blue(), bg + 17),
                    255,
                )
                .unwrap();
            }
            c.blit(BOARD, &board);
            if self.grid {
                for i in 1..64 {
                    let x = BOARD.0 + 8 * i;
                    let y = BOARD.1 + 8 * i;
                    c.line(x, 163, x, 675, rgb(39, 44, 55), 1);
                    c.line(294, y, 806, y, rgb(39, 44, 55), 1);
                }
            }
            let (hx, hy) = self.frame.hot;
            let (x, y) = (298 + 8 * hx, 167 + 8 * hy);
            for (ink, w) in [(BG, 4), (rgb(255, 199, 76), 2)] {
                c.line(x - 11, y, x - 3, y, ink, w);
                c.line(x + 3, y, x + 11, y, ink, w);
                c.line(x, y - 11, x, y - 3, ink, w);
                c.line(x, y + 3, x, y + 11, ink, w);
            }
            self.draw_track(c);
            c.text(
                R(850, 373, 224, 33),
                &format!("{}   {hx}, {hy}", self.t("Точка клика", "Hotspot")),
                14,
                MUTED,
                false,
                DT_CENTER,
            );
            self.draw_preview(c);
            label(R(858, 112, 210, 28), self.t("ПРЕДПРОСМОТР", "PREVIEW"));
            c.line(858, 414, 1066, 414, STROKE, 1);
            label(R(858, 430, 208, 32), self.t("ИЗОБРАЖЕНИЕ", "IMAGE"));
            label(R(858, 587, 208, 32), self.t("ЭКСПОРТ", "EXPORT"));
            c.line(24, 744, 1086, 744, STROKE, 1);
            let hint = if self.track.len() > 1 && self.hover.1 >= 690 && self.hover.1 < 745 {
                self.t(
                    "← →   кадр     ·     Ctrl + ← →   переместить     ·     Пробел   пауза",
                    "← →   frame     ·     Ctrl + ← →   reorder     ·     Space   pause",
                )
            } else {
                match self.tool {
                    Fill => self.t(
                        "ЛКМ — залить область  ·  ПКМ — убрать однотонный фон",
                        "Left click fills a region  ·  Right click clears a solid background",
                    ),
                    Line | BoxShape | Oval => self.t(
                        "Потяните по холсту, чтобы нарисовать фигуру.",
                        "Drag across the canvas to draw the shape.",
                    ),
                    Hot => self.t(
                        "Нажмите на пиксель, которым хотите попадать в цель.",
                        "Click the pixel that should register a click.",
                    ),
                    Move => self.t(
                        "Перетащите рисунок. За краем холста пиксели обрезаются.",
                        "Drag the image. Pixels outside the canvas are clipped.",
                    ),
                    _ => self.t(
                        "Перетащите GIF или несколько PNG  ·  ПКМ — ластик",
                        "Drop a GIF or multiple PNGs  ·  Right click erases",
                    ),
                }
            };
            c.text(
                R(204, 762, 640, 54),
                if self.message.is_empty() {
                    hint
                } else {
                    &self.message
                },
                14,
                if self.message.is_empty() { MUTED } else { ACC },
                false,
                DT_CENTER,
            );
            if let Some(r) = self.focus.and_then(|i| controls().nth(i)) {
                let brush = CreateSolidBrush(ACC);
                FrameRect(c.dc, &R(r.0 - 2, r.1 - 2, r.2 + 4, r.3 + 4).rect(), brush);
                DeleteObject(brush);
            }
        }
    }
}

unsafe fn file(hwnd: HWND, ext: &str, save: bool) -> Option<Vec<PathBuf>> {
    unsafe {
        let mut buf = [0u16; 32768];
        let filter = if !save && ext == "images" {
            wide("PNG / GIF\0*.png;*.gif\0")
        } else {
            wide(&format!("{}\0*.{}\0", ext.to_uppercase(), ext))
        };
        let extension = wide(ext);
        let mut dlg: OPENFILENAMEW = zeroed();
        dlg.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        dlg.hwndOwner = hwnd;
        dlg.lpstrFilter = filter.as_ptr();
        dlg.lpstrFile = buf.as_mut_ptr();
        dlg.nMaxFile = buf.len() as u32;
        if save {
            dlg.lpstrDefExt = extension.as_ptr();
        }
        dlg.Flags = OFN_PATHMUSTEXIST
            | OFN_NOCHANGEDIR
            | if save {
                OFN_OVERWRITEPROMPT
            } else {
                OFN_FILEMUSTEXIST | OFN_EXPLORER | OFN_ALLOWMULTISELECT
            };
        let ok = if save {
            GetSaveFileNameW(&mut dlg)
        } else {
            GetOpenFileNameW(&mut dlg)
        };
        if ok == 0 {
            return None;
        }
        use std::os::windows::ffi::OsStringExt;
        let mut parts = buf
            .split(|v| *v == 0)
            .take_while(|v| !v.is_empty())
            .map(|v| PathBuf::from(std::ffi::OsString::from_wide(v)));
        let first = parts.next()?;
        let paths = parts.map(|v| first.join(v)).collect::<Vec<_>>();
        Some(if paths.is_empty() { vec![first] } else { paths })
    }
}
enum Action {
    Stay,
    Back,
    Save,
}
impl Editor {
    unsafe fn click(&mut self, hwnd: HWND, x: i32, y: i32, right: bool) -> Res<Action> {
        unsafe {
            if let Some(p) = pixel(x, y) {
                if right && self.tool == Fill {
                    self.begin();
                    self.frame.fill(p, CLEAR);
                    return Ok(Action::Stay);
                }
                self.start(p, if right { Erase } else { self.tool });
                if self.stroke.is_some() {
                    SetCapture(hwnd);
                }
                return Ok(Action::Stay);
            }
            if right {
                return Ok(Action::Stay);
            }
            let Some(i) = controls().position(|r| r.hit(x, y)) else {
                return Ok(Action::Stay);
            };
            if i == 13 {
                if self.undo.is_empty() || self.confirm {
                    return Ok(Action::Back);
                }
                self.confirm = true;
                self.message = self
                    .t(
                        "Нажмите ещё раз, чтобы выйти без сохранения.",
                        "Press again to discard your changes.",
                    )
                    .into();
                return Ok(Action::Stay);
            }
            self.message.clear();
            self.confirm = false;
            let original_hot = self.frame.hot;
            match i {
                0 => {
                    if let Some(paths) = file(hwnd, "images", false) {
                        self.import_images(&paths, false)
                    }
                }
                1 => {
                    self.begin();
                    self.frame = Frame {
                        img: blank(),
                        hot: (0, 0),
                    };
                    self.track = Track::single(&self.frame.img);
                    self.playing = false;
                    self.reset_preview();
                    self.tool = Pen;
                }
                2 | 3 => self.history(i == 2),
                4 => {
                    let mut colors = [0xffffff; 16];
                    let mut d: CHOOSECOLORW = zeroed();
                    d.lStructSize = size_of::<CHOOSECOLORW>() as u32;
                    d.hwndOwner = hwnd;
                    let px = self.ink.demultiply();
                    d.rgbResult = rgb(px.red(), px.green(), px.blue());
                    d.lpCustColors = colors.as_mut_ptr();
                    d.Flags = CC_RGBINIT | CC_FULLOPEN;
                    if ChooseColorW(&mut d) != 0 {
                        let [r, g, b, _] = d.rgbResult.to_le_bytes();
                        self.ink = Pixel::from_rgba(r, g, b, 255).unwrap();
                        if matches!(self.tool, Sample | Move | Hot | Erase) {
                            self.tool = Pen;
                        }
                    }
                }
                5 | 6 => self.scale(if i == 5 { -4 } else { 4 }),
                7 => self.grid = !self.grid,
                8 => {
                    self.begin();
                    self.frame = self.frame.map(|(x, y)| (63 - y, x));
                }
                9 => {
                    self.begin();
                    self.frame = self.frame.map(|(x, y)| (63 - x, y));
                }
                10 => {
                    let (mut l, mut r, mut t, mut b) = (64, 0, 64, 0);
                    for y in 0..64 {
                        for x in 0..64 {
                            if self.frame.img.pixels()[cells((x, y))].alpha() > 0 {
                                l = l.min(x);
                                r = r.max(x);
                                t = t.min(y);
                                b = b.max(y);
                            }
                        }
                    }
                    if l <= r {
                        self.begin();
                        self.frame = self
                            .frame
                            .map(|(x, y)| (x + (63 - l - r) / 2, y + (63 - t - b) / 2));
                    }
                }
                11 | 12 | 14 => {
                    let empty = |j| self.image(j).pixels().iter().all(|v| v.alpha() == 0);
                    if if i == 11 {
                        empty(self.track.current)
                    } else {
                        (0..self.track.len()).all(empty)
                    } {
                        self.message = self
                            .t(
                                "Холст пуст. Нарисуйте курсор или откройте PNG.",
                                "Draw a cursor or open a PNG first.",
                            )
                            .into();
                    } else if i == 14 {
                        return Ok(Action::Save);
                    } else if let Some(path) = file(
                        hwnd,
                        if i == 11 {
                            "png"
                        } else if self.track.len() > 1 {
                            "ani"
                        } else {
                            "cur"
                        },
                        true,
                    ) {
                        let data = if i == 11 {
                            self.frame.img.encode_png()?
                        } else {
                            self.cursor_bytes()
                        };
                        std::fs::write(&path[0], data)?;
                        self.message = self.t("Файл сохранён", "File saved").into();
                    }
                }
                15..=20 => self.tool = TOOLS[i - 15],
                21..=24 => {
                    self.brush = 1 + 2 * (i - 21) as i32;
                    if matches!(self.tool, Sample | Move | Hot | Fill) {
                        self.tool = Pen;
                    }
                }
                38.. => self.timeline_click(hwnd, i - 38),
                _ => {
                    if i >= 35 {
                        self.tool = [Line, BoxShape, Oval][i - 35];
                        return Ok(Action::Stay);
                    }
                    let [r, g, b] = PALETTE[i - 25];
                    self.ink = Pixel::from_rgba(r, g, b, 255).unwrap();
                    if matches!(self.tool, Sample | Move | Hot | Erase) {
                        self.tool = Pen;
                    }
                }
            }
            if matches!(i, 8..=10) && self.track.len() > 1 {
                self.frame.hot = original_hot;
            }
            Ok(Action::Stay)
        }
    }
}

// Reopen a generated CUR losslessly using its 64 px BGRA frame.
fn existing(path: &Path) -> Option<Frame> {
    if !path.extension()?.eq_ignore_ascii_case("cur")
        || path.metadata().ok()?.len() > 12 * 1024 * 1024
    {
        return None;
    }
    let buf = std::fs::read(path).ok()?;
    decode_cur(&buf)
}
fn decode_cur(buf: &[u8]) -> Option<Frame> {
    if buf.get(..4)? != [0, 0, 2, 0] {
        return None;
    }
    let word = |i: usize| {
        u32::from_le_bytes(
            buf.get(i..i + 4)
                .and_then(|b| b.try_into().ok())
                .unwrap_or_default(),
        )
    };
    let count = u16::from_le_bytes(buf.get(4..6)?.try_into().ok()?) as usize;
    for i in 0..count.min(256) {
        let k = 6 + i * 16;
        if buf.get(k..k + 2)? != [64, 64] {
            continue;
        }
        let at = word(k + 12) as usize;
        if word(at) != 40
            || word(at + 4) != 64
            || word(at + 8) != 128
            || word(at + 14) & 65535 != 32
            || word(at + 16) != 0
        {
            continue;
        }
        let mut img = blank();
        for (i, p) in buf
            .get(at + 40..at + 40 + 64 * 64 * 4)?
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
        {
            img.pixels_mut()[(63 - i / 64) * 64 + i % 64] =
                tiny_skia::ColorU8::from_rgba(p[2], p[1], p[0], p[3]).premultiply();
        }
        let x = word(k + 4) as u16;
        let y = word(k + 6) as u16;
        if x >= 64 || y >= 64 {
            return None;
        }
        return Some(Frame {
            img,
            hot: (x.into(), y.into()),
        });
    }
    None
}

impl Studio {
    pub(super) fn open_editor(&mut self, file: Option<PathBuf>) {
        if let Some(ed) = self.editor.as_mut() {
            if let Some(p) = file {
                ed.load(&p);
            }
            return;
        }
        self.focus = None;
        self.hex_edit = false;
        let key = ROLES[self.role].key;
        let frame = if let Some(path) = self.pack().paths.get(key) {
            existing(path).unwrap_or(Frame {
                img: blank(),
                hot: (0, 0),
            })
        } else {
            let (x, y) = art::hot(key, 64, &self.draft);
            Frame {
                img: art::draw(key, 64, &self.draft, 0.),
                hot: (x as i32, y as i32),
            }
        };
        let mut ed = Editor::new(frame, self.role, self.settings.english);
        if let Some(path) = file {
            ed.load(&path)
        } else if let Some((track, hot)) = self
            .pack()
            .paths
            .get(key)
            .and_then(|path| animation::reopen(path))
        {
            ed.install(track, hot)
        } else if self.pack().paths.contains_key(key)
            && ed.frame.img.pixels().iter().all(|v| v.alpha() == 0)
        {
            ed.message = ed
                .t(
                    "Этот формат нельзя изменить. Начните с PNG или пустого холста.",
                    "Unsupported source. Start with a PNG or a blank canvas.",
                )
                .into();
        }
        self.editor = Some(ed);
    }
    pub(super) unsafe fn editor_event(
        &mut self,
        hwnd: HWND,
        msg: u32,
        wp: usize,
        lp: isize,
    ) -> bool {
        unsafe {
            let ed = self.editor.as_mut().unwrap();
            let (x, y) = point(lp);
            let (x, y) = (logical(x, self.scale), logical(y, self.scale));
            if ed.pending.is_some() {
                if (msg == WM_KEYDOWN && wp as u16 == VK_ESCAPE && lp & (1 << 30) == 0)
                    || (msg == WM_LBUTTONDOWN && ACTIONS[13].hit(x, y))
                {
                    ed.pending = None;
                    ed.message.clear();
                    InvalidateRect(hwnd, null(), 0);
                    return true;
                }
                return matches!(
                    msg,
                    WM_LBUTTONDOWN
                        | WM_LBUTTONDBLCLK
                        | WM_RBUTTONDOWN
                        | WM_KEYDOWN
                        | WM_CHAR
                        | WM_MOUSEWHEEL
                );
            }
            let mut action = Ok(Action::Stay);
            match msg {
                WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN => {
                    if ed.stroke.is_some() {
                        return true;
                    }
                    ed.focus = None;
                    action = ed.click(hwnd, x, y, msg == WM_RBUTTONDOWN);
                }
                WM_SETCURSOR if lp as u16 == HTCLIENT as u16 => {
                    let mut pt: POINT = zeroed();
                    GetCursorPos(&mut pt);
                    ScreenToClient(hwnd, &mut pt);
                    if pixel(logical(pt.x, self.scale), logical(pt.y, self.scale)).is_none() {
                        return false;
                    }
                    SetCursor(LoadCursorW(null_mut(), IDC_CROSS));
                    return true;
                }
                WM_MOUSEMOVE => {
                    let old = ed.hover;
                    ed.hover = (x, y);
                    if ed.stroke.is_some() {
                        if pixel(x, y) == pixel(old.0, old.1) {
                            return true;
                        }
                        if let Some(p) = pixel(x, y) {
                            ed.drag(p)
                        }
                    } else if (690..745).contains(&y) == (690..745).contains(&old.1)
                        && !controls().any(|r| r.hit(x, y) != r.hit(old.0, old.1))
                    {
                        return true;
                    }
                }
                WM_LBUTTONUP | WM_RBUTTONUP | WM_CAPTURECHANGED | WM_CANCELMODE => {
                    if matches!(msg, WM_LBUTTONUP | WM_RBUTTONUP)
                        && ed.stroke.is_some()
                        && let Some(p) = pixel(x, y)
                    {
                        ed.drag(p);
                    }
                    ed.stroke = None;
                    if GetCapture() == hwnd {
                        ReleaseCapture();
                    }
                }
                WM_KEYDOWN => {
                    if ed.stroke.is_some() {
                        return true;
                    }
                    let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
                    let index = match wp as u16 {
                        VK_ESCAPE if lp & (1 << 30) == 0 => Some(13),
                        VK_Z if ctrl => Some(if GetKeyState(VK_SHIFT as i32) < 0 {
                            3
                        } else {
                            2
                        }),
                        VK_Y if ctrl => Some(3),
                        VK_O if ctrl => Some(0),
                        VK_S if ctrl => Some(14),
                        VK_TAB => {
                            let n = controls().count();
                            ed.focus = Some(if GetKeyState(VK_SHIFT as i32) < 0 {
                                (ed.focus.unwrap_or(0) + n - 1) % n
                            } else {
                                ed.focus.map_or(0, |i| (i + 1) % n)
                            });
                            None
                        }
                        VK_SPACE if ed.focus.is_none() => Some(38),
                        VK_LEFT | VK_RIGHT if ctrl => {
                            ed.reorder(wp as u16 == VK_RIGHT);
                            None
                        }
                        VK_LEFT => Some(39),
                        VK_RIGHT => Some(45),
                        VK_RETURN | VK_SPACE => ed.focus,
                        VK_B => Some(15),
                        VK_E => Some(16),
                        VK_G => Some(17),
                        VK_I => Some(18),
                        VK_M => Some(19),
                        VK_H => Some(20),
                        _ => None,
                    };
                    if let Some(r) = index.and_then(|i| controls().nth(i)) {
                        action = ed.click(hwnd, r.0 + r.2 / 2, r.1 + r.3 / 2, false);
                    }
                }
                WM_CHAR | WM_MOUSEWHEEL => return true,
                _ => return false,
            }
            match action {
                Ok(Action::Save) => {
                    let role = ed.role;
                    let bytes = ed.cursor_bytes();
                    let mut base = self.pack().clone();
                    base.preset = Some(self.draft.clone());
                    match model::Review::from_drawing(&bytes, ROLES[role].key, base) {
                        Ok(saved) => {
                            self.editor = None;
                            self.refresh_catalog(&saved.name);
                            self.select_pack(self.chosen);
                            self.role = role;
                            self.status = if self.settings.english {
                                "Saved. Select Apply to use the cursor."
                            } else {
                                "Сохранено. Нажмите «Применить»."
                            }
                            .into();
                        }
                        Err(e) => self.editor.as_mut().unwrap().message = e.to_string(),
                    }
                }
                Ok(Action::Back) => {
                    self.editor = None;
                    self.hover = (-1, -1);
                }
                Ok(Action::Stay) => {}
                Err(e) => ed.message = e.to_string(),
            }
            InvalidateRect(hwnd, null(), 0);
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn editor() -> Editor {
        Editor::new(
            Frame {
                img: blank(),
                hot: (0, 0),
            },
            0,
            false,
        )
    }
    #[test]
    fn png_fits_without_stretching_and_keeps_alpha() {
        let mut p = Pixmap::new(192, 96).unwrap();
        p.fill(tiny_skia::Color::from_rgba8(255, 0, 0, 128));
        let frame = fit(&p);
        assert_eq!(frame.hot, (0, 16));
        assert_eq!(frame.img.pixel(0, 15), Some(CLEAR));
        assert_eq!(frame.img.pixel(63, 47).unwrap().alpha(), 128);
        assert_eq!(frame.img.pixel(63, 48), Some(CLEAR));
        for n in [32, 48, 64] {
            let pix = resize(&frame.img, n, n);
            assert_eq!(pix.pixel(n / 2, n / 2).unwrap().demultiply().red(), 255);
        }
    }
    #[test]
    fn brush_interpolates_and_undo_restores_hotspot() {
        let mut ed = editor();
        ed.start((0, 0), Pen);
        ed.drag((63, 63));
        assert!((0..64).all(|i| ed.frame.img.pixel(i, i) == Some(ed.ink)));
        ed.start((63, 63), Hot);
        ed.history(true);
        assert_eq!(ed.frame.hot, (0, 0));
        ed.history(false);
        assert_eq!(ed.frame.hot, (63, 63));
        ed.start((60, 60), Erase);
        assert_eq!(ed.frame.img.pixel(60, 60), Some(CLEAR));
        ed.scale(-4);
        ed.scale(4);
        assert_eq!(ed.frame.hot, (63, 63));
    }
    #[test]
    fn closed_outline_limits_fill_and_shape_drag_is_reversible() {
        let mut ed = editor();
        ed.start((2, 2), BoxShape);
        ed.drag((43, 43));
        ed.drag((20, 20));
        assert_eq!(ed.frame.img.pixel(43, 43), Some(CLEAR));
        ed.start((0, 0), Fill);
        assert_eq!(ed.frame.img.pixel(9, 9), Some(CLEAR));
        assert_eq!(ed.frame.img.pixel(63, 63), Some(ed.ink));
        ed.history(true);
        ed.start((2, 2), Move);
        ed.drag((5, 7));
        assert_eq!(ed.frame.hot, (3, 5));
        assert_eq!(ed.frame.img.pixel(5, 7), Some(ed.ink));
    }
    #[test]
    fn windows_accepts_every_size_and_the_saved_cursor_reopens() {
        let dir = model::app_dir().join(format!("editor-{}", model::now_id()));
        std::fs::create_dir(&dir).unwrap();
        let mut ed = editor();
        let mut p = Pixmap::new(80, 40).unwrap();
        p.fill(tiny_skia::Color::from_rgba8(77, 186, 225, 182));
        let source = dir.join("input.png");
        p.save_png(&source).unwrap();
        ed.load(&source);
        ed.wait_for_images();
        assert_eq!(ed.tool, Hot);
        ed.start((47, 31), Hot);
        let path = dir.join("Arrow.cur");
        std::fs::write(&path, ed.frame.cur()).unwrap();
        model::validate(&path).unwrap();
        for n in [32, 48, 64] {
            assert_eq!(
                cursor_hotspot(&path, n),
                Some(((47 * n / 64) as u16, (31 * n / 64) as u16))
            );
            unsafe {
                let h = LoadImageW(
                    null_mut(),
                    pathwide(&path).as_ptr(),
                    IMAGE_CURSOR,
                    n as i32,
                    n as i32,
                    LR_LOADFROMFILE,
                );
                assert!(!h.is_null());
                DestroyCursor(h);
            }
        }
        let reopened = existing(&path).unwrap();
        assert_eq!(reopened.img.data(), ed.frame.img.data());
        assert_eq!(reopened.hot, ed.frame.hot);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
