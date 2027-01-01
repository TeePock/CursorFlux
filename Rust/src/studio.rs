use crate::{
    art,
    classic::Classic,
    model::{self, Pack, ROLES, Res, STYLES, Settings, pathwide, wide},
    motion::{ANIMATED, BUILTINS, Click, Kind},
    overlay::{Config, Engine},
};
use std::{
    cell::RefCell,
    io,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr::{null, null_mut},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*},
    System::{
        Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize},
        LibraryLoader::GetModuleHandleW,
    },
    UI::{
        Controls::{Dialogs::*, WM_MOUSELEAVE},
        HiDpi::{GetDpiForSystem, GetDpiForWindow},
        Input::KeyboardAndMouse::*,
        Shell::*,
        WindowsAndMessaging::*,
    },
};
const W: i32 = 1110;
const H: i32 = 840;
const BG: u32 = rgb(15, 18, 24);
const PANEL: u32 = rgb(23, 28, 37);
const TILE: u32 = rgb(31, 37, 48);
const STROKE: u32 = rgb(47, 59, 73);
const TEXT: u32 = rgb(234, 239, 247);
const MUTED: u32 = rgb(150, 163, 183);
const ACC: u32 = rgb(72, 224, 208);
const SELECT: u32 = rgb(30, 58, 61);
fn clipboard_color(hwnd: HWND) -> Option<String> {
    use windows_sys::Win32::System::{DataExchange::*, Memory::*};
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return None;
        }
        let h = GetClipboardData(13);
        let mut value = None;
        if !h.is_null() {
            let size = (GlobalSize(h) / 2).min(32);
            let ptr = GlobalLock(h);
            if !ptr.is_null() {
                let chars = std::slice::from_raw_parts(ptr.cast::<u16>(), size);
                if let Some(end) = chars.iter().position(|v| *v == 0) {
                    let text = String::from_utf16_lossy(&chars[..end]);
                    let hex = text.trim().trim_start_matches('#');
                    if hex.len() == 6 && hex.bytes().all(|v| v.is_ascii_hexdigit()) {
                        value = Some(format!("#{}", hex.to_ascii_uppercase()));
                    }
                }
                GlobalUnlock(h);
            }
        }
        CloseClipboard();
        value
    }
}
fn hover_id(x: i32, y: i32) -> i32 {
    let buttons = [
        UPDATE_BUTTON,
        MINIMIZE_BUTTON,
        CLOSE_BUTTON,
        R(40, 145, 109, 91),
        R(155, 145, 109, 91),
        R(40, 447, 111, 36),
        R(156, 447, 112, 36),
        R(40, 488, 228, 28),
        editor::OPEN,
        R(800, 319, 128, 34),
        R(934, 319, 152, 34),
        R(24, 766, 260, 49),
        R(752, 770, 109, 41),
        R(872, 766, 214, 49),
    ];
    for (i, r) in buttons.iter().enumerate() {
        if r.hit(x, y) {
            return i as i32;
        }
    }
    for i in 0..17 {
        if role_rect(i).hit(x, y) {
            return 100 + i as i32;
        }
    }
    if let Some(i) = (0..BUILTINS).position(|i| tile(i).hit(x, y)) {
        return 300 + i as i32;
    }
    if R(40, 164, 228, 272).hit(x, y) {
        return 200 + (y - 164) / 34;
    }
    -1
}
const TRAY_MSG: u32 = WM_APP + 10;
const CMD_SHOW: usize = 1;
const CMD_RESET: usize = 2;
const CMD_EXIT: usize = 3;
const TIMER_PREVIEW: usize = 7;
const COLORS: [[u8; 3]; 6] = [
    [46, 216, 203],
    [92, 162, 255],
    [174, 132, 255],
    [244, 205, 127],
    [255, 97, 128],
    [255, 255, 255],
];
const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}
#[derive(Clone, Copy)]
struct R(i32, i32, i32, i32);
impl R {
    fn rect(self) -> RECT {
        RECT {
            left: self.0,
            top: self.1,
            right: self.0 + self.2,
            bottom: self.1 + self.3,
        }
    }
    fn hit(self, x: i32, y: i32) -> bool {
        x >= self.0 && x < self.0 + self.2 && y >= self.1 && y < self.1 + self.3
    }
}
const PREVIEW: R = R(550, 96, 520, 187);
const ROWS: usize = 8;
const SCROLL_TRACK: R = R(255, 164, 14, 272);
#[derive(Clone, Copy, PartialEq, Eq)]
enum LibraryTab {
    Motion,
    Classic,
    Installed,
}
impl LibraryTab {
    fn for_pack(i: usize) -> Self {
        if i < ANIMATED {
            Self::Motion
        } else if i < BUILTINS {
            Self::Classic
        } else {
            Self::Installed
        }
    }
    fn indices(self) -> std::ops::Range<usize> {
        match self {
            Self::Motion => 0..ANIMATED,
            Self::Classic => ANIMATED..BUILTINS,
            Self::Installed => 0..0,
        }
    }
}
const TABS: [R; 3] = [R(40, 122, 68, 33), R(112, 122, 85, 33), R(201, 122, 67, 33)];
const TAB_IDS: [LibraryTab; 3] = [
    LibraryTab::Motion,
    LibraryTab::Classic,
    LibraryTab::Installed,
];
const RESET_COLOR: R = R(40, 590, 228, 34);

fn tile(i: usize) -> R {
    if i >= ANIMATED {
        let n = (i - ANIMATED) as i32;
        return R(40 + n % 2 * 116, 164 + n / 2 * 92, 111, 86);
    }
    R(
        40 + (i % 2) as i32 * 116,
        164 + (i / 2) as i32 * 46,
        111,
        41,
    )
}
fn row(i: usize) -> R {
    R(40, 164 + i as i32 * 34, 211, 32)
}
const UI_SCALES: [u32; 6] = [0, 100, 125, 150, 175, 200];
fn scaled(v: i32, pct: u32) -> i32 {
    (v * pct as i32 + 50) / 100
}
fn logical(v: i32, pct: u32) -> i32 {
    (v * 100).div_euclid(pct as i32)
}
fn pixel_rect(r: R, pct: u32) -> RECT {
    RECT {
        left: scaled(r.0, pct),
        top: scaled(r.1, pct),
        right: scaled(r.0 + r.2, pct),
        bottom: scaled(r.1 + r.3, pct),
    }
}
fn scale_for(request: u32, dpi: u32, work_w: i32, work_h: i32, screen_w: i32) -> u32 {
    let auto = (dpi * 100 / 96)
        .max(if screen_w >= 3200 {
            150
        } else if screen_w >= 2500 {
            125
        } else {
            100
        })
        .clamp(100, 200);
    let fit = ((work_w - 24).max(1) * 100 / W)
        .min((work_h - 24).max(1) * 100 / H)
        .clamp(50, 200) as u32;
    (if request == 0 { auto } else { request }).min(fit)
}
fn scroll_thumb(packs: usize, offset: usize) -> (i32, i32) {
    let total = packs.saturating_sub(BUILTINS);
    let max = total.saturating_sub(ROWS);
    let h = if max == 0 {
        SCROLL_TRACK.3
    } else {
        (SCROLL_TRACK.3 * ROWS as i32 / total as i32).max(28)
    };
    let y = SCROLL_TRACK.1
        + if max == 0 {
            0
        } else {
            ((SCROLL_TRACK.3 - h) as usize * offset.min(max) / max) as i32
        };
    (y, h)
}
fn offset_for_thumb(packs: usize, y: i32, grab: i32) -> usize {
    let max = packs.saturating_sub(BUILTINS + ROWS);
    let (_, h) = scroll_thumb(packs, 0);
    let travel = SCROLL_TRACK.3 - h;
    if max == 0 || travel <= 0 {
        return 0;
    }
    let pos = (y - grab - SCROLL_TRACK.1).clamp(0, travel) as usize;
    (pos * max + travel as usize / 2) / travel as usize
}
fn update_notice_expired(elapsed: std::time::Duration) -> bool {
    elapsed >= std::time::Duration::from_secs(5)
}
unsafe fn monitor_layout(hwnd: HWND, requested: u32) -> (u32, RECT) {
    unsafe {
        let mon = if hwnd.is_null() {
            MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY)
        } else {
            MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)
        };
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(mon, &mut info) == 0 {
            info.rcWork = RECT {
                left: 0,
                top: 0,
                right: GetSystemMetrics(SM_CXSCREEN),
                bottom: GetSystemMetrics(SM_CYSCREEN),
            };
            info.rcMonitor = info.rcWork;
        }
        let dpi = if hwnd.is_null() {
            GetDpiForSystem()
        } else {
            GetDpiForWindow(hwnd)
        };
        let r = info.rcWork;
        (
            scale_for(
                requested,
                dpi,
                r.right - r.left,
                r.bottom - r.top,
                info.rcMonitor.right - info.rcMonitor.left,
            ),
            r,
        )
    }
}
unsafe fn set_scale_window(hwnd: HWND, pct: u32, work: RECT) {
    unsafe {
        let (w, h) = (scaled(W, pct), scaled(H, pct));
        let mut old: RECT = zeroed();
        GetWindowRect(hwnd, &mut old);
        let x = old.left.clamp(work.left, (work.right - w).max(work.left));
        let y = old.top.clamp(work.top, (work.bottom - h).max(work.top));
        SetWindowPos(hwnd, null_mut(), x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
        let rad = scaled(19, pct);
        let round = CreateRoundRectRgn(0, 0, w + 1, h + 1, rad, rad);
        if SetWindowRgn(hwnd, round, 1) == 0 {
            DeleteObject(round);
        }
        InvalidateRect(hwnd, null(), 0);
    }
}
unsafe fn map_canvas(dc: HDC, pct: u32) {
    unsafe {
        SetMapMode(dc, MM_ANISOTROPIC);
        SetWindowExtEx(dc, W, H, null_mut());
        SetViewportExtEx(dc, scaled(W, pct), scaled(H, pct), null_mut());
    }
}
#[cfg(test)]
mod studio_tests {
    use super::*;
    #[test]
    fn auto_scale_and_fit() {
        assert_eq!(scale_for(0, 96, 3840, 2120, 3840), 150);
        assert_eq!(scale_for(0, 144, 3840, 2120, 3840), 150);
        assert_eq!(scale_for(0, 96, 1920, 1040, 1920), 100);
        assert_eq!(scale_for(0, 96, 1366, 728, 1366), 83);
        assert_eq!(scale_for(0, 96, 2560, 1400, 2560), 125);
        assert_eq!(scale_for(0, 120, 2560, 1400, 2560), 125);
        assert!(scale_for(200, 1920, 1920, 1040, 1920) <= 120);
    }
    #[test]
    fn settings_header_reclaims_hidden_buttons() {
        for pct in [83, 100, 125, 150, 175, 200] {
            let at = |x, y, settings| {
                draggable_header(
                    logical(scaled(x, pct), pct),
                    logical(scaled(y, pct), pct),
                    settings,
                )
            };
            for x in [340, 490] {
                assert!(at(x, 30, true));
                assert!(!at(x, 30, false));
            }
            for settings in [false, true] {
                assert!(at(100, 30, settings));
                for x in [640, 810, 1000, 1060] {
                    assert!(!at(x, 30, settings));
                }
                assert!(!at(340, 90, settings));
            }
        }
    }
    #[test]
    fn scaled_coordinates() {
        for pct in [83, 100, 125, 150, 175, 200] {
            assert!((logical(scaled(263, pct), pct) - 263).abs() <= 1);
            assert!((logical(scaled(503, pct), pct) - 503).abs() <= 1);
        }
    }
    #[test]
    fn thumb_roundtrip() {
        for n in [BUILTINS, BUILTINS + ROWS, 22, 40, 130] {
            let max = n.saturating_sub(BUILTINS + ROWS);
            for i in 0..=max {
                let (y, h) = scroll_thumb(n, i);
                assert!(y >= SCROLL_TRACK.1 && y + h <= SCROLL_TRACK.1 + SCROLL_TRACK.3);
                let got = offset_for_thumb(n, y + h / 2, h / 2);
                assert!(got.abs_diff(i) <= 1);
            }
            assert_eq!(offset_for_thumb(n, 1000, 0), max);
            assert_eq!(offset_for_thumb(n, -1000, 0), 0);
        }
    }
    #[test]
    fn five_second_notice() {
        assert!(!update_notice_expired(std::time::Duration::from_millis(
            4999
        )));
        assert!(update_notice_expired(std::time::Duration::from_secs(5)));
    }
}

const SLIDER_SIZE: R = R(398, 618, 138, 24);
const SLIDER_CLICK: R = R(706, 618, 103, 24);
const SLIDER_SMOOTH: R = R(706, 618, 103, 24);
const SLIDER_LENGTH: R = R(398, 656, 138, 24);
const SLIDER_WIDTH: R = R(706, 656, 103, 24);
const SLIDER_RESPONSE: R = R(398, 656, 138, 24);
struct Canvas {
    english: bool,
    dc: HDC,
    scale: u32,
}
impl Canvas {
    unsafe fn fill(&self, r: R, c: u32) {
        unsafe {
            let b = CreateSolidBrush(c);
            FillRect(self.dc, &r.rect(), b);
            DeleteObject(b);
        }
    }
    unsafe fn round(&self, r: R, rad: i32, c: u32, edge: u32) {
        unsafe {
            let b = CreateSolidBrush(c);
            let p = CreatePen(PS_SOLID, 1, edge);
            let ob = SelectObject(self.dc, b);
            let op = SelectObject(self.dc, p);
            RoundRect(self.dc, r.0, r.1, r.0 + r.2, r.1 + r.3, rad, rad);
            SelectObject(self.dc, ob);
            SelectObject(self.dc, op);
            DeleteObject(b);
            DeleteObject(p);
        }
    }
    unsafe fn line(&self, x: i32, y: i32, x2: i32, y2: i32, c: u32, w: i32) {
        unsafe {
            let p = CreatePen(PS_SOLID, w, c);
            let old = SelectObject(self.dc, p);
            MoveToEx(self.dc, x, y, null_mut());
            LineTo(self.dc, x2, y2);
            SelectObject(self.dc, old);
            DeleteObject(p);
        }
    }
    unsafe fn ellipse(&self, r: R, c: u32, edge: u32) {
        unsafe {
            let b = CreateSolidBrush(c);
            let p = CreatePen(PS_SOLID, 1, edge);
            let ob = SelectObject(self.dc, b);
            let op = SelectObject(self.dc, p);
            Ellipse(self.dc, r.0, r.1, r.0 + r.2, r.1 + r.3);
            SelectObject(self.dc, ob);
            SelectObject(self.dc, op);
            DeleteObject(b);
            DeleteObject(p);
        }
    }
    unsafe fn text(&self, r: R, s: &str, size: i32, color: u32, bold: bool, align: u32) {
        unsafe {
            let s = crate::language::label(s, self.english);
            // Grayscale supersampled glyph mask. Downsample 2x before compositing: no ClearType RGB fringing.
            if r.2 <= 0 || r.3 <= 0 || s.is_empty() {
                return;
            }
            let pw = (scaled(r.0 + r.2, self.scale) - scaled(r.0, self.scale)).max(1);
            let ph = (scaled(r.1 + r.3, self.scale) - scaled(r.1, self.scale)).max(1);
            let (w, h) = (pw * 2, ph * 2);
            let dc = CreateCompatibleDC(self.dc);
            if dc.is_null() {
                return;
            }
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = w;
            info.bmiHeader.biHeight = -h;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let mut bits = null_mut();
            let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bmp.is_null() || bits.is_null() {
                DeleteDC(dc);
                return;
            }
            let oldbmp = SelectObject(dc, bmp);
            let data = std::slice::from_raw_parts_mut(bits.cast::<u32>(), (w * h) as usize);
            data.fill(0);
            let name = wide("Segoe UI");
            let compact = self.scale < 100;
            let height = scaled(size + if size <= 13 { 1 } else { 0 }, self.scale);
            let font = CreateFontW(
                -if compact {
                    height.max(11).min(ph)
                } else {
                    height
                } * 2,
                0,
                0,
                0,
                if bold { 600 } else { 400 },
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                OUT_DEFAULT_PRECIS as u32,
                CLIP_DEFAULT_PRECIS as u32,
                ANTIALIASED_QUALITY as u32,
                DEFAULT_PITCH as u32,
                name.as_ptr(),
            );
            let oldfont = SelectObject(dc, font);
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, 0xFFFFFF);
            let t = wide(s);
            let mut rect = RECT {
                left: 0,
                top: 0,
                right: w,
                bottom: h,
            };
            DrawTextW(
                dc,
                t.as_ptr(),
                t.len() as i32 - 1,
                &mut rect,
                DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX | align,
            );
            GdiFlush();
            let (red, green, blue) = (color & 255, (color >> 8) & 255, (color >> 16) & 255);
            let gray = |v: u32| ((v & 255) + ((v >> 8) & 255) + ((v >> 16) & 255)) / 3;
            for y in 0..ph as usize {
                for x in 0..pw as usize {
                    let i = 2 * y * w as usize + 2 * x;
                    let a = (gray(data[i])
                        + gray(data[i + 1])
                        + gray(data[i + w as usize])
                        + gray(data[i + w as usize + 1])
                        + 2)
                        / 4;
                    data[y * pw as usize + x] = (a << 24)
                        | ((red * a / 255) << 16)
                        | ((green * a / 255) << 8)
                        | (blue * a / 255);
                }
            }
            // Compact the mask into a top-down DIB with the physical target stride.
            let mut dstinfo: BITMAPINFO = zeroed();
            dstinfo.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            dstinfo.bmiHeader.biWidth = pw;
            dstinfo.bmiHeader.biHeight = -ph;
            dstinfo.bmiHeader.biPlanes = 1;
            dstinfo.bmiHeader.biBitCount = 32;
            dstinfo.bmiHeader.biCompression = BI_RGB;
            let mut dstbits = null_mut();
            let dst = CreateDIBSection(dc, &dstinfo, DIB_RGB_COLORS, &mut dstbits, null_mut(), 0);
            if dst.is_null() || dstbits.is_null() {
                SelectObject(dc, oldfont);
                SelectObject(dc, oldbmp);
                DeleteObject(font);
                DeleteObject(bmp);
                DeleteDC(dc);
                return;
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), dstbits.cast::<u32>(), (pw * ph) as usize);
            SelectObject(dc, dst);
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            AlphaBlend(self.dc, r.0, r.1, r.2, r.3, dc, 0, 0, pw, ph, blend);
            SelectObject(dc, oldbmp);
            DeleteObject(dst);
            SelectObject(dc, oldfont);
            SelectObject(dc, oldbmp);
            DeleteObject(font);
            DeleteObject(bmp);
            DeleteDC(dc);
        }
    }

    unsafe fn button(&self, r: R, s: &str, selected: bool, primary: bool, hover: bool) {
        unsafe {
            let c = if primary {
                ACC
            } else if selected {
                SELECT
            } else if hover {
                rgb(39, 47, 61)
            } else {
                TILE
            };
            let edge = if selected {
                ACC
            } else if primary {
                ACC
            } else {
                STROKE
            };
            self.round(r, 11, c, edge);
            self.text(r, s, 14, if primary { BG } else { TEXT }, true, DT_CENTER);
        }
    }
    unsafe fn round_ring(&self, x: i32, y: i32, color: u32) {
        unsafe {
            let old = SelectObject(self.dc, GetStockObject(NULL_BRUSH));
            let pen = CreatePen(PS_SOLID, 1, color);
            let op = SelectObject(self.dc, pen);
            Ellipse(self.dc, x - 11, y - 11, x + 11, y + 11);
            SelectObject(self.dc, old);
            SelectObject(self.dc, op);
            DeleteObject(pen);
        }
    }
    unsafe fn glyph(&self, r: R, s: &Settings, pack: &Pack, key: &str, phase: f32, _bg: u32) {
        unsafe {
            if let Some(path) = pack.paths.get(key) {
                let drawn = CURSORS.with(|cache| {
                    let mut cache = cache.borrow_mut();
                    if cache.len() >= 40 && !cache.contains_key(path) {
                        cache.clear();
                    }
                    let entry = cache
                        .entry(path.clone())
                        .or_insert_with(|| CursorImage::load(path));
                    if entry.last_check.elapsed().as_secs() >= 2 {
                        entry.last_check = Instant::now();
                        if entry.modified != std::fs::metadata(path).and_then(|m| m.modified()).ok()
                        {
                            *entry = CursorImage::load(path);
                        }
                    }
                    if entry.handle.is_null() {
                        return false;
                    }
                    let step = entry.frame(phase);
                    DrawIconEx(
                        self.dc,
                        r.0,
                        r.1,
                        entry.handle,
                        r.2,
                        r.3,
                        step,
                        null_mut(),
                        DI_NORMAL,
                    ) != 0
                        || DrawIconEx(
                            self.dc,
                            r.0,
                            r.1,
                            entry.handle,
                            r.2,
                            r.3,
                            0,
                            null_mut(),
                            DI_NORMAL,
                        ) != 0
                });
                if drawn {
                    return;
                }
            }
            // Render vectors at actual device resolution, including fractional DPI.
            let side = scaled(r.2, self.scale).max(1);
            let image = art::draw(key, side as u32, s, phase);
            self.blit(r, &image);
        }
    }
    unsafe fn blit(&self, r: R, image: &tiny_skia::Pixmap) {
        unsafe {
            let side = image.width() as i32;
            let data = image.data();
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = side;
            info.bmiHeader.biHeight = -side;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let dc = CreateCompatibleDC(self.dc);
            if dc.is_null() {
                return;
            }
            let mut bits = null_mut();
            let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if !bmp.is_null() && !bits.is_null() {
                let old = SelectObject(dc, bmp);
                // tiny-skia and AlphaBlend both use premultiplied alpha, with reversed RGB order.
                let pixels = std::slice::from_raw_parts_mut(bits.cast::<u8>(), data.len());
                pixels.copy_from_slice(data);
                for px in pixels.chunks_exact_mut(4) {
                    px.swap(0, 2);
                }
                AlphaBlend(
                    self.dc,
                    r.0,
                    r.1,
                    r.2,
                    r.3,
                    dc,
                    0,
                    0,
                    side,
                    side,
                    BLENDFUNCTION {
                        BlendOp: AC_SRC_OVER as u8,
                        BlendFlags: 0,
                        SourceConstantAlpha: 255,
                        AlphaFormat: AC_SRC_ALPHA as u8,
                    },
                );
                SelectObject(dc, old);
            }
            if !bmp.is_null() {
                DeleteObject(bmp);
            }
            DeleteDC(dc);
        }
    }
    unsafe fn slider(&self, r: R, label: &str, val: f32, min: f32, max: f32, display: &str) {
        unsafe {
            self.text(R(r.0 - 78, r.1, 76, r.3), label, 13, MUTED, false, DT_LEFT);
            let mid = r.1 + r.3 / 2;
            let x = r.0 + ((r.2 - 5) as f32 * ((val - min) / (max - min)).clamp(0., 1.)) as i32;
            self.line(r.0, mid, r.0 + r.2, mid, STROKE, 4);
            self.line(r.0, mid, x, mid, ACC, 4);
            self.ellipse(R(x - 5, mid - 5, 10, 10), ACC, ACC);
            self.text(
                R(r.0 + r.2 + 10, r.1, 53, r.3),
                display,
                13,
                ACC,
                true,
                DT_LEFT,
            );
        }
    }
}
#[derive(Clone, Debug)]
enum UpdateState {
    Idle,
    Checking,
    Current(Instant),
    Available(crate::updater::Release),
    Downloading,
    Ready(PathBuf),
    Error,
}
enum UpdateMsg {
    Checked(Result<Option<crate::updater::Release>, String>),
    Prepared(Result<PathBuf, String>),
}
fn role_rect(i: usize) -> R {
    R(
        300 + (i % 6) as i32 * 130,
        382 + (i / 6) as i32 * 59,
        124,
        54,
    )
}

