use crate::model::{Res, Settings, wide};
use crate::motion::{Click, Kind, Motion};
use std::sync::{
    Arc, RwLock,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::{
    io,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    thread,
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::*},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    pub kind: Option<Kind>,
    pub reaction: Click,
    pub click_ms: u32,
    pub active: bool,
    pub orbit: bool,
    pub still: bool,
    pub enabled: bool,
    pub fullscreen: bool,
    pub rgb: [u8; 3],
    pub size: f32,
    pub life: f32,
    pub width: f32,
    pub smooth: u32,
    pub response: f32,
    pub click: bool,
    pub strength: f32,
}
impl Config {
    pub fn from(s: &Settings, active: bool) -> Self {
        Self {
            active,
            orbit: s.orbit(),
            still: s.plain_arrow(),
            kind: s.signature(),
            reaction: s.reaction(),
            click_ms: s.click_ms.clamp(150, 650),
            enabled: s.trail_enabled,
            fullscreen: s.suspend_fullscreen,
            rgb: s.rgb(),
            size: s.pointer_size as f32,
            life: if s.without_trail() {
                0.
            } else {
                s.trail_milliseconds as f32
            },
            width: s.trail_width,
            smooth: s.smoothness,
            response: s.orbit_response as f32,
            click: s.reaction() == Click::Original && s.orbit(),
            strength: s.pulse_strength,
        }
    }
}
impl Config {
    fn side(self) -> i32 {
        if self.kind.is_some() {
            if self.life > 0. { 640 } else { 192 }
        } else if self.orbit || self.still {
            144
        } else {
            512
        }
    }
}
#[derive(Default)]
pub struct Stats {
    pub ticks: AtomicU64,
    pub frames: AtomicU64,
    pub errors: AtomicU64,
    pub max_gap_us: AtomicU64,
    pub intervals: std::sync::Mutex<Vec<u64>>,
}
// Serialized with apply/reset so a late frame cannot mask a newly applied CUR.
struct Shared {
    config: Config,
    revision: u64,
    guard: Option<crate::model::ArrowGuard>,
}
impl Shared {
    fn release(&mut self) {
        self.guard = None;
    }
    fn claim(&mut self, revision: u64) -> Res<()> {
        if self.revision == revision
            && self.config.active
            && self.config.kind.is_some_and(Kind::moving_body)
        {
            if self.guard.is_none() {
                self.guard = Some(crate::model::ArrowGuard::start()?);
            }
            self.guard.as_mut().unwrap().mask()?;
        }
        Ok(())
    }
}
pub struct Engine {
    cfg: Arc<RwLock<Shared>>,
    stop: Arc<AtomicBool>,
    join: Option<thread::JoinHandle<()>>,
    pub stats: Arc<Stats>,
}
impl Engine {
    pub fn start(config: Config, synthetic: bool) -> Self {
        let cfg = Arc::new(RwLock::new(Shared {
            config,
            revision: 0,
            guard: None,
        }));
        let stop = Arc::new(AtomicBool::new(false));
        let stats = Arc::new(Stats::default());
        let a = cfg.clone();
        let b = stop.clone();
        let c = stats.clone();
        let join = thread::Builder::new()
            .name("CursorFlux-Overlay".into())
            .spawn(move || {
                let result = run(a.clone(), b, c.clone(), synthetic);
                a.write().unwrap_or_else(|e| e.into_inner()).release();
                if let Err(e) = result {
                    c.errors.fetch_add(1, Ordering::Relaxed);
                    let _ = std::fs::write(
                        crate::model::app_dir().join("overlay-error.txt"),
                        e.to_string(),
                    );
                }
            })
            .unwrap();
        Self {
            cfg,
            stop,
            join: Some(join),
            stats,
        }
    }
    pub fn update(&self, s: &Settings, active: bool) {
        let config = Config::from(s, active);
        let mut state = self.cfg.write().unwrap_or_else(|e| e.into_inner());
        if config != state.config || !active {
            state.release();
            state.config = config;
            // A re-apply can toggle off/on between two render ticks.
            state.revision = state.revision.wrapping_add(1);
        }
        drop(state);
        if let Some(h) = &self.join {
            h.thread().unpark();
        }
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(h) = self.join.take() {
            h.thread().unpark();
            let _ = h.join();
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct OrbitFrame {
    pub center: (f32, f32),
    pub radius: f32,
    pub alpha: u8,
    pub pulsing: bool,
}
#[derive(Default)]
pub struct Orbit {
    ready: bool,
    x: f32,
    y: f32,
    prev_buttons: u8,
    pulse_at: Option<f64>,
}
impl Orbit {
    pub fn step(
        &mut self,
        x: f32,
        y: f32,
        dt: f32,
        now: f64,
        buttons: u8,
        c: Config,
    ) -> OrbitFrame {
        if !self.ready || (self.x - x).abs() > 100. || (self.y - y).abs() > 100. {
            self.x = x;
            self.y = y;
            self.ready = true;
            self.prev_buttons = buttons;
        }
        if c.click && buttons & !self.prev_buttons != 0 {
            self.pulse_at = Some(now);
        }
        self.prev_buttons = buttons;
        let a = 1. - (-dt.clamp(1., 60.) / c.response.clamp(12., 65.)).exp();
        self.x += (x - self.x) * a;
        self.y += (y - self.y) * a;
        let dx = x - self.x;
        let dy = y - self.y;
        let d = (dx * dx + dy * dy).sqrt();
        let cap = 10. + c.size * 0.33;
        if d > cap {
            self.x = x - dx * cap / d;
            self.y = y - dy * cap / d;
        }
        let t = self
            .pulse_at
            .map(|v| ((now - v) / 215.).clamp(0., 1.) as f32)
            .unwrap_or(1.0);
        let wave = if t < 1.0 && c.click {
            (std::f32::consts::PI * t).sin()
        } else {
            0.
        };
        if t >= 1. {
            self.pulse_at = None;
        }
        OrbitFrame {
            center: (self.x, self.y),
            radius: 7.5 + c.size * 0.37 + c.strength * wave,
            alpha: (155. + 36. * wave) as u8,
            pulsing: t < 1.,
        }
    }
}
struct Surface {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    side: i32,
}
impl Surface {
    unsafe fn new(side: i32) -> Res<Self> {
        unsafe {
            let screen = GetDC(null_mut());
            let dc = CreateCompatibleDC(screen);
            ReleaseDC(null_mut(), screen);
            if dc.is_null() {
                return Err(io::Error::last_os_error().into());
            }
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = side;
            info.bmiHeader.biHeight = -side;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let mut bits = null_mut();
            let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bmp.is_null() || bits.is_null() {
                DeleteDC(dc);
                return Err(io::Error::last_os_error().into());
            }
            let old = SelectObject(dc, bmp);
            Ok(Self {
                dc,
                bmp,
                old,
                bits: bits.cast(),
                side,
            })
        }
    }
    fn pixels(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.side * self.side) as usize) }
    }
    fn motion(&mut self, anim: &Motion, c: Config, arrow: bool, preview: bool) {
        let size = self.side as u32;
        // The DIB is top-down premultiplied BGRA, converted by the brush when setting paint.
        let bytes = unsafe {
            std::slice::from_raw_parts_mut(self.bits.cast::<u8>(), (size * size * 4) as usize)
        };
        if let Some(pix) = tiny_skia::PixmapMut::from_bytes(bytes, size, size) {
            anim.render(pix, c, arrow, preview);
        }
    }
    unsafe fn present(&self, window: HWND, x: i32, y: i32) -> bool {
        unsafe {
            let pos = POINT { x, y };
            let size = SIZE {
                cx: self.side,
                cy: self.side,
            };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(
                window,
                null_mut(),
                &pos,
                &size,
                self.dc,
                &src,
                0,
                &blend,
                ULW_ALPHA,
            ) != 0
        }
    }
}
/// Probe the actual shared Windows Arrow, including its monochrome AND/XOR mask.
/// Only used by --test-live on a disposable desktop.
pub fn native_arrow_visible() -> Res<bool> {
    unsafe {
        let mut target = Surface::new(64)?;
        const BG: u32 = 0xff314257;
        target.pixels().fill(BG);
        let arrow = LoadCursorW(null_mut(), IDC_ARROW);
        if arrow.is_null()
            || DrawIconEx(target.dc, 0, 0, arrow, 64, 64, 0, null_mut(), DI_NORMAL) == 0
        {
            return Err(io::Error::last_os_error().into());
        }
        GdiFlush();
        Ok(target.pixels().iter().any(|p| (p ^ BG) & 0x00ffffff != 0))
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
fn pixel(rgb: [u8; 3], alpha: u8) -> u32 {
    let a = alpha as u32;
    (a << 24)
        | ((rgb[0] as u32 * a / 255) << 16)
        | ((rgb[1] as u32 * a / 255) << 8)
        | (rgb[2] as u32 * a / 255)
}
fn ring(s: &mut Surface, x: i32, y: i32, f: OrbitFrame, c: Config) {
    let side = s.side;
    let canvas = s.pixels();
    canvas.fill(0);
    let cx = f.center.0 - x as f32;
    let cy = f.center.1 - y as f32;
    let r = f.radius;
    let thick = (c.width * 0.42).clamp(0.7, 1.8);
    let l = ((cx - r - 3.).floor() as i32).max(0);
    let rr = ((cx + r + 3.).ceil() as i32).min(side - 1);
    let top = ((cy - r - 3.).floor() as i32).max(0);
    let bot = ((cy + r + 3.).ceil() as i32).min(side - 1);
    for yy in top..=bot {
        for xx in l..=rr {
            let dx = xx as f32 + 0.5 - cx;
            let dy = yy as f32 + 0.5 - cy;
            let a = ((thick * 0.5 + 0.5 - ((dx * dx + dy * dy).sqrt() - r).abs()).clamp(0., 1.)
                * f.alpha as f32) as u8;
            canvas[(yy * side + xx) as usize] = pixel(c.rgb, a);
        }
    }
}
#[derive(Clone, Copy)]
struct Knot {
    x: f32,
    y: f32,
    t: f64,
}
fn mix(a: Knot, b: Knot, t: f32) -> Knot {
    Knot {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
        t: a.t + (b.t - a.t) * t as f64,
    }
}
fn segment(
    buf: &mut [u32],
    side: i32,
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    ka: f32,
    kb: f32,
    c: Config,
) {
    let vx = bx - ax;
    let vy = by - ay;
    let den = vx * vx + vy * vy;
    let rr = c.width * 0.5 + 1.;
    let l = ((ax.min(bx) - rr).floor() as i32).max(0);
    let r = ((ax.max(bx) + rr).ceil() as i32).min(side - 1);
    let top = ((ay.min(by) - rr).floor() as i32).max(0);
    let bot = ((ay.max(by) + rr).ceil() as i32).min(side - 1);
    for y in top..=bot {
        for x in l..=r {
            let dx = x as f32 + 0.5 - ax;
            let dy = y as f32 + 0.5 - ay;
            let t = if den > 0.0001 {
                ((dx * vx + dy * vy) / den).clamp(0., 1.)
            } else {
                0.
            };
            let qx = dx - t * vx;
            let qy = dy - t * vy;
            let k = (ka + (kb - ka) * t).clamp(0., 1.);
            let rad = 0.5 * c.width * (0.16 + 0.84 * k.sqrt());
            let cov = (rad + 0.5 - (qx * qx + qy * qy).sqrt()).clamp(0., 1.);
            let a = (235. * k * k * cov) as u8;
            let i = (y * side + x) as usize;
            if a as u32 > (buf[i] >> 24) {
                buf[i] = pixel(c.rgb, a);
            }
        }
    }
}
#[derive(Default)]
struct Trail {
    points: Vec<Knot>,
    smooth: Vec<Knot>,
    temp: Vec<Knot>,
}
impl Trail {
    fn sample(&mut self, side: i32, x: i32, y: i32, now: f64, c: Config) -> bool {
        let px = x as f32;
        let py = y as f32;
        if let Some(p) = self.points.last() {
            if (p.x - px).abs() > side as f32 / 2. - 15.
                || (p.y - py).abs() > side as f32 / 2. - 15.
            {
                self.points.clear();
            }
        }
        if self.points.last().is_none_or(|p| p.x != px || p.y != py) {
            self.points.push(Knot {
                x: px,
                y: py,
                t: now,
            });
        }
        while self.points.len() > 1
            && (now - self.points[1].t > c.life as f64
                || (self.points[0].x - px).abs() > side as f32 / 2. - 8.
                || (self.points[0].y - py).abs() > side as f32 / 2. - 8.)
        {
            self.points.remove(0);
        }
        if self.points.len() < 2 || now - self.points.last().unwrap().t >= c.life as f64 {
            self.points.clear();
            self.points.push(Knot {
                x: px,
                y: py,
                t: now,
            });
            return false;
        }
        true
    }
    fn render(&mut self, s: &mut Surface, x: i32, y: i32, now: f64, c: Config) -> bool {
        if !self.sample(s.side, x, y, now, c) {
            return false;
        }
        let (px, py, side) = (x as f32, y as f32, s.side);
        self.smooth.clear();
        self.smooth.extend_from_slice(&self.points);
        for _ in 0..c.smooth.min(4) {
            if self.smooth.len() < 3 {
                break;
            }
            self.temp.clear();
            self.temp.push(self.smooth[0]);
            for w in self.smooth.windows(2) {
                self.temp.push(mix(w[0], w[1], 0.25));
                self.temp.push(mix(w[0], w[1], 0.75));
            }
            self.temp.push(*self.smooth.last().unwrap());
            std::mem::swap(&mut self.smooth, &mut self.temp);
        }
        let ox = px - side as f32 / 2.;
        let oy = py - side as f32 / 2.;
        let buf = s.pixels();
        buf.fill(0);
        for w in self.smooth.windows(2) {
            let a = w[0];
            let b = w[1];
            let ka = 1. - ((now - a.t) / c.life as f64) as f32;
            let kb = 1. - ((now - b.t) / c.life as f64) as f32;
            if kb <= 0. {
                continue;
            }
            segment(buf, side, a.x - ox, a.y - oy, b.x - ox, b.y - oy, ka, kb, c);
        }
        true
    }
}
/// Replay input at the overlay's 8 ms cadence. GDI resources stay on the UI thread.
pub unsafe fn preview(
    dc: HDC,
    t: f32,
    pos: impl Fn(f32) -> (f32, f32),
    config: Config,
    trigger: Option<f32>,
) {
    use std::cell::RefCell;
    thread_local! {static SURFACE:RefCell<Option<Surface>>=const{RefCell::new(None)};}
    SURFACE.with(|slot| unsafe {
        let mut slot = slot.borrow_mut();
        let size = config.side();
        if slot.as_ref().is_none_or(|s| s.side != size) {
            *slot = Surface::new(size).ok();
        }
        let Some(surface) = slot.as_mut() else { return };
        let (x, y) = pos(t);
        let (left, top) = (x as i32 - size / 2, y as i32 - size / 2);
        let pressed = |n: f32| {
            let time = trigger
                .filter(|start| t - *start < 0.7)
                .map_or_else(|| n.rem_euclid(2.1), |start| n - start);
            (0.0..0.04).contains(&time) as u8
        };
        let mut motion = Motion::default();
        for i in (0..85).rev() {
            let n = t - i as f32 * 0.008;
            let (px, py) = pos(n);
            motion.step(px, py, n as f64 * 1000., pressed(n));
        }
        if config.kind.is_some() || config.still {
            surface.pixels().fill(0);
        } else if config.orbit {
            let mut orbit = Orbit::default();
            for i in (0..48).rev() {
                let n = t - i as f32 * 0.008;
                let (px, py) = pos(n);
                let frame = orbit.step(px, py, 8., n as f64 * 1000., pressed(n), config);
                if i == 0 {
                    ring(surface, left, top, frame, config);
                }
            }
        } else {
            let mut trail = Trail::default();
            for i in (1..=(config.life / 8.).ceil() as u32 + 1).rev() {
                let n = t - i as f32 * 0.008;
                let (px, py) = pos(n);
                trail.sample(size, px as i32, py as i32, n as f64 * 1000., config);
            }
            if !trail.render(surface, x as i32, y as i32, t as f64 * 1000., config) {
                if !motion.bursting(config) {
                    return;
                }
                surface.pixels().fill(0);
            }
        }
        surface.motion(&motion, config, true, true);
        AlphaBlend(
            dc,
            left,
            top,
            size,
            size,
            surface.dc,
            0,
            0,
            size,
            size,
            BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            },
        );
        GdiFlush();
    })
}
unsafe extern "system" fn wnd(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_NCHITTEST => HTTRANSPARENT as LRESULT,
            WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
unsafe fn is_fullscreen(hwnd: HWND, p: POINT) -> bool {
    unsafe {
        if hwnd.is_null()
            || hwnd == GetShellWindow()
            || hwnd == GetDesktopWindow()
            || IsZoomed(hwnd) != 0
        {
            return false;
        }
        let mut cls = [0u16; 128];
        let n = GetClassNameW(hwnd, cls.as_mut_ptr(), 128).max(0) as usize;
        let name = String::from_utf16_lossy(&cls[..n]);
        if matches!(
            name.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return false;
        }
        let mut rect: RECT = zeroed();
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return false;
        }
        let monitor = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut mi) == 0 {
            return false;
        }
        let b = mi.rcMonitor;
        GetWindowLongW(hwnd, GWL_STYLE) & WS_CAPTION as i32 == 0
            && rect.left <= b.left
            && rect.top <= b.top
            && rect.right >= b.right
            && rect.bottom >= b.bottom
    }
}
fn run(
    shared: Arc<RwLock<Shared>>,
    stop: Arc<AtomicBool>,
    stats: Arc<Stats>,
    synthetic: bool,
) -> Res<()> {
    unsafe {
        let instance = GetModuleHandleW(null());
        let name = wide("CursorFluxNativeOverlay");
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(wnd);
        wc.hInstance = instance;
        wc.lpszClassName = name.as_ptr();
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            name.as_ptr(),
            wide("CursorFlux effect").as_ptr(),
            WS_POPUP,
            0,
            0,
            128,
            128,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            return Err(io::Error::last_os_error().into());
        }
        let (mut config, mut revision) = {
            let state = shared.read().unwrap_or_else(|e| e.into_inner());
            (state.config, state.revision)
        };
        let mut surface = Surface::new(config.side())?;
        // High resolution kernel timer: the UI's modal moving/resizing loop is a different thread.
        let timer = CreateWaitableTimerExW(null(), null(), 0x2, 0x1F0003);
        let timer = if timer.is_null() {
            CreateWaitableTimerW(null(), 0, null())
        } else {
            timer
        };
        if timer.is_null() {
            DestroyWindow(hwnd);
            return Err(io::Error::last_os_error().into());
        }
        let due = -80_000i64;
        if SetWaitableTimer(timer, &due, 8, None, null(), 0) == 0 {
            CloseHandle(timer);
            DestroyWindow(hwnd);
            return Err(io::Error::last_os_error().into());
        }
        let clock = Instant::now();
        let mut last = clock;
        let mut orbit = Orbit::default();
        let mut trail = Trail::default();
        let mut motion = Motion::default();
        let mut was_arrow = false;
        let mut claimed = false;
        let mut failed = false;
        let mut last_animation = 0.;
        let mut visible = false;
        let mut prev_frame: Option<OrbitFrame> = None;
        let mut last_pos = (i32::MIN, i32::MIN);
        let mut fg = null_mut();
        let mut fullscreen = false;
        let mut check = 0.;
        while !stop.load(Ordering::Acquire) {
            WaitForSingleObject(timer, 40);
            let mut msg: MSG = zeroed();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let now = clock.elapsed().as_secs_f64() * 1000.;
            let delta = last.elapsed();
            last = Instant::now();
            stats.ticks.fetch_add(1, Ordering::Relaxed);
            if synthetic {
                let mut samples = stats.intervals.lock().unwrap();
                if samples.len() < 100_000 {
                    samples.push(delta.as_micros() as u64);
                }
            }
            stats
                .max_gap_us
                .fetch_max(delta.as_micros() as u64, Ordering::Relaxed);
            let (fresh, next_revision) = {
                let state = shared.read().unwrap_or_else(|e| e.into_inner());
                (state.config, state.revision)
            };
            if next_revision != revision {
                revision = next_revision;
                claimed = false;
                failed = false;
                if config.side() != fresh.side() {
                    surface = Surface::new(fresh.side())?;
                }
                config = fresh;
                orbit = Orbit::default();
                trail.points.clear();
                motion = Motion::default();
                prev_frame = None;
                last_pos = (i32::MIN, i32::MIN);
                if visible {
                    ShowWindow(hwnd, SW_HIDE);
                    visible = false;
                }
            }
            let mut ci: CURSORINFO = zeroed();
            ci.cbSize = size_of::<CURSORINFO>() as u32;
            let valid = if synthetic {
                ci.flags = 1;
                ci.ptScreenPos = POINT {
                    x: -16000 + (now / 8.).sin().mul_add(40., 40.) as i32,
                    y: -16000 + (now / 30.).sin().mul_add(25., 25.) as i32,
                };
                true
            } else {
                GetCursorInfo(&mut ci) != 0
            };
            let p = ci.ptScreenPos;
            let new_fg = if synthetic {
                null_mut()
            } else {
                GetForegroundWindow()
            };
            let fg_changed = new_fg != fg;
            if fg_changed || now - check > 200. {
                fg = new_fg;
                check = now;
                fullscreen = config.fullscreen && !synthetic && is_fullscreen(fg, p);
                if claimed {
                    let mut state = shared.write().unwrap_or_else(|e| e.into_inner());
                    if !state.guard.as_mut().is_some_and(|guard| guard.alive()) {
                        state.release();
                        claimed = false;
                        last_animation = 0.;
                    }
                }
            }
            if !config.active
                || !config.enabled
                || !valid
                || ci.flags & 1 == 0
                || ci.flags & 2 != 0
                || fullscreen
                || failed
            {
                if claimed {
                    shared.write().unwrap_or_else(|e| e.into_inner()).release();
                    claimed = false;
                }
                if visible {
                    ShowWindow(hwnd, SW_HIDE);
                    visible = false;
                }
                orbit = Orbit::default();
                trail.points.clear();
                motion = Motion::default();
                prev_frame = None;
                last_pos = (i32::MIN, i32::MIN);
                if !config.active || !config.enabled {
                    CancelWaitableTimer(timer);
                    loop {
                        let fresh = shared.read().unwrap_or_else(|e| e.into_inner()).config;
                        if stop.load(Ordering::Acquire) || (fresh.active && fresh.enabled) {
                            break;
                        }
                        thread::park_timeout(std::time::Duration::from_millis(250));
                        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                            TranslateMessage(&msg);
                            DispatchMessageW(&msg);
                        }
                    }
                    if SetWaitableTimer(timer, &due, 8, None, null(), 0) == 0 {
                        CloseHandle(timer);
                        DestroyWindow(hwnd);
                        return Err(io::Error::last_os_error().into());
                    }
                }
                continue;
            }
            let half = surface.side / 2;
            let (x, y) = (p.x - half, p.y - half);
            let buttons = if synthetic {
                if (now as u64 / 150) % 2 == 1 { 1 } else { 0 }
            } else {
                ((GetAsyncKeyState(VK_LBUTTON as i32) < 0) as u8)
                    | (((GetAsyncKeyState(VK_RBUTTON as i32) < 0) as u8) << 1)
                    | (((GetAsyncKeyState(VK_MBUTTON as i32) < 0) as u8) << 2)
            };
            let arrow = synthetic
                || (config.kind.is_some() && ci.hCursor == LoadCursorW(null_mut(), IDC_ARROW));
            if arrow != was_arrow && config.kind.is_some() {
                // Starting an Arrow after a link / I-beam must not inherit its path.
                motion = Motion::default();
                last_animation = 0.;
                was_arrow = arrow;
            }
            let had_burst = motion.bursting(config);
            motion.step(p.x as f32, p.y as f32, now, buttons);
            let burst = motion.bursting(config);
            let mut draw = if config.still {
                false
            } else if let Some(kind) = config.kind {
                if !arrow && !burst {
                    false
                } else {
                    // Avoid presenting unchanged pixels while the pointer is stationary.
                    let interval = match kind {
                        Kind::Koi | Kind::Slime => 32.,
                        _ => f64::INFINITY,
                    };
                    if visible
                        && !fg_changed
                        && !burst
                        && !had_burst
                        && last_pos == (p.x, p.y)
                        && now - last_animation < interval
                        && motion.settled()
                        && last_animation > 0.
                    {
                        continue;
                    }
                    last_animation = now;
                    surface.pixels().fill(0);
                    true
                }
            } else if config.orbit {
                let f = orbit.step(
                    p.x as f32,
                    p.y as f32,
                    delta.as_secs_f32() * 1000.,
                    now,
                    buttons,
                    config,
                );
                let old = prev_frame;
                let dirty = burst
                    || had_burst
                    || !visible
                    || fg_changed
                    || last_pos != (p.x, p.y)
                    || old.is_none_or(|v| {
                        (v.center.0 - f.center.0).abs() > 0.02
                            || (v.center.1 - f.center.1).abs() > 0.02
                            || (v.radius - f.radius).abs() > 0.015
                            || v.alpha != f.alpha
                            || v.pulsing != f.pulsing
                    });
                if dirty {
                    ring(&mut surface, x, y, f, config);
                }
                prev_frame = Some(f);
                dirty
            } else {
                trail.render(&mut surface, p.x, p.y, now, config)
            };
            if !draw && burst {
                surface.pixels().fill(0);
                draw = true;
            }
            if !draw {
                if !config.orbit && visible {
                    ShowWindow(hwnd, SW_HIDE);
                    visible = false;
                }
                continue;
            }
            if config.kind.is_some() || burst {
                surface.motion(&motion, config, arrow, synthetic);
            }
            if surface.present(hwnd, x, y) {
                stats.frames.fetch_add(1, Ordering::Relaxed);
                if !visible || fg_changed {
                    SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    visible = true;
                }
                // Never hide the native pointer before its replacement is on screen.
                if !synthetic && arrow && !claimed && config.kind.is_some_and(Kind::moving_body) {
                    let mut state = shared.write().unwrap_or_else(|e| e.into_inner());
                    if let Err(e) = state.claim(revision) {
                        state.release();
                        failed = true;
                        stats.errors.fetch_add(1, Ordering::Relaxed);
                        let _ = std::fs::write(
                            crate::model::app_dir().join("overlay-error.txt"),
                            e.to_string(),
                        );
                    }
                    claimed = state.guard.is_some() && state.revision == revision;
                }
            } else {
                shared.write().unwrap_or_else(|e| e.into_inner()).release();
                claimed = false;
                ShowWindow(hwnd, SW_HIDE);
                visible = false;
                stats.errors.fetch_add(1, Ordering::Relaxed);
            }
            last_pos = (p.x, p.y);
        }
        CancelWaitableTimer(timer);
        CloseHandle(timer);
        ShowWindow(hwnd, SW_HIDE);
        DestroyWindow(hwnd);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orbit_soft_cap_and_pulse() {
        let mut s = Settings::default();
        s.scheme = "ORBIT".into();
        let c = Config::from(&s, true);
        let mut o = Orbit::default();
        let f = o.step(0., 0., 8., 0., 0, c);
        assert_eq!(f.center, (0., 0.));
        let f = o.step(100., 0., 8., 8., 1, c);
        assert!(100. - f.center.0 <= 10. + c.size * 0.33 + 0.01);
        let f = o.step(100., 0., 8., 108., 0, c);
        assert!(f.pulsing);
        assert!(f.radius > 7.5 + c.size * 0.37);
        let f = o.step(100., 0., 8., 250., 0, c);
        assert!(!f.pulsing);
        assert_eq!(f.radius, 7.5 + c.size * 0.37);
    }
}