const SETTINGS_BUTTON: R = R(577, 11, 145, 39);
const AUTO_UPDATE: R = R(810, 503, 253, 42);
const WHATS_NEW: R = R(582, 503, 210, 42);
const STARTUP: R = R(273, 503, 253, 42);
const UPDATE_BUTTON: R = R(736, 11, 226, 39);
const MINIMIZE_BUTTON: R = R(978, 7, 54, 49);
const CLOSE_BUTTON: R = R(1039, 7, 58, 49);
fn draggable_header(x: i32, y: i32, settings: bool) -> bool {
    R(0, 0, W, 62).hit(x, y)
        && (settings || !(LIBRARY.hit(x, y) || EXPORT.hit(x, y)))
        && ![
            SETTINGS_BUTTON,
            UPDATE_BUTTON,
            MINIMIZE_BUTTON,
            CLOSE_BUTTON,
        ]
        .iter()
        .any(|button| button.hit(x, y))
}

const LIBRARY: R = R(280, 11, 132, 39);
const EXPORT: R = R(424, 11, 138, 39);
const SIGNATURE: R = R(494, 575, 93, 32);
const TRY_CLICK: R = R(803, 101, 149, 28);
const CLICKS: [Click; 5] = [
    Click::Original,
    Click::Flash,
    Click::Ripple,
    Click::Sparks,
    Click::Off,
];
fn reaction_rect(i: usize) -> R {
    R(368 + i as i32 * 97, 695, 92, 32)
}
const EFFECTS: [R; 3] = [
    R(593, 575, 96, 32),
    R(695, 575, 68, 32),
    R(769, 575, 76, 32),
];
mod editor;
mod intake;
mod news;
mod palette;
mod profiles;
use intake::Intake;
use palette::{MIX, PICK, SWATCHES};
use profiles::{PROFILES, Profiles};
struct Studio {
    library_tab: LibraryTab,
    preview_click: Option<f32>,
    profiles: Profiles,
    editor: Option<editor::Editor>,
    intake: Option<Intake>,
    follow: bool,
    edit: Option<(u8, String)>,
    focus: Option<usize>,
    paused: Option<f32>,
    motion: Vec<(f32, f32, f32)>,
    settings: Settings,
    draft: Settings,
    packs: Vec<Pack>,
    chosen: usize,
    role: usize,
    scroll: usize,
    scroll_grab: Option<i32>,
    scale: u32,
    status: String,
    engine: Engine,
    active: bool,
    hover: (i32, i32),
    slider: Option<u8>,
    dragging: bool,
    picking: Option<[u8; 3]>,
    custom_colors: [u32; 16],
    hex: String,
    hex_edit: bool,
    clock: Instant,
    memory: Option<BackBuffer>,
    tray: NOTIFYICONDATAW,
    silent_check: bool,
    auto_download: bool,
    update_state: UpdateState,
    update_rx: Option<std::sync::mpsc::Receiver<UpdateMsg>>,
    settings_page: bool,
    autostart: bool,
    force_restore: bool,
}
struct BackBuffer {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
}
impl BackBuffer {
    unsafe fn new(screen: HDC, scale: u32) -> Self {
        unsafe {
            let dc = CreateCompatibleDC(screen);
            let bmp = CreateCompatibleBitmap(screen, scaled(W, scale), scaled(H, scale));
            let old = SelectObject(dc, bmp);
            Self { dc, bmp, old }
        }
    }
}
impl Drop for BackBuffer {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
impl Studio {
    fn new(s: Settings, active: bool) -> Self {
        let packs = model::catalog();
        let chosen = packs
            .iter()
            .position(|p| p.name == s.pack_name)
            .unwrap_or(0);
        let hex = fmt_hex(&s);
        let engine = Engine::start(Config::from(&s, active), false);
        Self {
            profiles: Profiles::load(),
            library_tab: LibraryTab::for_pack(chosen),
            preview_click: None,
            editor: None,
            intake: None,
            follow: true,
            edit: None,
            focus: None,
            paused: None,
            motion: vec![],
            settings: s.clone(),
            draft: s,
            packs,
            chosen,
            role: 0,
            scroll: chosen.saturating_sub(BUILTINS + ROWS - 1),
            scroll_grab: None,
            scale: 100,
            status: if active {
                "СХЕМА ПРИМЕНЕНА".into()
            } else {
                "ГОТОВ К НАСТРОЙКЕ".into()
            },
            engine,
            active,
            hover: (-1, -1),
            slider: None,
            dragging: false,
            picking: None,
            custom_colors: [0xffffff; 16],
            hex,
            hex_edit: false,
            clock: Instant::now(),
            memory: None,
            tray: unsafe { zeroed() },
            silent_check: false,
            auto_download: false,
            update_state: UpdateState::Idle,
            update_rx: None,
            settings_page: false,
            autostart: model::autostart_enabled(),
            force_restore: false,
        }
    }
    fn submit_edit(&mut self, mode: u8, input: &str) -> Res<()> {
        let name = input.trim();
        if name.is_empty() {
            return Ok(());
        }
        if mode == 0 {
            let i = self
                .packs
                .iter()
                .position(|p| p.name.to_lowercase().contains(&name.to_lowercase()))
                .ok_or("Набор не найден")?;
            self.select_pack(i);
            self.scroll = i.saturating_sub(BUILTINS + ROWS - 1);
            return Ok(());
        }
        if self.packs.iter().any(|p| p.name.eq_ignore_ascii_case(name)) {
            return Err("Имя уже используется".into());
        }
        if mode == 1 {
            let path = model::app_dir().join(format!("Preset-{}.zip", model::now_id()));
            model::export_zip(&path, &self.draft, self.pack())?;
            let result = model::import(&path, "Arrow", None);
            let _ = std::fs::remove_file(path);
            let saved = result?;
            model::edit_pack(&saved.name, Some(name))?;
        } else {
            model::edit_pack(&self.pack().name, Some(name))?;
        }
        self.refresh_catalog(name);
        self.select_pack(self.chosen);
        self.status = "Набор сохранён".into();
        Ok(())
    }
    unsafe fn library(&mut self, hwnd: HWND) {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            let editable =
                self.pack().kind == "ИМПОРТ" && self.pack().name != self.settings.pack_name;
            for (i, label) in [
                "Найти набор…",
                "Сохранить копию…",
                "Переименовать…",
                "Убрать из библиотеки",
            ]
            .iter()
            .enumerate()
            {
                AppendMenuW(
                    menu,
                    if i >= 2 && !editable {
                        MF_GRAYED
                    } else {
                        MF_STRING
                    },
                    i + 1,
                    wide(crate::language::label(label, self.settings.english)).as_ptr(),
                );
            }
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(
                menu,
                if self.profiles.favorite(self.pack()) {
                    MF_CHECKED
                } else {
                    MF_STRING
                },
                5,
                wide(if self.settings.english {
                    "Pin to tray menu"
                } else {
                    "В избранное в трее"
                })
                .as_ptr(),
            );
            let mut pt = POINT {
                x: scaled(LIBRARY.0, self.scale),
                y: scaled(52, self.scale),
            };
            ClientToScreen(hwnd, &mut pt);
            let id = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_NONOTIFY,
                pt.x,
                pt.y,
                0,
                hwnd,
                null(),
            );
            DestroyMenu(menu);
            if (1..=3).contains(&id) {
                self.edit = Some((id as u8 - 1, String::new()));
                self.hex_edit = false;
                self.focus = None;
            }
            if id == 5 {
                if let Err(e) = self.profiles.toggle(&self.packs[self.chosen]) {
                    self.error(hwnd, e)
                }
            }
            if id == 4
                && editable
                && MessageBoxW(
                    hwnd,
                    wide(&format!(
                        "Убрать «{}» из библиотеки? Файлы останутся на диске.",
                        self.pack().name
                    ))
                    .as_ptr(),
                    wide("CursorFlux").as_ptr(),
                    MB_YESNO | MB_DEFBUTTON2,
                ) == IDYES
            {
                match model::edit_pack(&self.pack().name, None) {
                    Ok(()) => {
                        self.refresh_catalog("ION");
                        self.select_pack(0)
                    }
                    Err(e) => self.error(hwnd, e),
                }
            }
        }
    }
    fn try_click(&mut self) {
        self.role = 0;
        self.paused = None;
        self.preview_click = Some(self.clock.elapsed().as_secs_f32());
    }
    fn reactions(&self) -> impl Iterator<Item = (Click, R, &'static str)> {
        let custom = self
            .draft
            .kind()
            .filter(|_| self.draft.effect_orbit.is_none() || !self.draft.trail_enabled)
            .map(Kind::reaction)
            .or_else(|| self.draft.has_pulse().then_some("Пульс"));
        CLICKS
            .into_iter()
            .enumerate()
            .filter_map(move |(i, click)| {
                let label = match click {
                    Click::Original => custom?,
                    Click::Flash => "Вспышка",
                    Click::Ripple => "Волна",
                    Click::Sparks => "Искры",
                    Click::Off => "Выкл",
                };
                let rect = if custom.is_some() {
                    reaction_rect(i)
                } else {
                    R(368 + (i as i32 - 1) * 121, 695, 116, 32)
                };
                Some((click, rect, label))
            })
    }
    fn targets(&self) -> Vec<R> {
        let mut v = vec![SETTINGS_BUTTON, UPDATE_BUTTON];
        if self.settings_page {
            v.extend([
                PROFILES,
                R(891, 96, 169, 40),
                R(698, 316, 365, 45),
                STARTUP,
                WHATS_NEW,
                AUTO_UPDATE,
            ]);
            for i in 0..6 {
                v.push(R(490 + i * 95, 631, 88, 37));
            }
        } else {
            v.extend([LIBRARY, EXPORT]);
            v.extend(TABS);
            if self.library_tab == LibraryTab::Installed {
                for i in 0..ROWS {
                    if self.scroll + i + BUILTINS < self.packs.len() {
                        v.push(row(i))
                    }
                }
            } else {
                v.extend(self.library_tab.indices().map(tile));
            }
            v.extend([R(40, 447, 111, 36), R(156, 447, 112, 36), PREVIEW]);
            for i in 0..17 {
                v.push(role_rect(i))
            }
            v.extend([editor::OPEN, R(934, 319, 152, 34)]);
            if self.draft.kind().is_some() {
                v.push(SIGNATURE)
            }
            v.extend(EFFECTS);
            v.extend(self.reactions().map(|(_, r, _)| r));
            if self.role == 0 && self.draft.reaction() != Click::Off {
                v.push(TRY_CLICK);
            }
            v.extend([R(872, 618, 214, 31), R(872, 656, 214, 31)]);
            if !ROLES.iter().all(|r| self.pack().paths.contains_key(r.key)) {
                if self.draft.classic().is_some() {
                    v.push(RESET_COLOR);
                } else {
                    for i in 0..4 {
                        v.push(R(40 + i % 2 * 115, 558 + i / 2 * 35, 109, 31));
                    }
                }
                for i in 0..SWATCHES as i32 {
                    v.push(R(40 + i * 37, 660, 31, 31));
                }
                v.extend([MIX, PICK, R(40, 698, 148, 30), R(195, 698, 73, 30)]);
            }
            for r in [
                SLIDER_SIZE,
                SLIDER_LENGTH,
                SLIDER_WIDTH,
                SLIDER_SMOOTH,
                SLIDER_RESPONSE,
                SLIDER_CLICK,
            ] {
                if self.slider_at(r.0, r.1).is_some()
                    && !v.iter().any(|old| old.0 == r.0 && old.1 == r.1)
                {
                    v.push(r)
                }
            }
            if self.draft != self.settings {
                v.push(R(872, 696, 214, 31));
            }
            v.push(R(752, 770, 109, 41));
        }
        v.extend(self.hints().into_iter().map(|h| h.0));
        v.extend([R(24, 766, 260, 49), R(872, 766, 214, 49)]);
        v
    }
    fn pack(&self) -> &Pack {
        &self.packs[self.chosen]
    }
    fn select_pack(&mut self, i: usize) {
        if i >= self.packs.len() {
            return;
        }
        let same = self.chosen == i;
        self.chosen = i;
        self.library_tab = LibraryTab::for_pack(i);
        self.role = 0;
        self.preview_click = None;
        self.paused = None;
        self.motion.clear();
        let was_kind = self.draft.kind().is_some() || self.draft.classic().is_some();
        self.draft.effect_orbit = None;
        if let Some(mut style) = self.pack().preset.clone() {
            style.english = self.settings.english;
            style.enabled = self.settings.enabled;
            style.auto_update = self.settings.auto_update;
            style.keep_default = self.settings.keep_default;
            style.ui_scale = self.settings.ui_scale;
            style.pack_id = self.pack().id.clone();
            style.pack_name = self.pack().name.clone();
            let mut clicks = self.draft.clicks.clone();
            clicks.remove(&style.scheme);
            if let Some(value) = style.clicks.get(&style.scheme) {
                clicks.insert(style.scheme.clone(), *value);
            }
            style.clicks = clicks;
            let mut hidden = self.draft.no_trail.clone();
            hidden.remove(&style.scheme);
            if style.no_trail.contains(&style.scheme) {
                hidden.insert(style.scheme.clone());
            }
            style.no_trail = hidden;
            self.draft = style;
            self.hex = fmt_hex(&self.draft);
            self.hex_edit = false;
            self.status = "Набор загружен для просмотра".into();
            return;
        }
        self.draft.pack_id = self.pack().id.clone();
        self.draft.pack_name = self.pack().name.clone();
        if i < BUILTINS {
            self.draft.scheme = self.pack().name.clone();
            if self.draft.plain_arrow() {
                if let Some(classic) = self.draft.classic().filter(|_| !same) {
                    self.color(classic.color());
                }
                self.draft.select_no_trail();
            } else {
                if let Some(kind) = self.draft.kind().filter(|_| !same) {
                    let [_, r, g, b] = kind.accent().to_be_bytes();
                    self.color([r, g, b]);
                } else if was_kind && !same {
                    self.color(COLORS[0]);
                }
                self.draft.trail_enabled = true;
            }
        } else {
            self.draft.scheme = "SYSTEM".into();
            self.draft.trail_enabled = self.draft.plain_arrow()
                && self
                    .draft
                    .clicks
                    .get("SYSTEM")
                    .is_some_and(|c| *c != Click::Off);
        }
        self.status = "НАСТРОЙ КУРСОР И ПРИМЕНИ".into();
    }
    fn cycle(&mut self) {
        let k = ROLES[self.role].key;
        if self.role == 0 && (self.draft.kind().is_some() || self.draft.classic().is_some()) {
            return;
        }
        if self.pack().paths.contains_key(k) {
            self.status = "У ФАЙЛА СВОЯ ФОРМА".into();
            return;
        }
        let i = STYLES
            .iter()
            .position(|s| *s == self.draft.style(k))
            .unwrap_or(0);
        self.draft
            .overrides
            .insert(k.into(), STYLES[(i + 1) % 4].into());
    }
    fn refresh_catalog(&mut self, name: &str) {
        CURSORS.with(|cache| cache.borrow_mut().clear());
        self.packs = model::catalog();
        self.chosen = self.packs.iter().position(|p| p.name == name).unwrap_or(0);
        self.library_tab = LibraryTab::for_pack(self.chosen);
        self.scroll = self.chosen.saturating_sub(BUILTINS + ROWS - 1);
    }
    fn undo(&mut self) {
        self.draft = self.settings.clone();
        self.chosen = self
            .packs
            .iter()
            .position(|p| p.name == self.draft.pack_name)
            .unwrap_or(0);
        self.library_tab = LibraryTab::for_pack(self.chosen);
        self.scroll = self.chosen.saturating_sub(BUILTINS + ROWS - 1);
        self.hex = fmt_hex(&self.draft);
        self.hex_edit = false;
        self.status = "Изменения отменены".into();
    }
    fn sync_motion(&mut self) {
        self.profiles.refresh(true);
        let cfg = self.profiles.effective(&self.settings);
        let running = self.active && !self.profiles.paused;
        self.engine.update(&cfg, running);
    }
    fn apply(&mut self) -> Res<()> {
        if self.hex_edit {
            self.accept_hex();
            if self.hex_edit {
                return Err("Проверьте HEX".into());
            }
        }
        let mut next = self.draft.clone();
        next.enabled = true;
        if self.pack().name != next.pack_name {
            return Err("Выберите доступный набор".into());
        }
        self.engine.update(&self.settings, false);
        let result = model::apply_with(&next, self.pack(), || next.save());
        if result.is_ok() {
            self.settings = next.clone();
            self.draft = next;
            self.active = true;
            self.status = "Схема применена".into();
        }
        self.sync_motion();
        result.map(|_| ())
    }
    fn reset(&mut self, persist: bool) -> Res<()> {
        self.engine.update(&self.settings, false);
        if let Err(e) = model::restore() {
            self.sync_motion();
            return Err(e);
        }
        self.active = false;
        if persist {
            self.settings.enabled = false;
            self.draft.enabled = false;
            self.settings.keep_default = false;
            self.draft.keep_default = false;
            self.settings.save()?;
        }
        self.status = "СИСТЕМНЫЙ КУРСОР ВОССТАНОВЛЕН".into();
        Ok(())
    }
    fn finish_exit(&mut self) {
        self.engine.update(&self.settings, false);
        if self.active
            && model::should_restore_on_exit(self.settings.keep_default, self.force_restore)
        {
            if let Err(e) = model::restore() {
                crate::updater::error_message(&format!(
                    "Не удалось восстановить курсоры. Повторите --restore. {e}"
                ));
            }
        }
        self.active = false;
    }
    fn color(&mut self, c: [u8; 3]) {
        self.draft.accent =
            (0xff000000u32 | ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32) as i32;
        self.hex = fmt_hex(&self.draft);
        self.hex_edit = false;
    }
    fn accept_hex(&mut self) {
        let h = self.hex.trim_start_matches('#');
        if h.len() == 6 {
            if let Ok(v) = u32::from_str_radix(h, 16) {
                self.color([(v >> 16) as u8, (v >> 8) as u8, v as u8]);
                return;
            }
        }
        self.status = "ЦВЕТ: ВПИШИ 6 ЗНАКОВ HEX".into();
    }
    unsafe fn render(&mut self, hwnd: HWND) {
        unsafe {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            if self.memory.is_none() {
                self.memory = Some(BackBuffer::new(dc, self.scale));
            }
            let c = Canvas {
                english: self.settings.english,
                dc: self.memory.as_ref().unwrap().dc,
                scale: self.scale,
            };
            let rc = ps.rcPaint;
            let pr = pixel_rect(PREVIEW, self.scale);
            let saved = SaveDC(c.dc);
            map_canvas(c.dc, self.scale);
            let area = pixel_rect(editor::PREVIEW_AREA, self.scale);
            if let Some(ed) = &self.editor
                && rc.left >= area.left
                && rc.top >= area.top
                && rc.right <= area.right
                && rc.bottom <= area.bottom
            {
                ed.draw_preview(&c);
            } else if self.editor.is_none()
                && self.intake.is_none()
                && !self.settings_page
                && rc.left >= pr.left
                && rc.top >= pr.top
                && rc.right <= pr.right
                && rc.bottom <= pr.bottom
            {
                self.draw_preview(&c);
            } else {
                self.draw_all(&c);
                if self.editor.is_none() {
                    self.draw_hints(&c);
                }
            }
            if let Some((mode, input)) = &self.edit {
                c.round(R(286, 301, 538, 211), 18, PANEL, ACC);
                c.text(
                    R(315, 315, 470, 40),
                    ["Поиск в библиотеке", "Сохранить копию", "Новое имя набора"][*mode as usize],
                    21,
                    TEXT,
                    true,
                    DT_LEFT,
                );
                c.round(R(315, 370, 480, 48), 8, BG, ACC);
                c.text(
                    R(329, 370, 450, 48),
                    &format!("{input}│"),
                    17,
                    TEXT,
                    false,
                    DT_LEFT,
                );
                c.button(R(315, 445, 130, 40), "Отмена", false, false, false);
                c.button(
                    R(615, 445, 180, 40),
                    if *mode == 0 {
                        "Найти"
                    } else {
                        "Сохранить"
                    },
                    false,
                    true,
                    false,
                );
            }
            if let Some(r) = self.focus.and_then(|i| self.targets().get(i).copied()) {
                let brush = CreateSolidBrush(ACC);
                FrameRect(c.dc, &R(r.0 - 2, r.1 - 2, r.2 + 4, r.3 + 4).rect(), brush);
                DeleteObject(brush);
            }
            RestoreDC(c.dc, saved);
            BitBlt(
                dc,
                rc.left,
                rc.top,
                rc.right - rc.left,
                rc.bottom - rc.top,
                c.dc,
                rc.left,
                rc.top,
                SRCCOPY,
            );
            EndPaint(hwnd, &ps);
        }
    }
    unsafe fn draw_all(&self, c: &Canvas) {
        unsafe {
            c.fill(R(0, 0, W, H), BG);
            c.round(R(0, 0, W, H), 20, BG, STROKE);
            if let Some(ed) = &self.editor {
                ed.draw(c);
                return;
            }
            if let Some(view) = &self.intake {
                view.draw(c, &self.draft);
                return;
            }
            // Integrated window chrome: generous target sizes, real strokes for window icons.
            c.ellipse(R(22, 16, 24, 24), SELECT, ACC);
            c.text(R(23, 14, 23, 26), "➤", 15, ACC, true, DT_CENTER);
            c.text(R(56, 7, 130, 42), "CursorFlux", 20, TEXT, true, DT_LEFT);
            c.text(
                R(189, 8, 194, 41),
                &format!("v{}", crate::updater::VERSION),
                12,
                MUTED,
                false,
                DT_LEFT,
            );
            if !self.settings_page {
                c.button(
                    LIBRARY,
                    "Мои наборы",
                    false,
                    false,
                    LIBRARY.hit(self.hover.0, self.hover.1),
                );
                c.button(
                    EXPORT,
                    "Экспорт ZIP",
                    false,
                    false,
                    EXPORT.hit(self.hover.0, self.hover.1),
                );
            }
            c.button(
                SETTINGS_BUTTON,
                if self.settings_page {
                    "Назад"
                } else {
                    "⚙ Настройки"
                },
                self.settings_page,
                false,
                SETTINGS_BUTTON.hit(self.hover.0, self.hover.1),
            );
            c.button(
                UPDATE_BUTTON,
                &self.update_label(),
                matches!(self.update_state, UpdateState::Available(_)),
                false,
                UPDATE_BUTTON.hit(self.hover.0, self.hover.1),
            );
            for (r, close) in [(MINIMIZE_BUTTON, false), (CLOSE_BUTTON, true)] {
                let hover = r.hit(self.hover.0, self.hover.1);
                c.round(
                    r,
                    11,
                    if hover && close {
                        rgb(83, 38, 47)
                    } else if hover {
                        TILE
                    } else {
                        BG
                    },
                    if hover { STROKE } else { BG },
                );
                let x = r.0 + r.2 / 2;
                let y = r.1 + r.3 / 2;
                if close {
                    c.line(
                        x - 7,
                        y - 7,
                        x + 7,
                        y + 7,
                        if hover { TEXT } else { MUTED },
                        2,
                    );
                    c.line(
                        x - 7,
                        y + 7,
                        x + 7,
                        y - 7,
                        if hover { TEXT } else { MUTED },
                        2,
                    );
                } else {
                    c.line(
                        x - 8,
                        y + 5,
                        x + 8,
                        y + 5,
                        if hover { TEXT } else { MUTED },
                        2,
                    );
                }
            }
            c.line(24, 62, 1086, 62, STROKE, 1);
            if self.settings_page {
                self.draw_settings(c);
                return;
            }
            // Keep the entire built-in collection reachable without scrolling.
            c.round(R(24, 80, 260, 660), 18, PANEL, STROKE);
            c.text(R(40, 91, 224, 33), "Библиотека", 21, TEXT, true, DT_LEFT);
            for (i, r) in TABS.iter().enumerate() {
                c.button(
                    *r,
                    ["Живые", "Классика", "Схемы"][i],
                    self.library_tab == TAB_IDS[i],
                    false,
                    r.hit(self.hover.0, self.hover.1),
                );
            }
            if self.library_tab == LibraryTab::Classic {
                for i in self.library_tab.indices() {
                    let style = crate::classic::ALL[i - ANIMATED];
                    let r = tile(i);
                    let active = self.chosen == i;
                    let bg = if active {
                        SELECT
                    } else if r.hit(self.hover.0, self.hover.1) {
                        STROKE
                    } else {
                        TILE
                    };
                    c.round(r, 11, bg, if active { ACC } else { bg });
                    let sample = style.settings();
                    let light = rgb(227, 232, 241);
                    let dark = rgb(15, 19, 27);
                    for (x, color) in [(r.0 + 6, light), (r.0 + 57, dark)] {
                        c.round(R(x, r.1 + 6, 48, 48), 7, color, color);
                        c.glyph(
                            R(x + 12, r.1 + 13, 42, 42),
                            &sample,
                            &self.packs[i],
                            "Arrow",
                            0.,
                            color,
                        );
                    }
                    c.text(
                        R(r.0, r.1 + 55, r.2, 28),
                        style.name(),
                        13,
                        if active { ACC } else { TEXT },
                        true,
                        DT_CENTER,
                    );
                }
            } else if self.library_tab == LibraryTab::Motion {
                for (i, pack) in self.packs.iter().take(ANIMATED).enumerate() {
                    let r = tile(i);
                    let selected = i == self.chosen;
                    let hovered = r.hit(self.hover.0, self.hover.1);
                    let style = Kind::from(&pack.name);
                    let accent =
                        style.map_or(if i == 0 { 0x48e0d0 } else { 0xb68fff }, Kind::accent);
                    let [_, red, green, blue] = accent.to_be_bytes();
                    let col = rgb(red, green, blue);
                    let bg = if selected {
                        SELECT
                    } else if hovered {
                        STROKE
                    } else {
                        TILE
                    };
                    c.round(r, 10, bg, if selected { col } else { bg });
                    let icon = Settings {
                        scheme: pack.name.clone(),
                        accent: (accent | 0xff000000) as i32,
                        ..Default::default()
                    };
                    c.glyph(R(r.0 + 5, r.1 + 6, 29, 29), &icon, pack, "Arrow", 0., bg);
                    if i == 1 {
                        c.round_ring(r.0 + 19, r.1 + 20, col);
                    }
                    c.text(
                        R(r.0 + 38, r.1, 71, r.3),
                        &pack.name,
                        13,
                        if selected { col } else { TEXT },
                        true,
                        DT_LEFT,
                    );
                }
            } else {
                for n in 0..ROWS {
                    let i = BUILTINS + self.scroll + n;
                    let Some(pack) = self.packs.get(i) else { break };
                    let r = row(n);
                    let active = i == self.chosen;
                    if active || r.hit(self.hover.0, self.hover.1) {
                        let color = if active { SELECT } else { TILE };
                        c.round(r, 8, color, color);
                    }
                    c.text(
                        R(r.0 + 8, r.1, r.2 - 12, r.3),
                        &pack.name,
                        13,
                        if active { ACC } else { TEXT },
                        active,
                        DT_LEFT,
                    );
                }
                if self.packs.len() > BUILTINS + ROWS {
                    let (y, h) = scroll_thumb(self.packs.len(), self.scroll);
                    c.round(R(260, SCROLL_TRACK.1, 7, SCROLL_TRACK.3), 7, STROKE, STROKE);
                    let color = if self.scroll_grab.is_some()
                        || SCROLL_TRACK.hit(self.hover.0, self.hover.1)
                    {
                        ACC
                    } else {
                        MUTED
                    };
                    c.round(R(257, y, 12, h), 9, color, color);
                }
            }
            c.button(
                R(40, 447, 111, 36),
                "+ Файл / ZIP",
                false,
                false,
                R(40, 447, 111, 36).hit(self.hover.0, self.hover.1),
            );
            c.button(
                R(156, 447, 112, 36),
                "Папка",
                false,
                false,
                R(156, 447, 112, 36).hit(self.hover.0, self.hover.1),
            );
            c.text(
                R(40, 488, 228, 28),
                "↻  Обновить список",
                13,
                ACC,
                true,
                DT_CENTER,
            );
            c.line(40, 522, 268, 522, STROKE, 1);
            let fixed = ROLES.iter().all(|r| self.pack().paths.contains_key(r.key));
            if fixed {
                c.text(
                    R(40, 530, 228, 28),
                    "ФАЙЛЫ НАБОРА",
                    12,
                    MUTED,
                    true,
                    DT_LEFT,
                );
                c.text(
                    R(40, 566, 228, 30),
                    "17 из 17 указателей",
                    18,
                    TEXT,
                    true,
                    DT_LEFT,
                );
                c.text(
                    R(40, 610, 228, 24),
                    "Для замены выберите роль",
                    14,
                    MUTED,
                    false,
                    DT_LEFT,
                );
                c.text(
                    R(40, 634, 228, 24),
                    "и нажмите «Импорт в роль».",
                    14,
                    MUTED,
                    false,
                    DT_LEFT,
                );
            } else {
                if self.draft.classic().is_some() {
                    c.text(
                        R(40, 530, 228, 28),
                        "Остальные указатели",
                        14,
                        TEXT,
                        true,
                        DT_LEFT,
                    );
                    c.text(
                        R(40, 557, 228, 24),
                        "Стандартная схема Windows",
                        13,
                        MUTED,
                        false,
                        DT_LEFT,
                    );
                    c.button(
                        RESET_COLOR,
                        "Цвет по умолчанию",
                        false,
                        false,
                        RESET_COLOR.hit(self.hover.0, self.hover.1),
                    );
                } else {
                    c.text(
                        R(40, 530, 228, 24),
                        if self.draft.kind().is_some() {
                            "ФОРМА ДРУГИХ РОЛЕЙ"
                        } else {
                            "ФОРМА"
                        },
                        11,
                        MUTED,
                        true,
                        DT_LEFT,
                    );
                    for (i, t) in STYLES.iter().enumerate() {
                        let r = R(
                            40 + (i % 2) as i32 * 115,
                            558 + (i / 2) as i32 * 35,
                            109,
                            31,
                        );
                        let chosen = self.draft.shape == *t;
                        let color = if chosen { ACC } else { MUTED };
                        let bg = if chosen { SELECT } else { PANEL };
                        c.round(r, 7, bg, if chosen { ACC } else { STROKE });
                        c.text(r, t, 13, color, chosen, DT_CENTER);
                    }
                }
                c.text(
                    R(40, 635, 228, 19),
                    if self.draft.classic().is_some_and(Classic::accent_only) {
                        "ЦВЕТ ДЕТАЛИ"
                    } else {
                        "ЦВЕТ"
                    },
                    11,
                    MUTED,
                    true,
                    DT_LEFT,
                );
                self.palette(c);
            }
            // The hero preview takes the visual lead instead of a wall of boxes.
            c.round(R(300, 80, 786, 220), 18, PANEL, STROKE);
            let color = self.draft.rgb();
            let highlight = rgb(color[0], color[1], color[2]);
            c.text(
                R(322, 94, 205, 23),
                "ВЫБРАННЫЙ НАБОР",
                11,
                MUTED,
                true,
                DT_LEFT,
            );
            let name = &self.pack().name;
            let name_size = if name.chars().count() > 17 {
                18
            } else if name.chars().count() > 10 {
                23
            } else {
                32
            };
            c.text(R(322, 118, 217, 46), name, name_size, TEXT, true, DT_LEFT);
            let desc = if let Some(k) = self.draft.classic() {
                k.caption()
            } else if let Some(k) = self.draft.kind() {
                k.description()
            } else if self.draft.scheme == "ORBIT" {
                "Точка + инерционное кольцо"
            } else if self.draft.scheme == "ION" {
                "Минималистичная стрелка"
            } else {
                "Нативная схема Windows"
            };
            c.text(R(322, 166, 224, 34), desc, 13, MUTED, false, DT_LEFT);
            c.line(322, 212, 532, 212, STROKE, 1);
            if self.draft.scheme == "SYSTEM" {
                c.text(
                    R(322, 218, 214, 34),
                    "Оригинальные файлы",
                    15,
                    TEXT,
                    true,
                    DT_LEFT,
                );
            } else {
                c.ellipse(R(322, 230, 9, 9), highlight, highlight);
                c.text(
                    R(339, 218, 191, 34),
                    &format!(
                        "{}  /  {} px",
                        fmt_hex(&self.draft),
                        self.draft.pointer_size
                    ),
                    15,
                    TEXT,
                    true,
                    DT_LEFT,
                );
            }
            c.text(
                R(322, 253, 213, 25),
                if self.draft != self.settings {
                    "●  Есть изменения"
                } else if self.active {
                    "●  Схема активна"
                } else {
                    "○  Предпросмотр"
                },
                12,
                if self.active { ACC } else { MUTED },
                false,
                DT_LEFT,
            );
            self.draw_preview(c);
            // Flat icon grid: only the selected/hovered role has a surface.
            c.text(R(300, 312, 300, 35), "Указатели", 22, TEXT, true, DT_LEFT);
            c.text(
                R(300, 347, 498, 25),
                &format!(
                    "{}  ·  {}  /  17",
                    crate::language::label(ROLES[self.role].hint, c.english),
                    self.role + 1
                ),
                13,
                MUTED,
                false,
                DT_LEFT,
            );
            if !(self.role == 0 && (self.draft.kind().is_some() || self.draft.classic().is_some()))
                && !self.pack().paths.contains_key(ROLES[self.role].key)
            {
                c.button(R(800, 319, 128, 34), "Форма", false, false, false);
            }
            c.button(
                editor::OPEN,
                if c.english {
                    "Editor"
                } else {
                    "Редактор"
                },
                false,
                false,
                editor::OPEN.hit(self.hover.0, self.hover.1),
            );
            c.button(R(934, 319, 152, 34), "Импорт в роль", false, false, false);
            for (i, r) in ROLES.iter().enumerate() {
                let rect = role_rect(i);
                let active = i == self.role;
                let hover = rect.hit(self.hover.0, self.hover.1);
                let bg = if active {
                    SELECT
                } else if hover {
                    TILE
                } else {
                    BG
                };
                if active || hover {
                    c.round(rect, 9, bg, if active { ACC } else { bg });
                }
                c.glyph(
                    R(rect.0 + 6, rect.1 + 8, 35, 35),
                    &self.draft,
                    self.pack(),
                    r.key,
                    0.,
                    bg,
                );
                c.text(
                    R(rect.0 + 43, rect.1 + 3, rect.2 - 44, 23),
                    r.label,
                    13,
                    if active { ACC } else { TEXT },
                    active,
                    DT_LEFT,
                );
                c.text(
                    R(rect.0 + 43, rect.1 + 27, rect.2 - 44, 19),
                    if self.pack().paths.contains_key(r.key) {
                        if self.pack().kind == "КЛАССИКА" {
                            "Windows"
                        } else {
                            "Файл"
                        }
                    } else {
                        if i == 0 {
                            self.draft
                                .classic()
                                .map(Classic::name)
                                .or_else(|| self.draft.kind().map(Kind::name))
                                .unwrap_or_else(|| self.draft.style(r.key))
                        } else {
                            self.draft.style(r.key)
                        }
                    },
                    11,
                    MUTED,
                    false,
                    DT_LEFT,
                );
            }
            c.line(300, 566, 1086, 566, STROKE, 1);
            c.text(
                R(300, 579, 400, 29),
                "Движение и размер",
                17,
                TEXT,
                true,
                DT_LEFT,
            );
            let signature = self.draft.signature();
            if self.draft.kind().is_some() {
                c.button(
                    SIGNATURE,
                    "Оригинал",
                    signature.is_some() && !self.draft.without_trail(),
                    false,
                    SIGNATURE.hit(self.hover.0, self.hover.1),
                );
            }
            c.text(R(300, 695, 65, 32), "Клик", 14, TEXT, true, DT_LEFT);
            for (choice, r, label) in self.reactions() {
                c.button(
                    r,
                    label,
                    self.draft.reaction() == choice,
                    false,
                    r.hit(self.hover.0, self.hover.1),
                );
            }
            let orbit = self.draft.orbit();
            for (i, r) in EFFECTS.iter().enumerate() {
                c.button(
                    *r,
                    ["Без следа", "След", "Кольцо"][i],
                    (signature.is_none() || self.draft.without_trail())
                        && i == if !self.draft.trail_enabled || self.draft.without_trail() {
                            0
                        } else if orbit {
                            2
                        } else {
                            1
                        },
                    false,
                    r.hit(self.hover.0, self.hover.1),
                );
            }
            let effect = self.draft.trail_enabled && !self.draft.without_trail();
            if !effect {
                c.text(
                    R(300, 655, 550, 25),
                    "Выберите анимацию клика или оставьте её выключенной.",
                    14,
                    MUTED,
                    false,
                    DT_LEFT,
                );
            }
            if !fixed {
                c.slider(
                    SLIDER_SIZE,
                    "Размер",
                    self.draft.pointer_size as f32,
                    12.,
                    26.,
                    &format!("{} px", self.draft.pointer_size),
                );
            } else {
                c.text(
                    R(300, 618, 300, 25),
                    "Размер задан файлами",
                    14,
                    MUTED,
                    false,
                    DT_LEFT,
                );
            }
            if effect && !orbit && signature.is_none() {
                c.slider(
                    SLIDER_SMOOTH,
                    "Сглаж.",
                    self.draft.smoothness as f32,
                    1.,
                    4.,
                    &format!("{}/4", self.draft.smoothness),
                );
                c.slider(
                    SLIDER_LENGTH,
                    "След, мс",
                    self.draft.trail_milliseconds as f32,
                    70.,
                    330.,
                    &self.draft.trail_milliseconds.to_string(),
                );
            }
            if signature.is_some() || self.draft.plain_arrow() {
                if self.slider_at(SLIDER_LENGTH.0, SLIDER_LENGTH.1).is_some() {
                    c.slider(
                        SLIDER_LENGTH,
                        "След, мс",
                        self.draft.trail_milliseconds as f32,
                        70.,
                        330.,
                        &self.draft.trail_milliseconds.to_string(),
                    );
                }
                if self.draft.reaction() != Click::Off {
                    c.slider(
                        SLIDER_CLICK,
                        "Клик, мс",
                        self.draft.click_ms as f32,
                        150.,
                        650.,
                        &self.draft.click_ms.to_string(),
                    );
                }
            }
            if effect && self.slider_at(SLIDER_WIDTH.0, SLIDER_WIDTH.1).is_some() {
                c.slider(
                    SLIDER_WIDTH,
                    "Толщина",
                    self.draft.trail_width,
                    1.2,
                    5.,
                    &format!("{:.1}", self.draft.trail_width),
                );
            }
            if effect && orbit {
                c.slider(
                    SLIDER_RESPONSE,
                    "ORBIT, мс",
                    self.draft.orbit_response as f32,
                    12.,
                    65.,
                    &self.draft.orbit_response.to_string(),
                );
            }
            c.button(
                R(872, 618, 214, 31),
                if self.follow {
                    "За мышью"
                } else {
                    "Автодвижение"
                },
                self.follow,
                false,
                false,
            );
            c.button(
                R(872, 656, 214, 31),
                if self.draft.suspend_fullscreen {
                    "Пауза в играх: вкл"
                } else {
                    "Пауза в играх: выкл"
                },
                self.draft.suspend_fullscreen,
                false,
                false,
            );
            if self.draft != self.settings {
                c.button(
                    R(872, 696, 214, 31),
                    "Отменить изменения",
                    false,
                    false,
                    R(872, 696, 214, 31).hit(self.hover.0, self.hover.1),
                );
            }
            c.line(24, 750, 1086, 750, STROKE, 1);
            c.button(
                R(24, 766, 260, 49),
                "Вернуть системный курсор",
                false,
                false,
                false,
            );
            c.text(
                R(300, 766, 443, 25),
                if self.profiles.paused {
                    if c.english {
                        "Effects paused"
                    } else {
                        "Эффекты на паузе"
                    }
                } else {
                    &self.status
                },
                12,
                ACC,
                true,
                DT_LEFT,
            );
            c.text(
                R(300, 792, 443, 19),
                if self.draft.scheme == "SYSTEM" || !self.draft.trail_enabled {
                    "Изменения вступят в силу после применения."
                } else {
                    "Для анимаций оставьте CursorFlux в трее."
                },
                11,
                MUTED,
                false,
                DT_LEFT,
            );
            c.button(R(752, 770, 109, 41), "Выйти", false, false, false);
            c.button(R(872, 766, 214, 49), "ПРИМЕНИТЬ", false, true, false);
        }
    }
    unsafe fn draw_settings(&self, c: &Canvas) {
        unsafe {
            c.button(
                PROFILES,
                if c.english {
                    "Motion profiles"
                } else {
                    "Профили движения"
                },
                false,
                false,
                PROFILES.hit(self.hover.0, self.hover.1),
            );
            c.button(
                R(891, 96, 169, 40),
                if c.english {
                    "Русский"
                } else {
                    "English"
                },
                false,
                false,
                false,
            );
            c.text(
                R(28, 85, 1010, 55),
                "Настройки приложения",
                30,
                TEXT,
                true,
                DT_LEFT,
            );
            c.text(
                R(30, 143, 1000, 30),
                "Схема Windows и запуск приложения — независимые настройки.",
                15,
                MUTED,
                false,
                DT_LEFT,
            );
            c.round(R(24, 194, 1062, 180), 18, PANEL, STROKE);
            c.text(
                R(46, 211, 780, 35),
                "Курсор по умолчанию",
                23,
                TEXT,
                true,
                DT_LEFT,
            );
            c.text(
                R(46, 250, 990, 29),
                if self.settings.keep_default {
                    "Выбранные указатели останутся после выхода из CursorFlux."
                } else {
                    "После выхода вернутся прежние указатели Windows."
                },
                15,
                MUTED,
                false,
                DT_LEFT,
            );
            c.text(R(46,279,990,29),"При полном выходе анимации отключатся. Оставь приложение в трее и включи автозапуск.",14,MUTED,false,DT_LEFT);
            c.text(
                R(46, 327, 645, 30),
                if self.settings.keep_default {
                    "Сохранение включено: «Применить» меняет схему по умолчанию"
                } else {
                    "При выходе схема Windows восстанавливается"
                },
                14,
                if self.settings.keep_default {
                    ACC
                } else {
                    MUTED
                },
                true,
                DT_LEFT,
            );
            c.button(
                R(698, 316, 365, 45),
                if self.settings.keep_default {
                    "Сбрасывать при выходе"
                } else {
                    "Сделать выбранную схему по умолчанию"
                },
                self.settings.keep_default,
                false,
                false,
            );
            c.round(R(24, 395, 522, 165), 18, PANEL, STROKE);
            c.round(R(564, 395, 522, 165), 18, PANEL, STROKE);
            let auto = self.settings.auto_update;
            c.text(
                R(583, 410, 440, 40),
                if c.english {
                    "Automatic updates"
                } else {
                    "Автообновление"
                },
                23,
                TEXT,
                true,
                DT_LEFT,
            );
            c.text(
                R(583, 450, 485, 24),
                if c.english {
                    "Checks for updates on every launch."
                } else {
                    "Проверка обновлений при каждом запуске."
                },
                15,
                MUTED,
                false,
                DT_LEFT,
            );
            c.text(
                R(583, 474, 485, 24),
                match (auto, c.english) {
                    (true, true) => "Installs and restarts without asking.",
                    (true, false) => "Установка и перезапуск без подтверждения.",
                    (false, true) => "You decide when to install.",
                    (false, false) => "Вы сами выбираете, когда установить обновление.",
                },
                14,
                if auto { ACC } else { MUTED },
                false,
                DT_LEFT,
            );
            c.button(
                WHATS_NEW,
                if c.english {
                    "What’s new"
                } else {
                    "Что нового"
                },
                false,
                false,
                WHATS_NEW.hit(self.hover.0, self.hover.1),
            );
            c.button(
                AUTO_UPDATE,
                match (auto, c.english) {
                    (true, true) => "Disable auto-install",
                    (false, true) => "Enable auto-install",
                    (true, false) => "Отключить автоустановку",
                    (false, false) => "Включить автоустановку",
                },
                auto,
                false,
                AUTO_UPDATE.hit(self.hover.0, self.hover.1),
            );
            c.text(
                R(46, 410, 850, 40),
                "Запуск вместе с Windows",
                23,
                TEXT,
                true,
                DT_LEFT,
            );
            c.text(
                R(46, 456, 478, 28),
                "CursorFlux запустится тихо в трее после входа в Windows.",
                15,
                MUTED,
                false,
                DT_LEFT,
            );
            c.text(
                R(46, 510, 221, 30),
                if self.autostart {
                    "Автозапуск включён"
                } else {
                    "Автозапуск выключен"
                },
                14,
                if self.autostart { ACC } else { MUTED },
                true,
                DT_LEFT,
            );
            c.button(
                STARTUP,
                if self.autostart {
                    "Отключить автозапуск"
                } else {
                    "Включить автозапуск"
                },
                self.autostart,
                false,
                false,
            );
            c.round(R(24, 581, 1062, 130), 18, PANEL, STROKE);
            c.text(
                R(46, 594, 850, 33),
                "Масштаб интерфейса",
                20,
                TEXT,
                true,
                DT_LEFT,
            );
            c.text(
                R(46, 632, 420, 26),
                &format!(
                    "{} {}%",
                    if c.english {
                        "Actual scale"
                    } else {
                        "Фактический масштаб"
                    },
                    self.scale
                ),
                14,
                MUTED,
                false,
                DT_LEFT,
            );
            for (i, pct) in UI_SCALES.iter().enumerate() {
                let r = R(490 + i as i32 * 95, 631, 88, 37);
                let label = if *pct == 0 {
                    "Авто".into()
                } else {
                    format!("{pct}%")
                };
                c.button(
                    r,
                    &label,
                    self.settings.ui_scale == *pct,
                    false,
                    r.hit(self.hover.0, self.hover.1),
                );
            }
            c.text(
                R(46, 674, 965, 25),
                "Масштаб меняет только интерфейс, не размер системного курсора.",
                13,
                MUTED,
                false,
                DT_LEFT,
            );

            c.line(24, 750, 1086, 750, STROKE, 1);
            c.button(
                R(24, 766, 260, 49),
                "Вернуть системный курсор",
                false,
                false,
                false,
            );
            c.text(R(300, 766, 550, 48), &self.status, 13, ACC, true, DT_LEFT);
            c.button(R(872, 766, 214, 49), "НАЗАД В СТУДИЮ", false, true, false);
        }
    }

    unsafe fn draw_preview(&self, c: &Canvas) {
        unsafe {
            let deep = rgb(12, 17, 25);
            c.round(PREVIEW, 15, deep, rgb(36, 47, 63));
            let saved = SaveDC(c.dc);
            IntersectClipRect(
                c.dc,
                PREVIEW.0 + 3,
                PREVIEW.1 + 3,
                PREVIEW.0 + PREVIEW.2 - 3,
                PREVIEW.1 + PREVIEW.3 - 3,
            );
            let role = ROLES[self.role].key;
            c.text(
                R(PREVIEW.0 + 16, PREVIEW.1 + 7, 255, 24),
                &format!(
                    "{}  /  {}",
                    if c.english {
                        "PREVIEW"
                    } else {
                        "ПРОСМОТР"
                    },
                    crate::language::label(ROLES[self.role].label, c.english).to_uppercase()
                ),
                12,
                MUTED,
                true,
                DT_LEFT,
            );
            c.text(
                R(PREVIEW.0 + PREVIEW.2 - 108, PREVIEW.1 + 7, 94, 24),
                if self.paused.is_some() {
                    "▶ ПУСК"
                } else {
                    "Ⅱ ПАУЗА"
                },
                12,
                MUTED,
                false,
                DT_RIGHT,
            );
            if self.role == 0 && self.draft.reaction() != Click::Off {
                c.button(
                    TRY_CLICK,
                    "Проверить клик",
                    false,
                    false,
                    TRY_CLICK.hit(self.hover.0, self.hover.1),
                );
            }
            let t = self
                .paused
                .unwrap_or_else(|| self.clock.elapsed().as_secs_f32());
            // Any installed/imported scheme and every role receive two actual, contrast-safe cursor samples.
            if self.role != 0
                || self.draft.plain_arrow()
                || (self.draft.scheme == "SYSTEM" && !self.draft.trail_enabled)
            {
                let light = rgb(223, 230, 239);
                let dark = rgb(19, 27, 39);
                c.round(
                    R(PREVIEW.0 + 16, PREVIEW.1 + 39, 240, 128),
                    13,
                    light,
                    light,
                );
                c.round(
                    R(PREVIEW.0 + 265, PREVIEW.1 + 39, 239, 128),
                    13,
                    dark,
                    STROKE,
                );
                c.text(
                    R(PREVIEW.0 + 29, PREVIEW.1 + 44, 115, 22),
                    "СВЕТЛЫЙ ФОН",
                    11,
                    rgb(77, 90, 111),
                    true,
                    DT_LEFT,
                );
                c.text(
                    R(PREVIEW.0 + 278, PREVIEW.1 + 44, 115, 22),
                    "ТЁМНЫЙ ФОН",
                    11,
                    MUTED,
                    true,
                    DT_LEFT,
                );
                let phase = t * 360.;
                let dx = (35. * (t * 1.6).sin()) as i32;
                let dy = (13. * (t * 3.).sin()) as i32;
                for (center, bg) in [(PREVIEW.0 + 136, light), (PREVIEW.0 + 384, dark)] {
                    if self.role == 0 && self.draft.plain_arrow() {
                        let pos = |n: f32| {
                            if let Some(last) = self.motion.last().filter(|last| t - last.0 < 0.7) {
                                let sample =
                                    self.motion.iter().rev().find(|p| p.0 <= n).unwrap_or(last);
                                let dx =
                                    ((sample.1 - PREVIEW.0 as f32) / PREVIEW.2 as f32 - 0.5) * 176.;
                                let dy = (sample.2 - PREVIEW.1 as f32 - 104.) * 0.49;
                                return (center as f32 - 9. + dx, PREVIEW.1 as f32 + 90. + dy);
                            }
                            (
                                center as f32 - 9. + 35. * (n * 1.6).sin(),
                                PREVIEW.1 as f32 + 90. + 13. * (n * 3.).sin(),
                            )
                        };
                        if self.draft.reaction() != Click::Off {
                            let saved = SaveDC(c.dc);
                            IntersectClipRect(
                                c.dc,
                                center - 114,
                                PREVIEW.1 + 40,
                                center + 114,
                                PREVIEW.1 + 166,
                            );
                            crate::overlay::preview(
                                c.dc,
                                t,
                                pos,
                                Config::from(&self.draft, true),
                                self.preview_click,
                            );
                            RestoreDC(c.dc, saved);
                        }
                        let (x, y) = pos(t);
                        let (hx, hy) = art::hot("Arrow", 32, &self.draft);
                        c.glyph(
                            R(x as i32 - hx as i32, y as i32 - hy as i32, 32, 32),
                            &self.draft,
                            self.pack(),
                            role,
                            phase,
                            bg,
                        );
                        continue;
                    }
                    c.glyph(
                        R(center - 24 + dx, PREVIEW.1 + 89 + dy, 48, 48),
                        &self.draft,
                        self.pack(),
                        role,
                        phase,
                        bg,
                    );
                }
                RestoreDC(c.dc, saved);
                return;
            }
            for yy in (PREVIEW.1 + 18..PREVIEW.1 + PREVIEW.3 - 10).step_by(23) {
                for xx in (PREVIEW.0 + 18..PREVIEW.0 + PREVIEW.2 - 10).step_by(23) {
                    SetPixelV(c.dc, xx, yy, rgb(39, 51, 65));
                }
            }
            let center = PREVIEW.0 as f32 + PREVIEW.2 as f32 / 2.;
            let mid = PREVIEW.1 as f32 + PREVIEW.3 as f32 / 2. + 8.;
            let pos = |n: f32| {
                if let Some(last) = self.motion.last() {
                    if t - last.0 < 0.7 {
                        let p = self
                            .motion
                            .iter()
                            .rev()
                            .find(|p| p.0 <= n)
                            .unwrap_or(&self.motion[0]);
                        return (p.1, p.2);
                    }
                }
                (
                    center + 175. * (n * 1.35).sin(),
                    mid + 43. * (n * 2.7).sin(),
                )
            };
            let (x, y) = pos(t);
            if self.draft.trail_enabled {
                crate::overlay::preview(
                    c.dc,
                    t,
                    pos,
                    Config::from(&self.draft, true),
                    self.preview_click,
                );
            }
            if self.draft.signature().is_none() {
                let (hx, hy) = self
                    .pack()
                    .paths
                    .get("Arrow")
                    .and_then(|path| {
                        CURSORS.with(|cache| {
                            cache
                                .borrow_mut()
                                .entry(path.clone())
                                .or_insert_with(|| CursorImage::load(path))
                                .hotspot
                        })
                    })
                    .unwrap_or_else(|| art::hot("Arrow", 32, &self.draft));
                c.glyph(
                    R(x as i32 - hx as i32, y as i32 - hy as i32, 32, 32),
                    &self.draft,
                    self.pack(),
                    "Arrow",
                    t * 360.,
                    deep,
                );
            }
            if self.paused.is_some() {
                let (x, y) = (x as i32, y as i32);
                for sign in [-1, 1] {
                    c.line(x + sign * 5, y, x + sign * 12, y, ACC, 1);
                    c.line(x, y + sign * 5, x, y + sign * 12, ACC, 1);
                }
            }
            RestoreDC(c.dc, saved);
        }
    }

    fn slider_at(&self, x: i32, y: i32) -> Option<u8> {
        [
            SLIDER_SIZE,
            SLIDER_SMOOTH,
            SLIDER_LENGTH,
            SLIDER_WIDTH,
            SLIDER_RESPONSE,
            SLIDER_CLICK,
        ]
        .iter()
        .enumerate()
        .find(|(i, r)| {
            r.hit(x, y)
                && match i {
                    0 => !ROLES.iter().all(|r| self.pack().paths.contains_key(r.key)),
                    1 => {
                        self.draft.trail_enabled
                            && !self.draft.without_trail()
                            && !self.draft.orbit()
                            && self.draft.signature().is_none()
                    }
                    2 => {
                        self.draft.trail_enabled
                            && !self.draft.without_trail()
                            && !self.draft.orbit()
                            && !matches!(
                                self.draft.signature(),
                                Some(Kind::Focus | Kind::Prism | Kind::Salem | Kind::Koi)
                            )
                    }
                    3 => {
                        self.draft.trail_enabled
                            && !self.draft.without_trail()
                            && !matches!(
                                self.draft.signature(),
                                Some(Kind::Glider | Kind::Salem | Kind::Slime)
                            )
                    }
                    4 => self.draft.trail_enabled && self.draft.orbit(),
                    _ => {
                        (self.draft.signature().is_some() || self.draft.plain_arrow())
                            && self.draft.reaction() != Click::Off
                    }
                }
        })
        .map(|(i, _)| i as u8)
    }
    fn slide(&mut self, i: u8, x: i32) {
        let r = [
            SLIDER_SIZE,
            SLIDER_SMOOTH,
            SLIDER_LENGTH,
            SLIDER_WIDTH,
            SLIDER_RESPONSE,
            SLIDER_CLICK,
        ][i as usize];
        let v = ((x - r.0) as f32 / r.2 as f32).clamp(0., 1.);
        match i {
            0 => self.draft.pointer_size = (12. + 14. * v).round() as u32,
            1 => self.draft.smoothness = (1. + 3. * v).round() as u32,
            2 => self.draft.trail_milliseconds = (70. + 260. * v).round() as u32,
            3 => self.draft.trail_width = ((1.2 + 3.8 * v) * 10.).round() / 10.,
            5 => self.draft.click_ms = 150 + (v * 50.).round() as u32 * 10,
            _ => self.draft.orbit_response = (12. + 53. * v).round() as u32,
        }
    }
    fn select_card(&mut self, x: i32, y: i32) -> bool {
        for i in 0..ROLES.len() {
            if role_rect(i).hit(x, y) {
                self.role = i;
                return true;
            }
        }
        false
    }
    unsafe fn click(&mut self, hwnd: HWND, x: i32, y: i32) {
        unsafe {
            if let Some(view) = &mut self.intake {
                match view.click(hwnd, x, y) {
                    Ok(Some(pack)) => {
                        self.intake = None;
                        if let Some(p) = pack {
                            self.refresh_catalog(&p.name);
                            self.select_pack(self.chosen);
                            self.status = if self.settings.english {
                                "Imported"
                            } else {
                                "Набор импортирован"
                            }
                            .into();
                        }
                    }
                    Err(e) => self.error(hwnd, e),
                    _ => {}
                }
                return;
            }
            let r = |xx, yy, w, h| R(xx, yy, w, h).hit(x, y);
            if self.edit.is_some() {
                if R(615, 445, 180, 40).hit(x, y) {
                    let (mode, input) = self.edit.take().unwrap();
                    if let Err(e) = self.submit_edit(mode, &input) {
                        self.error(hwnd, e)
                    }
                } else if R(315, 445, 130, 40).hit(x, y) {
                    self.edit = None
                }
                return;
            }
            if !self.settings_page {
                if self.palette_click(hwnd, x, y) {
                    return;
                }
                if LIBRARY.hit(x, y) {
                    self.library(hwnd);
                    return;
                }
                if EXPORT.hit(x, y) {
                    if let Some(path) = save_zip(hwnd) {
                        match model::export_zip(&path, &self.draft, self.pack()) {
                            Ok(()) => self.status = "ZIP сохранён · 17 указателей".into(),
                            Err(e) => self.error(hwnd, e),
                        }
                    }
                    return;
                }
                let choice = self
                    .reactions()
                    .find(|(_, r, _)| r.hit(x, y))
                    .map(|(choice, _, _)| choice);
                if let Some(choice) = choice {
                    self.draft.select_click(choice);
                    self.try_click();
                    return;
                }
                if self.role == 0 && self.draft.reaction() != Click::Off && TRY_CLICK.hit(x, y) {
                    self.try_click();
                    return;
                }
                if self.draft.kind().is_some() && SIGNATURE.hit(x, y) {
                    self.draft.no_trail.remove(&self.draft.scheme);
                    self.draft.effect_orbit = None;
                    self.draft.trail_enabled = true;
                    self.try_click();
                    return;
                }
                if let Some(i) = EFFECTS.iter().position(|r| r.hit(x, y)) {
                    if i == 0 {
                        self.draft.select_no_trail();
                    } else {
                        self.draft.no_trail.remove(&self.draft.scheme);
                        self.draft.trail_enabled = true;
                        self.draft.effect_orbit = Some(i == 2);
                    }
                    return;
                }
                if PREVIEW.hit(x, y) {
                    self.paused = if self.paused.is_some() {
                        None
                    } else {
                        Some(self.clock.elapsed().as_secs_f32())
                    };
                    return;
                }
            }
            if MINIMIZE_BUTTON.hit(x, y) {
                ShowWindow(hwnd, SW_MINIMIZE);
                return;
            }
            if CLOSE_BUTTON.hit(x, y) {
                ShowWindow(hwnd, SW_HIDE);
                return;
            }
            if UPDATE_BUTTON.hit(x, y) {
                self.update_click(hwnd);
                return;
            }
            if SETTINGS_BUTTON.hit(x, y) {
                self.settings_page = !self.settings_page;
                self.autostart = model::autostart_enabled();
                return;
            }
            if self.settings_page {
                if PROFILES.hit(x, y) {
                    if let Err(e) = self.profiles.menu(hwnd, self.settings.english, self.scale) {
                        self.error(hwnd, e)
                    }
                    self.sync_motion();
                    return;
                }
                if r(891, 96, 169, 40) {
                    let mut next = self.settings.clone();
                    next.english = !next.english;
                    if let Err(e) = next.save() {
                        self.error(hwnd, e)
                    } else {
                        self.draft.english = next.english;
                        self.settings = next;
                    }
                    return;
                }
                for (i, pct) in UI_SCALES.iter().enumerate() {
                    if r(490 + i as i32 * 95, 631, 88, 37) {
                        self.settings.ui_scale = *pct;
                        self.draft.ui_scale = *pct;
                        if let Err(e) = self.settings.save() {
                            self.error(hwnd, e);
                        }
                        PostMessageW(hwnd, WM_APP + 13, 0, 0);
                        return;
                    }
                }
                if r(698, 316, 365, 45) {
                    if self.settings.keep_default {
                        self.settings.keep_default = false;
                        self.draft.keep_default = false;
                        if let Err(e) = self.settings.save() {
                            self.error(hwnd, e);
                        } else {
                            self.status = "ПРИ ВЫХОДЕ ВОССТАНОВИТСЯ WINDOWS".into();
                        }
                    } else {
                        self.draft.keep_default = true;
                        if let Err(e) = self.apply() {
                            self.error(hwnd, e);
                        } else {
                            self.status = "СХЕМА УСТАНОВЛЕНА ПО УМОЛЧАНИЮ".into();
                        }
                    }
                    return;
                }
                if WHATS_NEW.hit(x, y) {
                    news::show(hwnd, self.settings.english, self.scale);
                    return;
                }
                if AUTO_UPDATE.hit(x, y) {
                    let mut next = self.settings.clone();
                    next.auto_update = !next.auto_update;
                    if let Err(e) = next.save() {
                        self.error(hwnd, e);
                        return;
                    }
                    self.draft.auto_update = next.auto_update;
                    self.settings = next;
                    if self.settings.auto_update {
                        match self.update_state {
                            UpdateState::Available(_) => {
                                self.update_click(hwnd);
                                self.auto_download = true;
                            }
                            UpdateState::Idle | UpdateState::Error => {
                                self.silent_check = true;
                                self.update_click(hwnd);
                            }
                            _ => {}
                        }
                    }
                    return;
                }
                if STARTUP.hit(x, y) {
                    let enabled = !self.autostart;
                    match model::set_autostart(enabled) {
                        Ok(()) => {
                            self.autostart = enabled;
                            self.status = if enabled {
                                "АВТОЗАПУСК ВКЛЮЧЁН".into()
                            } else {
                                "АВТОЗАПУСК ВЫКЛЮЧЕН".into()
                            };
                        }
                        Err(e) => self.error(hwnd, e),
                    }
                    return;
                }
                if r(24, 766, 260, 49) {
                    if let Err(e) = self.reset(true) {
                        self.error(hwnd, e);
                    }
                    return;
                }
                if r(872, 766, 214, 49) {
                    self.settings_page = false;
                    return;
                }
                return;
            }
            if r(872, 696, 214, 31) && self.draft != self.settings {
                self.undo();
                return;
            }
            if r(40, 530, 228, 200) && ROLES.iter().all(|r| self.pack().paths.contains_key(r.key)) {
                return;
            }
            if let Some(i) = self.slider_at(x, y) {
                self.slider = Some(i);
                SetCapture(hwnd);
                self.slide(i, x);
                return;
            }
            if let Some(i) = TABS.iter().position(|r| r.hit(x, y)) {
                self.library_tab = TAB_IDS[i];
                return;
            }
            if let Some(i) = self.library_tab.indices().find(|&i| tile(i).hit(x, y)) {
                self.select_pack(i);
                return;
            }
            if self.library_tab == LibraryTab::Installed
                && SCROLL_TRACK.hit(x, y)
                && self.packs.len() > BUILTINS + ROWS
            {
                let (top, h) = scroll_thumb(self.packs.len(), self.scroll);
                let grab = if y >= top && y < top + h {
                    y - top
                } else {
                    h / 2
                };
                self.scroll_grab = Some(grab);
                SetCapture(hwnd);
                self.scroll = offset_for_thumb(self.packs.len(), y, grab);
                return;
            }
            if self.library_tab == LibraryTab::Installed
                && let Some(i) = (0..ROWS).find(|&i| row(i).hit(x, y))
            {
                self.select_pack(self.scroll + BUILTINS + i);
                return;
            }
            if r(40, 447, 111, 36) {
                self.import(hwnd, false, false);
                return;
            }
            if r(156, 447, 112, 36) {
                self.import(hwnd, true, false);
                return;
            }
            if r(40, 488, 228, 28) {
                let name = self.pack().name.clone();
                self.refresh_catalog(&name);
                self.status = "КАТАЛОГ ОБНОВЛЁН".into();
                return;
            }
            if let Some(style) = self.draft.classic() {
                if RESET_COLOR.hit(x, y) {
                    self.color(style.color());
                    return;
                }
            } else {
                for (i, t) in STYLES.iter().enumerate() {
                    if r(
                        40 + (i % 2) as i32 * 115,
                        558 + (i / 2) as i32 * 35,
                        109,
                        31,
                    ) {
                        self.draft.shape = t.to_string();
                        self.draft.overrides.clear();
                        return;
                    }
                }
            }
            for i in 0..SWATCHES {
                if r(40 + i as i32 * 37, 660, 31, 31) {
                    self.color(COLORS[i]);
                    return;
                }
            }
            if r(40, 698, 148, 30) {
                self.hex_edit = true;
                self.hex = "#".into();
                return;
            }
            if r(195, 698, 73, 30) {
                self.accept_hex();
                return;
            }
            if self.select_card(x, y) {
                return;
            }
            if editor::OPEN.hit(x, y) {
                self.open_editor(None);
                return;
            }
            if r(800, 319, 128, 34) {
                self.cycle();
                return;
            }
            if r(934, 319, 152, 34) {
                self.import(hwnd, false, true);
                return;
            }
            if r(872, 618, 214, 31) {
                self.follow = !self.follow;
                self.motion.clear();
                return;
            }
            if r(872, 656, 214, 31) {
                self.draft.suspend_fullscreen = !self.draft.suspend_fullscreen;
                return;
            }
            if r(24, 766, 260, 49) {
                if let Err(e) = self.reset(true) {
                    self.error(hwnd, e);
                }
                return;
            }
            if r(752, 770, 109, 41) {
                PostMessageW(hwnd, WM_APP + 11, 0, 0);
                return;
            }
            if r(872, 766, 214, 49) {
                self.status = "ПРИМЕНЕНИЕ…".into();
                if let Err(e) = self.apply() {
                    self.error(hwnd, e);
                }
                return;
            }
        }
    }

    fn update_label(&self) -> String {
        match &self.update_state {
            UpdateState::Idle => "↻  Проверить обновления".into(),
            UpdateState::Checking => "Проверяю GitHub…".into(),
            UpdateState::Current(_) => "✓  Последняя версия".into(),
            UpdateState::Available(r) => format!("↑  Установить {}", r.version),
            UpdateState::Ready(_) => if self.settings.english {
                "Restart to update"
            } else {
                "Перезапуск для обновления"
            }
            .into(),
            UpdateState::Downloading => "Скачиваю обновление…".into(),
            UpdateState::Error => "↻  Повторить проверку".into(),
        }
    }
    fn busy_editing(&self) -> bool {
        self.draft != self.settings
            || self.hex_edit
            || self.edit.is_some()
            || self.editor.is_some()
            || self.intake.is_some()
            || self.picking.is_some()
            || self.slider.is_some()
            || self.dragging
    }
    unsafe fn install_ready(&mut self, hwnd: HWND) {
        unsafe {
            let UpdateState::Ready(path) = &self.update_state else {
                return;
            };
            if self.busy_editing() {
                self.status = if self.settings.english {
                    "Apply or discard edits before updating"
                } else {
                    "Примените или отмените правки для обновления"
                }
                .into();
                return;
            }
            match crate::updater::launch_installer(path, IsWindowVisible(hwnd) == 0) {
                Ok(()) => {
                    self.update_state = UpdateState::Downloading;
                    self.status = "ПЕРЕЗАПУСК ДЛЯ ОБНОВЛЕНИЯ".into();
                    self.force_restore = true;
                    PostMessageW(hwnd, WM_APP + 11, 0, 0);
                }
                Err(e) => {
                    self.update_state = UpdateState::Error;
                    self.error(hwnd, e);
                }
            }
        }
    }
    unsafe fn update_click(&mut self, hwnd: HWND) {
        unsafe {
            if matches!(
                self.update_state,
                UpdateState::Checking | UpdateState::Downloading
            ) {
                return;
            }
            self.auto_download = false;
            if matches!(self.update_state, UpdateState::Ready(_)) {
                self.install_ready(hwnd);
                return;
            }
            let (tx, rx) = std::sync::mpsc::channel();
            self.update_rx = Some(rx);
            if let UpdateState::Available(release) = self.update_state.clone() {
                self.update_state = UpdateState::Downloading;
                self.status = "СКАЧИВАЮ И ПРОВЕРЯЮ SHA-256".into();
                std::thread::spawn(move || {
                    let r = crate::updater::prepare(release, crate::updater::VERSION)
                        .map_err(|e| e.to_string());
                    let _ = tx.send(UpdateMsg::Prepared(r));
                });
            } else {
                self.update_state = UpdateState::Checking;
                if !self.silent_check {
                    self.status = "ПРОВЕРКА ВЕРСИИ GITHUB".into();
                }
                std::thread::spawn(move || {
                    let r =
                        crate::updater::check(crate::updater::VERSION).map_err(|e| e.to_string());
                    let _ = tx.send(UpdateMsg::Checked(r));
                });
            }
            InvalidateRect(hwnd, null(), 0);
        }
    }
    unsafe fn poll_update(&mut self, hwnd: HWND) {
        unsafe {
            if let UpdateState::Current(since) = self.update_state {
                if update_notice_expired(since.elapsed()) {
                    self.update_state = UpdateState::Idle;
                    if self.status == "СТОИТ ПОСЛЕДНЯЯ ВЕРСИЯ" {
                        self.status = "ГОТОВ К НАСТРОЙКЕ".into();
                    }
                    InvalidateRect(hwnd, null(), 0);
                }
            }
            if matches!(self.update_state, UpdateState::Ready(_))
                && self.settings.auto_update
                && !self.busy_editing()
            {
                self.install_ready(hwnd);
                return;
            }
            let message = self.update_rx.as_ref().and_then(|r| r.try_recv().ok());
            let Some(message) = message else {
                return;
            };
            self.update_rx = None;
            let quiet = std::mem::take(&mut self.silent_check);
            match message {
                UpdateMsg::Checked(Ok(Some(r))) => {
                    self.status = format!("ДОСТУПНА ВЕРСИЯ {}", r.version);
                    self.update_state = UpdateState::Available(r);
                    if self.settings.auto_update {
                        self.update_click(hwnd);
                        self.auto_download = true;
                    }
                }
                UpdateMsg::Checked(Ok(None)) => {
                    if !quiet {
                        self.status = "СТОИТ ПОСЛЕДНЯЯ ВЕРСИЯ".into();
                    }
                    self.update_state = UpdateState::Current(Instant::now());
                }
                UpdateMsg::Checked(Err(e)) | UpdateMsg::Prepared(Err(e)) => {
                    if quiet || self.auto_download {
                        self.update_state = UpdateState::Error;
                        if self.auto_download {
                            self.status = if self.settings.english {
                                "Download failed. Retry from the title bar."
                            } else {
                                "Не удалось скачать. Повторите проверку."
                            }
                            .into();
                        }
                        InvalidateRect(hwnd, null(), 0);
                        return;
                    }
                    self.status = "ОБНОВЛЕНИЕ НЕ УДАЛОСЬ".into();
                    self.update_state = UpdateState::Error;
                    MessageBoxW(
                        hwnd,
                        wide(&e).as_ptr(),
                        wide("CursorFlux — обновление").as_ptr(),
                        MB_OK | MB_ICONWARNING,
                    );
                }
                UpdateMsg::Prepared(Ok(path)) => {
                    self.update_state = UpdateState::Ready(path);
                    if !self.auto_download || self.settings.auto_update {
                        self.install_ready(hwnd);
                    } else {
                        self.status = self.update_label();
                    }
                }
            }
            let _ = std::fs::write(
                model::app_dir().join("update-status.txt"),
                format!("{} | {:?}", self.status, self.update_state),
            );
            InvalidateRect(hwnd, null(), 0);
        }
    }

    unsafe fn error(&mut self, hwnd: HWND, e: Box<dyn std::error::Error + Send + Sync>) {
        unsafe {
            self.status = "ОШИБКА — ПРОВЕРЬ НАСТРОЙКИ".into();
            MessageBoxW(
                hwnd,
                wide(&e.to_string()).as_ptr(),
                wide("CursorFlux").as_ptr(),
                MB_OK | MB_ICONWARNING,
            );
        }
    }
    unsafe fn import(&mut self, hwnd: HWND, folder: bool, merge: bool) {
        unsafe {
            let chosen = if folder {
                pick_folder(hwnd)
            } else {
                pick_file(hwnd)
            };
            let Some(p) = chosen else {
                return;
            };
            self.import_path(hwnd, p, merge);
        }
    }
    unsafe fn import_path(&mut self, _hwnd: HWND, p: PathBuf, merge: bool) {
        if self.intake.is_some() {
            return;
        }
        if p.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("png") || e.eq_ignore_ascii_case("gif"))
        {
            self.open_editor(Some(p));
            return;
        }
        if self.editor.is_some() {
            return;
        }
        let mut base = self.pack().clone();
        base.preset = Some(self.draft.clone());
        self.focus = None;
        self.hex_edit = false;
        self.intake = Some(Intake::start(p, ROLES[self.role].key, base, merge));
    }
}
fn cursor_hotspot(path: &std::path::Path, size: u32) -> Option<(u16, u16)> {
    use std::io::Read;
    if !path.extension()?.eq_ignore_ascii_case("cur") {
        return None;
    }
    let mut file = std::fs::File::open(path).ok()?;
    let mut header = [0u8; 6];
    file.read_exact(&mut header).ok()?;
    if header[..4] != [0, 0, 2, 0] {
        return None;
    }
    let count = u16::from_le_bytes([header[4], header[5]]).min(256);
    let mut best = None;
    for _ in 0..count {
        let mut entry = [0u8; 16];
        file.read_exact(&mut entry).ok()?;
        let dim = |v: u8| if v == 0 { 256 } else { v as u32 };
        let (w, h) = (dim(entry[0]), dim(entry[1]));
        let x = u16::from_le_bytes([entry[4], entry[5]]) as u32;
        let y = u16::from_le_bytes([entry[6], entry[7]]) as u32;
        let distance = w.abs_diff(size) + h.abs_diff(size);
        if x < w && y < h && best.is_none_or(|(d, _)| d > distance) {
            best = Some((distance, ((x * size / w) as u16, (y * size / h) as u16)))
        }
    }
    best.map(|(_, p)| p)
}
#[inline(never)]
fn ani_timing(data: &[u8]) -> Vec<u32> {
    if data.get(..4) != Some(b"RIFF") || data.get(8..12) != Some(b"ACON") {
        return vec![1];
    }
    let mut at = 12;
    let mut steps = 1;
    let mut rate = 2;
    let mut rates = &[][..];
    let word = |bytes: &[u8], i: usize| {
        bytes
            .get(i..i + 4)
            .map(|p| u32::from_le_bytes(p.try_into().unwrap()))
    };
    while let Some(len) = word(data, at + 4) {
        let start = at + 8;
        let end = start + len as usize;
        let Some(chunk) = data.get(start..end) else {
            break;
        };
        match &data[at..at + 4] {
            b"anih" => {
                steps = word(chunk, 8).unwrap_or(1).clamp(1, 1024);
                rate = word(chunk, 28).unwrap_or(2);
            }
            b"rate" => rates = chunk,
            _ => {}
        }
        at = end + (end % 2);
    }
    let mut durations = vec![rate.clamp(1, 160_000); steps as usize];
    for (duration, bytes) in durations.iter_mut().zip(rates.chunks_exact(4)) {
        *duration = u32::from_le_bytes(bytes.try_into().unwrap()).clamp(1, 160_000);
    }
    durations
}
thread_local! {static CURSORS:RefCell<std::collections::BTreeMap<PathBuf,CursorImage>>=const{RefCell::new(std::collections::BTreeMap::new())};}
struct CursorImage {
    handle: HCURSOR,
    rates: Vec<u32>,
    hotspot: Option<(u16, u16)>,
    last_check: Instant,
    modified: Option<std::time::SystemTime>,
}
impl Drop for CursorImage {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                DestroyCursor(self.handle);
            }
        }
    }
}
impl CursorImage {
    fn load(path: &std::path::Path) -> Self {
        use std::io::Read;
        let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        let handle = unsafe { LoadCursorFromFileW(pathwide(path).as_ptr()) };
        let mut data = Vec::new();
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("ani"))
        {
            if let Ok(file) = std::fs::File::open(path) {
                let _ = file.take(12 * 1024 * 1024).read_to_end(&mut data);
            }
        }
        Self {
            handle,
            rates: ani_timing(&data),
            hotspot: cursor_hotspot(path, 32),
            last_check: Instant::now(),
            modified,
        }
    }
    fn frame(&self, phase: f32) -> u32 {
        let mut tick = (phase / 6.) as u32 % self.rates.iter().sum::<u32>();
        for (i, &duration) in self.rates.iter().enumerate() {
            if tick < duration {
                return i as u32;
            }
            tick -= duration;
        }
        0
    }
}
#[test]
fn variable_ani_rates() {
    let mut data = b"RIFF....ACONanih".to_vec();
    data.extend(36u32.to_le_bytes());
    for word in [36u32, 2, 2, 0, 0, 0, 0, 2, 1] {
        data.extend(word.to_le_bytes());
    }
    data.extend(b"rate");
    for word in [8u32, 1, 7] {
        data.extend(word.to_le_bytes());
    }
    assert_eq!(ani_timing(&data), vec![1, 7]);
    assert_eq!(ani_timing(&data[..10]), vec![1]);
}
fn fmt_hex(s: &Settings) -> String {
    let [r, g, b] = s.rgb();
    format!("#{r:02X}{g:02X}{b:02X}")
}
unsafe fn save_zip(hwnd: HWND) -> Option<PathBuf> {
    unsafe {
        let mut buffer = [0u16; 32768];
        let mut filter: Vec<u16> = "CursorFlux ZIP\0*.zip\0\0".encode_utf16().collect();
        let mut ofn: OPENFILENAMEW = zeroed();
        ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = hwnd;
        ofn.lpstrFilter = filter.as_mut_ptr();
        ofn.lpstrFile = buffer.as_mut_ptr();
        ofn.nMaxFile = buffer.len() as u32;
        let ext = wide("zip");
        ofn.lpstrDefExt = ext.as_ptr();
        ofn.Flags = OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        if GetSaveFileNameW(&mut ofn) == 0 {
            return None;
        }
        let n = buffer.iter().position(|&x| x == 0).unwrap_or(buffer.len());
        Some(PathBuf::from(String::from_utf16_lossy(&buffer[..n])))
    }
}
unsafe fn pick_executable(hwnd: HWND) -> Option<PathBuf> {
    unsafe {
        let mut buffer = [0u16; 32768];
        let mut filter: Vec<u16> = "Application\0*.exe\0\0".encode_utf16().collect();
        let mut ofn: OPENFILENAMEW = zeroed();
        ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = hwnd;
        ofn.lpstrFilter = filter.as_mut_ptr();
        ofn.lpstrFile = buffer.as_mut_ptr();
        ofn.nMaxFile = buffer.len() as u32;
        ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        if GetOpenFileNameW(&mut ofn) == 0 {
            return None;
        }
        let n = buffer.iter().position(|&x| x == 0).unwrap_or(buffer.len());
        Some(PathBuf::from(String::from_utf16_lossy(&buffer[..n])))
    }
}
unsafe fn pick_file(hwnd: HWND) -> Option<PathBuf> {
    unsafe {
        let mut buffer = [0u16; 32768];
        let mut filter: Vec<u16> =
            "PNG / GIF / CUR / ANI / ZIP\0*.gif;*.png;*.cur;*.ani;*.zip\0PNG\0*.png\0Курсоры\0*.cur;*.ani\0\0"
                .encode_utf16()
                .collect();
        let mut ofn: OPENFILENAMEW = zeroed();
        ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = hwnd;
        ofn.lpstrFilter = filter.as_mut_ptr();
        ofn.lpstrFile = buffer.as_mut_ptr();
        ofn.nMaxFile = buffer.len() as u32;
        ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        if GetOpenFileNameW(&mut ofn) == 0 {
            return None;
        }
        let n = buffer.iter().position(|&x| x == 0).unwrap_or(buffer.len());
        Some(PathBuf::from(String::from_utf16_lossy(&buffer[..n])))
    }
}
unsafe fn pick_folder(hwnd: HWND) -> Option<PathBuf> {
    unsafe {
        let mut display = [0u16; 260];
        let title = wide("Выбери папку с курсорами");
        let mut b: BROWSEINFOW = zeroed();
        b.hwndOwner = hwnd;
        b.pszDisplayName = display.as_mut_ptr();
        b.lpszTitle = title.as_ptr();
        b.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE;
        let item = SHBrowseForFolderW(&b);
        if item.is_null() {
            return None;
        }
        let mut out = [0u16; 32768];
        let ok = SHGetPathFromIDListW(item, out.as_mut_ptr());
        CoTaskMemFree(item.cast());
        if ok == 0 {
            return None;
        }
        let n = out.iter().position(|&x| x == 0).unwrap_or(out.len());
        Some(PathBuf::from(String::from_utf16_lossy(&out[..n])))
    }
}
thread_local! {static STATE:RefCell<Option<Studio>>=const{RefCell::new(None)};}
fn point(lp: LPARAM) -> (i32, i32) {
    (lp as u16 as i16 as i32, ((lp >> 16) as u16) as i16 as i32)
}
unsafe extern "system" fn wnd(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        static TASKBAR: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        if msg == *TASKBAR.get_or_init(|| RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()))
            && msg != 0
        {
            STATE.with(|slot| {
                if let Ok(b) = slot.try_borrow() {
                    if let Some(s) = b.as_ref() {
                        if s.tray.hWnd == hwnd {
                            Shell_NotifyIconW(NIM_ADD, &s.tray);
                        }
                    }
                }
            });
            return 0;
        }
        if msg == WM_SHOWWINDOW || msg == WM_SIZE {
            let slow = if msg == WM_SHOWWINDOW {
                wp == 0
            } else {
                wp == SIZE_MINIMIZED as usize || IsWindowVisible(hwnd) == 0
            };
            SetTimer(hwnd, TIMER_PREVIEW, if slow { 500 } else { 33 }, None);
        }
        if msg == WM_NCHITTEST {
            let (x, y) = point(lp);
            let mut pt = POINT { x, y };
            ScreenToClient(hwnd, &mut pt);
            let draggable = STATE.with(|state| {
                let Ok(cell) = state.try_borrow() else {
                    return false;
                };
                let Some(s) = cell.as_ref() else { return false };
                if s.editor.is_some() {
                    return pt.y >= 0 && pt.y < scaled(74, s.scale) && pt.x < scaled(568, s.scale);
                }
                if s.intake.is_some() {
                    return pt.y >= 0 && pt.y < scaled(62, s.scale) && pt.x < scaled(276, s.scale);
                }
                draggable_header(
                    logical(pt.x, s.scale),
                    logical(pt.y, s.scale),
                    s.settings_page,
                )
            });
            if draggable {
                return HTCAPTION as LRESULT;
            }
            return HTCLIENT as LRESULT;
        }
        if msg == WM_ERASEBKGND {
            return 1;
        }
        let handled = STATE.with(|state| {
            let Ok(mut cell) = state.try_borrow_mut() else {
                return None;
            };
            let Some(s) = cell.as_mut() else {
                return None;
            };
            if s.editor.is_some() && s.editor_event(hwnd, msg, wp, lp) {
                return Some(if msg == WM_SETCURSOR { 1 } else { 0 });
            }
            if s.picker_event(hwnd, msg, wp) {
                return Some(1);
            }
            match msg {
                WM_PAINT => {
                    s.render(hwnd);
                    Some(0)
                }
                WM_DROPFILES => {
                    let drop = wp as HDROP;
                    let mut buf = [0u16; 32768];
                    let count = DragQueryFileW(drop, u32::MAX, null_mut(), 0);
                    let mut paths = Vec::new();
                    for i in 0..count.min(editor::LIMIT as u32 + 1) {
                        let n =
                            DragQueryFileW(drop, i, buf.as_mut_ptr(), buf.len() as u32) as usize;
                        if n == 0 || n >= buf.len() {
                            paths.clear();
                            break;
                        }
                        paths.push(PathBuf::from(String::from_utf16_lossy(&buf[..n])));
                    }
                    DragFinish(drop);
                    if !s.settings_page
                        && s.intake.is_none()
                        && s.edit.is_none()
                        && !paths.is_empty()
                    {
                        if paths.len() > 1
                            && paths.iter().any(|p| {
                                p.extension().is_some_and(|e| {
                                    e.eq_ignore_ascii_case("png") || e.eq_ignore_ascii_case("gif")
                                })
                            })
                        {
                            s.open_editor(None);
                            s.editor.as_mut().unwrap().import_images(&paths, false);
                        } else {
                            let path = paths.remove(0);
                            let merge = model::is_cursor(&path);
                            s.import_path(hwnd, path, merge);
                        }
                        InvalidateRect(hwnd, null(), 0);
                    }
                    Some(0)
                }
                WM_HOTKEY if wp == profiles::KEY_ID as usize => {
                    s.profiles.paused = !s.profiles.paused;
                    s.sync_motion();
                    InvalidateRect(hwnd, null(), 0);
                    Some(0)
                }
                WM_TIMER => {
                    if s.active && s.profiles.refresh(false) {
                        s.sync_motion();
                    }
                    if let Some(view) = &mut s.intake {
                        match view.poll() {
                            Ok(true) => {
                                InvalidateRect(hwnd, null(), 0);
                            }
                            Err(e) => {
                                s.intake = None;
                                s.error(hwnd, e);
                                InvalidateRect(hwnd, null(), 0);
                            }
                            _ => {}
                        }
                    }
                    s.poll_update(hwnd);
                    if let Some(ed) = &mut s.editor
                        && ed.poll_images()
                    {
                        InvalidateRect(hwnd, null(), 0);
                    }
                    if let Some(ed) = &mut s.editor
                        && IsWindowVisible(hwnd) != 0
                        && IsIconic(hwnd) == 0
                        && ed.tick()
                    {
                        InvalidateRect(hwnd, &pixel_rect(editor::PREVIEW_AREA, s.scale), 0);
                    }
                    if !s.settings_page
                        && s.intake.is_none()
                        && s.edit.is_none()
                        && s.editor.is_none()
                        && s.paused.is_none()
                        && !s.dragging
                        && IsWindowVisible(hwnd) != 0
                        && IsIconic(hwnd) == 0
                    {
                        InvalidateRect(hwnd, &pixel_rect(PREVIEW, s.scale), 0);
                    }
                    Some(0)
                }
                WM_ENTERSIZEMOVE => {
                    s.dragging = true;
                    Some(0)
                }
                WM_EXITSIZEMOVE => {
                    s.dragging = false;
                    PostMessageW(hwnd, WM_APP + 13, 0, 0);
                    InvalidateRect(hwnd, null(), 0);
                    Some(0)
                }
                WM_DPICHANGED => {
                    PostMessageW(hwnd, WM_APP + 13, 0, 0);
                    Some(0)
                }
                WM_DISPLAYCHANGE => {
                    PostMessageW(hwnd, WM_APP + 13, 0, 0);
                    Some(0)
                }
                WM_WINDOWPOSCHANGED => {
                    if !s.dragging {
                        let pos = &*(lp as *const WINDOWPOS);
                        if pos.flags & (SWP_NOMOVE | SWP_NOSIZE) != (SWP_NOMOVE | SWP_NOSIZE) {
                            PostMessageW(hwnd, WM_APP + 13, 0, 0);
                        }
                    }
                    None
                }
                WM_LBUTTONDOWN => {
                    s.focus = None;
                    let (x, y) = point(lp);
                    s.click(hwnd, logical(x, s.scale), logical(y, s.scale));
                    InvalidateRect(hwnd, null(), 0);
                    Some(0)
                }
                WM_LBUTTONDBLCLK if s.intake.is_some() || s.edit.is_some() || s.settings_page => {
                    Some(0)
                }
                WM_LBUTTONDBLCLK => {
                    let (x, y) = point(lp);
                    if s.select_card(logical(x, s.scale), logical(y, s.scale)) {
                        s.cycle();
                        InvalidateRect(hwnd, null(), 0);
                    }
                    Some(0)
                }
                WM_LBUTTONUP => {
                    if s.slider.take().is_some() | s.scroll_grab.take().is_some() {
                        ReleaseCapture();
                        InvalidateRect(hwnd, null(), 0);
                    }
                    Some(0)
                }
                WM_CAPTURECHANGED | WM_CANCELMODE => {
                    s.slider = None;
                    s.scroll_grab = None;
                    Some(0)
                }
                WM_MOUSELEAVE => {
                    s.hover = (-1, -1);
                    InvalidateRect(hwnd, null(), 0);
                    Some(0)
                }
                WM_MOUSEMOVE => {
                    if s.hover == (-1, -1) {
                        let mut t = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        TrackMouseEvent(&mut t);
                    }
                    let (px, py) = point(lp);
                    let (x, y) = (logical(px, s.scale), logical(py, s.scale));
                    if let Some(grab) = s.scroll_grab {
                        let offset = offset_for_thumb(s.packs.len(), y, grab);
                        if offset != s.scroll {
                            s.scroll = offset;
                            InvalidateRect(hwnd, null(), 0);
                        }
                    } else if let Some(i) = s.slider {
                        s.slide(i, x);
                        InvalidateRect(hwnd, null(), 0);
                    } else {
                        let old = s.hover;
                        s.hover = (x, y);
                        if !s.settings_page
                            && s.paused.is_none()
                            && s.follow
                            && PREVIEW.hit(x, y)
                            && y > PREVIEW.1 + 32
                        {
                            let t = s.clock.elapsed().as_secs_f32();
                            s.motion.retain(|p| t - p.0 < 0.5);
                            s.motion.push((t, x as f32, y as f32));
                        } else if s.paused.is_none() {
                            s.motion.clear();
                        }

                        if s.hint_at(old)
                            || s.hint_at((x, y))
                            || hover_id(old.0, old.1) != hover_id(x, y)
                            || SCROLL_TRACK.hit(old.0, old.1) != SCROLL_TRACK.hit(x, y)
                        {
                            InvalidateRect(hwnd, null(), 0);
                        }
                    }
                    Some(0)
                }
                WM_MOUSEWHEEL => {
                    let (x, y) = point(lp);
                    let mut pt = POINT { x, y };
                    ScreenToClient(hwnd, &mut pt);
                    if !s.settings_page
                        && s.library_tab == LibraryTab::Installed
                        && R(40, 164, 228, 272).hit(logical(pt.x, s.scale), logical(pt.y, s.scale))
                    {
                        let delta = ((wp >> 16) as u16) as i16;
                        let max = s.packs.len().saturating_sub(BUILTINS + ROWS);
                        s.scroll = if delta > 0 {
                            s.scroll.saturating_sub(2)
                        } else {
                            (s.scroll + 2).min(max)
                        };
                        InvalidateRect(hwnd, null(), 0);
                    }
                    Some(0)
                }
                WM_KEYDOWN if s.intake.is_some() => {
                    if wp == VK_ESCAPE as usize {
                        s.intake = None;
                    } else if let Some((x, y)) = s.intake.as_mut().unwrap().key(wp) {
                        s.click(hwnd, x, y)
                    }
                    InvalidateRect(hwnd, null(), 0);
                    Some(0)
                }
                WM_KEYDOWN if s.edit.is_some() => {
                    if wp == VK_ESCAPE as usize {
                        s.edit = None;
                        InvalidateRect(hwnd, null(), 0);
                    }
                    Some(0)
                }
                WM_CHAR if s.edit.is_some() => {
                    if wp == 13 {
                        s.click(hwnd, 650, 460)
                    } else if let Some((_, input)) = &mut s.edit {
                        if wp == 8 {
                            input.pop();
                        } else if let Some(c) = char::from_u32(wp as u32) {
                            if !c.is_control() && input.chars().count() < 40 {
                                input.push(c)
                            }
                        }
                    }
                    InvalidateRect(hwnd, null(), 0);
                    Some(0)
                }
                WM_KEYDOWN if wp == VK_LEFT as usize || wp == VK_RIGHT as usize => {
                    if let Some(r) = s.focus.and_then(|i| s.targets().get(i).copied()) {
                        let dir = if wp == VK_LEFT as usize { -1 } else { 1 };
                        if let Some(i) = s.slider_at(r.0, r.1) {
                            let d = &mut s.draft;
                            match i {
                                0 => {
                                    d.pointer_size =
                                        (d.pointer_size as i32 + dir).clamp(12, 26) as u32
                                }
                                1 => d.smoothness = (d.smoothness as i32 + dir).clamp(1, 4) as u32,
                                2 => {
                                    d.trail_milliseconds = (d.trail_milliseconds as i32 + dir * 5)
                                        .clamp(70, 330)
                                        as u32
                                }
                                3 => {
                                    d.trail_width =
                                        (d.trail_width + dir as f32 * 0.1).clamp(1.2, 5.)
                                }
                                5 => {
                                    d.click_ms =
                                        (d.click_ms as i32 + dir * 10).clamp(150, 650) as u32
                                }
                                _ => {
                                    d.orbit_response =
                                        (d.orbit_response as i32 + dir).clamp(12, 65) as u32
                                }
                            }
                        }
                    }
                    InvalidateRect(hwnd, null(), 0);
                    Some(0)
                }
                WM_KEYDOWN if wp == VK_TAB as usize => {
                    s.hover = (-1, -1);
                    let n = s.targets().len();
                    s.focus = Some(if GetKeyState(VK_SHIFT as i32) < 0 {
                        (s.focus.unwrap_or(0) + n - 1) % n
                    } else {
                        s.focus.map_or(0, |i| (i + 1) % n)
                    });
                    InvalidateRect(hwnd, null(), 0);
                    Some(0)
                }
                WM_KEYDOWN
                    if !s.hex_edit
                        && (wp == VK_RETURN as usize || wp == VK_SPACE as usize)
                        && s.focus.is_some() =>
                {
                    if let Some(r) = s.focus.and_then(|i| s.targets().get(i).copied()) {
                        if s.slider_at(r.0, r.1).is_none() {
                            s.click(hwnd, r.0 + r.2 / 2, r.1 + r.3 / 2);
                        }
                    }
                    InvalidateRect(hwnd, null(), 0);
                    Some(0)
                }
                WM_KEYDOWN if wp == VK_ESCAPE as usize => {
                    if s.hex_edit {
                        s.hex = fmt_hex(&s.draft);
                        s.hex_edit = false;
                    } else if s.settings_page {
                        s.settings_page = false;
                    } else {
                        s.undo();
                    }
                    InvalidateRect(hwnd, null(), 0);
                    Some(0)
                }
                WM_CHAR => {
                    if s.hex_edit {
                        let c = char::from_u32(wp as u32).unwrap_or('\0');
                        if wp == 22 {
                            if let Some(hex) = clipboard_color(hwnd) {
                                s.hex = hex;
                                s.accept_hex()
                            } else {
                                s.status = "Скопируйте цвет в формате #RRGGBB".into()
                            }
                        } else if c as u32 == 8 {
                            if s.hex.len() > 1 {
                                s.hex.pop();
                            }
                        } else if c == '\r' || c == '\n' {
                            s.accept_hex();
                        } else if c.is_ascii_hexdigit() && s.hex.len() < 7 {
                            s.hex.push(c.to_ascii_uppercase());
                        }
                        InvalidateRect(hwnd, null(), 0);
                    }
                    Some(0)
                }
                WM_CLOSE => {
                    ShowWindow(hwnd, SW_HIDE);
                    Some(0)
                }
                TRAY_MSG => {
                    let event = lp as u32;
                    if event == WM_LBUTTONDBLCLK || event == WM_LBUTTONUP {
                        ShowWindow(hwnd, SW_RESTORE);
                        SetForegroundWindow(hwnd);
                    } else if event == WM_RBUTTONUP {
                        let menu = CreatePopupMenu();
                        AppendMenuW(
                            menu,
                            MF_STRING,
                            CMD_SHOW,
                            wide(if s.settings.english {
                                "Open CursorFlux"
                            } else {
                                "Открыть CursorFlux"
                            })
                            .as_ptr(),
                        );
                        AppendMenuW(
                            menu,
                            MF_STRING,
                            CMD_RESET,
                            wide(if s.settings.english {
                                "Restore Windows cursors"
                            } else {
                                "Вернуть системный курсор"
                            })
                            .as_ptr(),
                        );
                        AppendMenuW(
                            menu,
                            MF_STRING,
                            4,
                            wide(if s.profiles.paused {
                                if s.settings.english {
                                    "Resume effects"
                                } else {
                                    "Возобновить эффекты"
                                }
                            } else if s.settings.english {
                                "Pause effects"
                            } else {
                                "Приостановить эффекты"
                            })
                            .as_ptr(),
                        );
                        for (i, pack) in s
                            .packs
                            .iter()
                            .enumerate()
                            .filter(|(_, p)| s.profiles.favorite(p))
                        {
                            let name = pack.name.replace("&", "&&");
                            AppendMenuW(
                                menu,
                                if s.active && s.settings.pack_name == pack.name {
                                    MF_CHECKED
                                } else {
                                    MF_STRING
                                },
                                100 + i,
                                wide(&format!("★  {name}")).as_ptr(),
                            );
                        }
                        AppendMenuW(menu, MF_SEPARATOR, 0, null());
                        AppendMenuW(
                            menu,
                            MF_STRING,
                            CMD_EXIT,
                            wide(if s.settings.english {
                                "Exit"
                            } else {
                                "Выйти"
                            })
                            .as_ptr(),
                        );
                        let mut p: POINT = zeroed();
                        GetCursorPos(&mut p);
                        SetForegroundWindow(hwnd);
                        let choice = TrackPopupMenu(
                            menu,
                            TPM_RETURNCMD | TPM_RIGHTBUTTON,
                            p.x,
                            p.y,
                            0,
                            hwnd,
                            null(),
                        );
                        DestroyMenu(menu);
                        if choice >= 100 && (choice as usize - 100) < s.packs.len() {
                            if s.draft == s.settings
                                || MessageBoxW(
                                    hwnd,
                                    wide(if s.settings.english {
                                        "Discard your changes and apply this pack?"
                                    } else {
                                        "Отменить правки и применить выбранный набор?"
                                    })
                                    .as_ptr(),
                                    wide("CursorFlux").as_ptr(),
                                    MB_YESNO | MB_DEFBUTTON2,
                                ) == IDYES
                            {
                                s.undo();
                                s.select_pack(choice as usize - 100);
                                s.scroll = s.chosen.saturating_sub(BUILTINS + ROWS - 1);
                                if let Err(e) = s.apply() {
                                    s.error(hwnd, e)
                                }
                                InvalidateRect(hwnd, null(), 0);
                            }
                        } else if choice == CMD_SHOW as i32 {
                            ShowWindow(hwnd, SW_RESTORE);
                            SetForegroundWindow(hwnd);
                        } else if choice == CMD_RESET as i32 {
                            if let Err(e) = s.reset(true) {
                                s.error(hwnd, e);
                            }
                            InvalidateRect(hwnd, null(), 0);
                        } else if choice == 4 {
                            s.profiles.paused = !s.profiles.paused;
                            s.sync_motion();
                            InvalidateRect(hwnd, null(), 0);
                        } else if choice == CMD_EXIT as i32 {
                            PostMessageW(hwnd, WM_APP + 11, 0, 0);
                        }
                    }
                    Some(0)
                }
                WM_DESTROY => {
                    KillTimer(hwnd, TIMER_PREVIEW);
                    Shell_NotifyIconW(NIM_DELETE, &s.tray);
                    s.finish_exit();
                    PostQuitMessage(0);
                    Some(0)
                }
                _ if msg == WM_APP + 11 => {
                    KillTimer(hwnd, TIMER_PREVIEW);
                    Shell_NotifyIconW(NIM_DELETE, &s.tray);
                    s.finish_exit();
                    DestroyWindow(hwnd);
                    PostQuitMessage(0);
                    Some(0)
                }
                _ if msg == WM_APP + 13 => {
                    let (pct, work) = monitor_layout(hwnd, s.settings.ui_scale);
                    let mut client: RECT = zeroed();
                    GetClientRect(hwnd, &mut client);
                    if pct != s.scale
                        || client.right != scaled(W, pct)
                        || client.bottom != scaled(H, pct)
                    {
                        s.scale = pct;
                        s.memory = None;
                        set_scale_window(hwnd, pct, work);
                    }
                    Some(0)
                }
                _ if msg == WM_APP + 12 => {
                    ShowWindow(hwnd, SW_RESTORE);
                    SetForegroundWindow(hwnd);
                    Some(0)
                }
                _ => None,
            }
        });
        handled.unwrap_or_else(|| DefWindowProcW(hwnd, msg, wp, lp))
    }
}
pub fn run(background: bool) -> Res<()> {
    unsafe {
        let _ = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let name = wide("CursorFluxNativeStudio");
        let instance = GetModuleHandleW(null());
        let existing = FindWindowW(name.as_ptr(), null());
        if !existing.is_null() {
            PostMessageW(existing, WM_APP + 12, 0, 0);
            CoUninitialize();
            return Ok(());
        }
        let mut wc: WNDCLASSW = zeroed();
        wc.style = CS_DBLCLKS | CS_DROPSHADOW;
        wc.lpfnWndProc = Some(wnd);
        wc.hInstance = instance;
        wc.lpszClassName = name.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        wc.hIcon = LoadImageW(
            null_mut(),
            pathwide(&model::app_dir().join("CursorFlux.ico")).as_ptr(),
            IMAGE_ICON,
            32,
            32,
            LR_LOADFROMFILE,
        ) as HICON;
        if wc.hIcon.is_null() {
            wc.hIcon = LoadIconW(null_mut(), IDI_APPLICATION);
        }
        RegisterClassW(&wc);
        let recovered = model::recover()?;
        let mut settings = Settings::load().unwrap_or_else(|e| {
            crate::updater::error_message(&e.to_string());
            Settings::default()
        });
        let catalog = model::catalog();
        if let Some(pack) = catalog.iter().find(|p| {
            if settings.pack_id.is_some() {
                p.id == settings.pack_id
            } else {
                p.name == settings.pack_name
            }
        }) {
            settings.pack_name = pack.name.clone();
        } else {
            crate::updater::error_message("Сохранённый набор недоступен. Выберите другой набор.");
            settings = Settings::default();
        }
        let desired = settings.enabled && !recovered;
        if recovered {
            crate::updater::error_message(
                "Прерванное применение отменено. Проверьте набор перед повторным применением.",
            );
        }
        let (pct, work) = monitor_layout(null_mut(), settings.ui_scale);
        let (w, h) = (scaled(W, pct), scaled(H, pct));
        STATE.with(|slot| {
            let mut ui = Studio::new(settings, false);
            ui.scale = pct;
            *slot.borrow_mut() = Some(ui);
        });
        let x = work.left + (work.right - work.left - w) / 2;
        let y = work.top + (work.bottom - work.top - h) / 2;
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            name.as_ptr(),
            wide("CursorFlux").as_ptr(),
            WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
            x,
            y,
            w,
            h,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            return Err(io::Error::last_os_error().into());
        }
        let rad = scaled(19, pct);
        let round = CreateRoundRectRgn(0, 0, w + 1, h + 1, rad, rad);
        if SetWindowRgn(hwnd, round, 1) == 0 {
            DeleteObject(round);
        }
        DragAcceptFiles(hwnd, 1);
        let dv = 2i32;
        DwmSetWindowAttribute(hwnd, 33, (&dv as *const i32).cast(), 4);
        STATE.with(|v| {
            let mut b = v.borrow_mut();
            let s = b.as_mut().unwrap();
            let mut icon: NOTIFYICONDATAW = zeroed();
            icon.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
            icon.hWnd = hwnd;
            icon.uID = 1;
            icon.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
            icon.uCallbackMessage = TRAY_MSG;
            icon.hIcon = wc.hIcon;
            let tip = wide("CursorFlux · Настройки");
            icon.szTip[..tip.len()].copy_from_slice(&tip);
            if Shell_NotifyIconW(NIM_ADD, &icon) == 0 {
                ShowWindow(hwnd, SW_SHOW);
            }
            s.tray = icon;
            if let Err(e) = s.profiles.register(hwnd) {
                s.error(hwnd, e)
            }
            if desired {
                if let Err(e) = s.apply() {
                    s.error(hwnd, e);
                }
            }
        });
        SetTimer(hwnd, TIMER_PREVIEW, if background { 500 } else { 33 }, None);
        if !background {
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
        }
        let launch = std::env::args().nth(1);
        if launch.as_deref() == Some("--updated") {
            std::fs::write(
                model::app_dir().join(format!("ready-{}.txt", std::process::id())),
                crate::updater::VERSION,
            )?;
            let english = STATE.with(|s| s.borrow().as_ref().unwrap().settings.english);
            news::show(hwnd, english, pct);
        } else if launch.as_deref() != Some("--rollback") && !recovered {
            STATE.with(|slot| {
                let mut ui = slot.borrow_mut();
                let s = ui.as_mut().unwrap();
                s.silent_check = true;
                s.update_click(hwnd);
            });
        }
        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        STATE.with(|slot| {
            if let Some(mut s) = slot.borrow_mut().take() {
                s.finish_exit();
            }
        });
        CoUninitialize();
        Ok(())
    }
}
// Exercise the real window procedure on a hidden test window: no tray, applied scheme or mouse movement.
pub fn test_monitor_and_scroll() -> Res<String> {
    std::thread::spawn(|| -> Res<String> {
        unsafe {
            unsafe extern "system" fn collect(
                mon: HMONITOR,
                _: HDC,
                _: *mut RECT,
                lp: LPARAM,
            ) -> BOOL {
                unsafe {
                    let mut info: MONITORINFO = zeroed();
                    info.cbSize = size_of::<MONITORINFO>() as u32;
                    if GetMonitorInfoW(mon, &mut info) != 0 {
                        (&mut *(lp as *mut Vec<MONITORINFO>)).push(info);
                    }
                    1
                }
            }
            let mut monitors: Vec<MONITORINFO> = Vec::new();
            EnumDisplayMonitors(
                null_mut(),
                null(),
                Some(collect),
                (&mut monitors as *mut Vec<MONITORINFO>) as LPARAM,
            );
            let name = wide("CursorFluxHiddenMonitorTest");
            let instance = GetModuleHandleW(null());
            let mut wc: WNDCLASSW = zeroed();
            wc.lpfnWndProc = Some(wnd);
            wc.hInstance = instance;
            wc.lpszClassName = name.as_ptr();
            RegisterClassW(&wc);
            let mut settings = Settings::default();
            settings.keep_default = true;
            settings.enabled = false;
            STATE.with(|slot| *slot.borrow_mut() = Some(Studio::new(settings, false)));
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                name.as_ptr(),
                wide("CursorFlux test").as_ptr(),
                WS_POPUP,
                0,
                0,
                W,
                H,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if hwnd.is_null() {
                return Err("Hidden test window failed".into());
            }
            let coord =
                |x: i32, y: i32| ((x as u16 as usize) | ((y as u16 as usize) << 16)) as LPARAM;
            let outcome = (|| -> Res<String> {
                let mut report = Vec::new();
                for m in monitors {
                    let work = m.rcWork;
                    SetWindowPos(
                        hwnd,
                        null_mut(),
                        work.left + 25,
                        work.top + 25,
                        740,
                        560,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                    SendMessageW(hwnd, WM_APP + 13, 0, 0);
                    let mut rc: RECT = zeroed();
                    GetClientRect(hwnd, &mut rc);
                    let (pct, pack_count) = STATE.with(|s| {
                        let s = s.borrow();
                        let s = s.as_ref().unwrap();
                        (s.scale, s.packs.len())
                    });
                    let (expected, _) = monitor_layout(hwnd, 0);
                    if pct != expected || rc.right != scaled(W, pct) || rc.bottom != scaled(H, pct)
                    {
                        return Err("Monitor resize and rendering mismatch".into());
                    }
                    // WM_NCHITTEST takes screen coordinates, including negative monitor origins.
                    let header_hit = |x| {
                        let mut pt = POINT {
                            x: scaled(x, pct),
                            y: scaled(30, pct),
                        };
                        ClientToScreen(hwnd, &mut pt);
                        SendMessageW(hwnd, WM_NCHITTEST, 0, coord(pt.x, pt.y))
                    };
                    STATE.with(|s| s.borrow_mut().as_mut().unwrap().settings_page = true);
                    let can_move = header_hit(420) == HTCAPTION as LRESULT
                        && header_hit(640) == HTCLIENT as LRESULT;
                    STATE.with(|s| s.borrow_mut().as_mut().unwrap().settings_page = false);
                    if !can_move || header_hit(490) != HTCLIENT as LRESULT {
                        return Err("Settings title bar hit test failed".into());
                    }
                    let click = |r: R| {
                        let lp = coord(scaled(r.0 + r.2 / 2, pct), scaled(r.1 + r.3 / 2, pct));
                        SendMessageW(hwnd, WM_LBUTTONDOWN, 1, lp);
                        SendMessageW(hwnd, WM_LBUTTONUP, 0, lp);
                    };
                    click(TABS[0]);
                    click(tile(2));
                    click(editor::OPEN);
                    if !STATE.with(|s|s.borrow().as_ref().unwrap().editor.is_some()){
                        return Err("Cannot enter cursor editor".into());
                    }
                    // Select a blank canvas, draw a pixel and move the click point.
                    click(R(744,22,110,40));
                    click(R(294+8*21,163+8*17,8,8));
                    click(R(40,375,192,38));
                    click(R(294+8*21,163+8*17,8,8));
                    if !STATE.with(|s|s.borrow().as_ref().unwrap().editor.as_ref().is_some_and(|ed|ed.probe((21,17)))){
                        return Err("Editor hotspot or stroke failed".into());
                    }
                    click(R(24,767,172,46));
                    click(R(24,767,172,46));
                    if STATE.with(|s|s.borrow().as_ref().unwrap().editor.is_some()){
                        return Err("Editor cancel failed".into());
                    }
                    click(tile(2));
                    click(R(77,660,31,31));
                    if !STATE.with(|s| {
                        let state=s.borrow();
                        let ui=state.as_ref().unwrap();
                        ui.draft.rgb()==COLORS[1] && ui.hex.eq_ignore_ascii_case("#5CA2FF")
                            && ui.hint_at((309,630)) && !ui.hint_at((410,630))
                            && [MIX,PICK].iter().all(|r|ui.targets().iter().any(|t|t.hit(r.0,r.1)))
                    }) {return Err("Palette or hint hit test failed".into());}
                    // A 4.5.0 user who disabled effects should see the click row
                    // and be able to use it without turning the trail back on.
                    click(tile(2));
                    STATE.with(|s| s.borrow_mut().as_mut().unwrap().draft.trail_enabled = false);
                    click(reaction_rect(2));
                    if !STATE.with(|s| {
                        let state = s.borrow();
                        let draft = &state.as_ref().unwrap().draft;
                        draft.without_trail() && draft.reaction() == Click::Ripple
                    }) {
                        return Err("Restoring a click from an old disabled preset failed".into());
                    }
                    click(SIGNATURE);
                    for (n, kind) in crate::motion::STYLES.into_iter().enumerate() {
                        click(tile(n + 2));
                        if kind == Kind::Pixel {
                            let R(x,y,w,h) = SLIDER_SIZE;
                            for size in 12..=26 {
                                let px = x + (1 + (size - 12) * (w - 2) / 14);
                                click(R(px - 1, y, 2, h));
                                if !STATE.with(|s| {
                                    let state = s.borrow();
                                    let ui = state.as_ref().unwrap();
                                    let cfg = Config::from(&ui.draft, true);
                                    ui.role == 0 && cfg.kind == Some(Kind::Pixel)
                                        && cfg.size == size as f32
                                }) {
                                    return Err(format!("PIXEL slider failed at {size} px, {pct}%").into());
                                }
                            }
                            click(R(x + w * 5 / 14 - 1, y, 2, h));
                        }
                        for (i, choice) in CLICKS.into_iter().enumerate() {
                            click(reaction_rect(i));
                            if !STATE.with(|s| {
                                let state = s.borrow();
                                let ui = state.as_ref().unwrap();
                                ui.draft.signature() == Some(kind)
                                    && ui.draft.reaction() == choice
                                    && !ui.settings.enabled
                            }) {
                                return Err(format!("Preview selection {kind:?}/{choice:?} failed").into());
                            }
                        }
                        click(reaction_rect(0));
                        click(EFFECTS[0]);
                        click(TRY_CLICK);
                        if !STATE.with(|s| {
                            let state = s.borrow();
                            let ui = state.as_ref().unwrap();
                            let cfg = Config::from(&ui.draft, true);
                            cfg.kind == Some(kind) && cfg.enabled && cfg.life == 0.
                                && cfg.reaction == Click::Original && ui.preview_click.is_some()
                        }) {
                            return Err(format!("Click only {kind:?} failed").into());
                        }
                        click(SIGNATURE);
                    }
                    click(TABS[1]);
                    for (i, kind) in crate::classic::ALL.into_iter().enumerate() {
                        click(tile(i + ANIMATED));
                        if !STATE.with(|s| {
                            let state = s.borrow();
                            let draft = &state.as_ref().unwrap().draft;
                            draft.classic() == Some(kind) && !draft.trail_enabled && draft.plain_arrow()
                        }) {
                            return Err(format!("Classic selection {kind:?} failed").into());
                        }
                        click(R(368,695,116,32));
                        if !STATE.with(|s| {
                            let state = s.borrow();
                            let cfg = Config::from(&state.as_ref().unwrap().draft, true);
                            cfg.still && cfg.enabled && cfg.reaction == Click::Flash
                        }) {
                            return Err("Click without trail failed".into());
                        }
                        click(R(731,695,116,32));
                    }
                    click(TABS[2]);
                    if pack_count > BUILTINS + ROWS {
                        STATE.with(|s| s.borrow_mut().as_mut().unwrap().scroll = 0);
                        let (top, h) = scroll_thumb(pack_count, 0);
                        let x = scaled(261, pct);
                        let y = scaled(top + h / 2, pct);
                        SendMessageW(hwnd, WM_LBUTTONDOWN, 1, coord(x, y));
                        SendMessageW(hwnd, WM_MOUSEMOVE, 1, coord(x, scaled(465, pct)));
                        SendMessageW(hwnd, WM_LBUTTONUP, 0, coord(x, scaled(465, pct)));
                        let ok = STATE.with(|s| {
                            let s = s.borrow();
                            let s = s.as_ref().unwrap();
                            s.scroll == pack_count - BUILTINS - ROWS && s.scroll_grab.is_none()
                        });
                        if !ok {
                            return Err("Scrollbar drag did not reach end".into());
                        }
                        let (bottom, h) = scroll_thumb(pack_count, pack_count - BUILTINS - ROWS);
                        SendMessageW(
                            hwnd,
                            WM_LBUTTONDOWN,
                            1,
                            coord(x, scaled(bottom + h / 2, pct)),
                        );
                        SendMessageW(hwnd, WM_MOUSEMOVE, 1, coord(x, scaled(140, pct)));
                        SendMessageW(hwnd, WM_LBUTTONUP, 0, coord(x, scaled(140, pct)));
                        if !STATE.with(|s| s.borrow().as_ref().unwrap().scroll == 0) {
                            return Err("Scrollbar drag did not return to top".into());
                        }
                    }
                    report.push(format!(
                        "{}x{} @ {}% => {}x{}; scrollbar drag PASS; settings title bar PASS; cursor editor PASS; palette and hints PASS; PIXEL 12-26 px PASS; 10 x 5 click controls PASS, 10 without trails PASS; 6 classic arrows PASS",
                        m.rcMonitor.right - m.rcMonitor.left,
                        m.rcMonitor.bottom - m.rcMonitor.top,
                        pct,
                        rc.right,
                        rc.bottom
                    ));
                }
                if report.is_empty() {
                    return Err("No monitors enumerated".into());
                }
                Ok(report.join("; "))
            })();
            DestroyWindow(hwnd);
            STATE.with(|s| {
                s.borrow_mut().take();
            });
            UnregisterClassW(name.as_ptr(), instance);
            outcome
        }
    })
    .join()
    .map_err(|_| "Hidden monitor test panicked")?
}
pub fn quit() {
    unsafe {
        let h = FindWindowW(wide("CursorFluxNativeStudio").as_ptr(), null());
        if !h.is_null() {
            PostMessageW(h, WM_APP + 11, 0, 0);
        }
    }
}
pub fn preview_file(path: &std::path::Path, pointer_size: u32) -> Res<()> {
    unsafe {
        let pct = std::env::var("CURSORFLUX_PREVIEW_SCALE")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .filter(|v| (50..=200).contains(v))
            .unwrap_or(100);
        let request = std::env::var("CURSORFLUX_PREVIEW_MODE").unwrap_or_default();
        let is_news = matches!(request.as_str(), "news" | "en-news");
        let (w, h) = if is_news {
            (scaled(news::WIDTH, pct), scaled(news::HEIGHT, pct))
        } else {
            (scaled(W, pct), scaled(H, pct))
        };
        let screen = GetDC(null_mut());
        let buffer = BackBuffer::new(screen, pct);
        ReleaseDC(null_mut(), screen);
        let mut ui = Studio::new(Settings::default(), false);
        ui.scale = pct;
        ui.draft.pointer_size = pointer_size;

        let mode = request.strip_prefix("en-").unwrap_or(&request);
        let no_trail = mode.ends_with("-no-trail");
        let mode = mode.trim_end_matches("-no-trail");
        if mode == "animation" {
            ui.settings.english = request.starts_with("en");
            ui.role = ROLES.iter().position(|r| r.key == "AppStarting").unwrap();
            ui.open_editor(None);
            ui.editor
                .as_mut()
                .unwrap()
                .example_animation(&art::ani("AppStarting", &ui.draft));
        } else if mode == "editor" {
            ui.settings.english = request.starts_with("en");
            ui.open_editor(None);
        } else if mode == "import" {
            let path = model::app_dir().join("TestCursors/ION");
            ui.intake = Some(Intake::example(path, ui.pack().clone())?);
        } else if let Some(i) = ui.packs.iter().position(|p| {
            p.name.eq_ignore_ascii_case(mode)
                && (Kind::from(&p.name).is_some() || Classic::from(&p.name).is_some())
        }) {
            ui.select_pack(i);
            if no_trail {
                ui.draft.select_no_trail();
            }
            ui.paused = Some(2.24);
        } else if mode == "orbit" {
            ui.select_pack(1);
        } else if mode == "system" {
            ui.select_pack(BUILTINS);
            ui.role = 2;
        } else if mode.ends_with("settings") {
            ui.settings_page = true;
            ui.settings.auto_update = mode == "auto-settings";
        }
        let c = Canvas {
            english: request.starts_with("en"),
            dc: buffer.dc,
            scale: pct,
        };
        if is_news {
            news::preview(&c)?;
        } else {
            let saved = SaveDC(c.dc);
            map_canvas(c.dc, pct);
            ui.draw_all(&c);
            if std::env::var_os("CURSORFLUX_SHOW_HINT").is_some() {
                ui.hover = (309, 630);
            }
            if ui.editor.is_none() {
                ui.draw_hints(&c);
            }
            RestoreDC(c.dc, saved);
        }
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut pix = vec![0u8; (w * h * 4) as usize];
        let screen = GetDC(null_mut());
        SelectObject(buffer.dc, buffer.old);
        let rows = GetDIBits(
            screen,
            buffer.bmp,
            0,
            h as u32,
            pix.as_mut_ptr().cast(),
            &mut info,
            DIB_RGB_COLORS,
        );
        SelectObject(buffer.dc, buffer.bmp);
        ReleaseDC(null_mut(), screen);
        if rows == 0 {
            return Err("Preview image read failed".into());
        }
        let mut bmp = Vec::with_capacity(54 + pix.len());
        bmp.extend(b"BM");
        bmp.extend(((54 + pix.len()) as u32).to_le_bytes());
        bmp.extend([0u8; 4]);
        bmp.extend(54u32.to_le_bytes());
        for x in [40u32, w as u32, h as u32] {
            bmp.extend(x.to_le_bytes());
        }
        bmp.extend(1u16.to_le_bytes());
        bmp.extend(32u16.to_le_bytes());
        for x in [0u32, (w * h * 4) as u32, 0, 0, 0, 0] {
            bmp.extend(x.to_le_bytes());
        }
        bmp.extend(pix);
        std::fs::write(path, bmp)?;
        drop(ui);
        Ok(())
    }
}

#[test]
fn default_ani_duration() {
    let data = art::ani("Wait", &Settings::default());
    assert_eq!(ani_timing(&data), vec![2; 30]);
}
