//! Quiet, owned release notes window. Uses the Studio canvas and message loop.
use super::*;
use std::cell::Cell;

pub(super) const WIDTH: i32 = 576;
pub(super) const HEIGHT: i32 = 454;
const CLOSE: R = R(522, 12, 38, 34);
const DONE: R = R(416, 390, 134, 40);

#[derive(Clone, Copy, PartialEq)]
enum Control {
    Done,
    Close,
}

#[derive(Clone, Copy, Default)]
struct Window {
    hwnd: HWND,
    english: bool,
    scale: u32,
    hover: Option<Control>,
    focus: Option<Control>,
    pressed: Option<Control>,
}
thread_local! {static NEWS:Cell<Window>=Cell::new(Window::default());}

fn copy(english: bool) -> &'static str {
    if english {
        include_str!(concat!("../news/", env!("CARGO_PKG_VERSION"), ".en.txt"))
    } else {
        include_str!(concat!("../news/", env!("CARGO_PKG_VERSION"), ".ru.txt"))
    }
}

unsafe fn symbol(c: &Canvas, i: usize, x: i32, y: i32) {
    unsafe {
        c.round(R(x - 18, y - 18, 36, 36), 14, SELECT, SELECT);
        let line = |a, b, d, e| c.line(x + a, y + b, x + d, y + e, ACC, 2);
        match i {
            0 => {
                c.ellipse(R(x - 9, y - 9, 19, 19), ACC, ACC);
                c.ellipse(R(x - 7, y - 7, 15, 15), SELECT, SELECT);
                line(0, -4, 0, 0);
                line(0, 0, 3, 2);
            }
            1 => {
                line(0, -9, 0, 3);
                line(-5, -2, 0, 3);
                line(0, 3, 5, -2);
                line(-8, 4, -8, 8);
                line(-8, 8, 8, 8);
                line(8, 8, 8, 4);
            }
            _ => {
                line(-8, 0, -2, 6);
                line(-2, 6, 9, -6);
            }
        }
    }
}

impl Window {
    unsafe fn draw(self, c: &Canvas) {
        unsafe {
            let en = self.english;
            c.fill(R(0, 0, WIDTH, HEIGHT), BG);
            c.round(R(0, 0, WIDTH, HEIGHT), 20, BG, STROKE);
            c.ellipse(R(24, 18, 24, 24), SELECT, ACC);
            c.text(R(25, 16, 23, 26), "➤", 15, ACC, true, DT_CENTER);
            c.text(R(57, 10, 160, 40), "CursorFlux", 17, TEXT, true, DT_LEFT);
            let hot = self.hover == Some(Control::Close);
            c.round(
                CLOSE,
                10,
                if hot { TILE } else { BG },
                if self.focus == Some(Control::Close) {
                    ACC
                } else {
                    BG
                },
            );
            let ink = if hot { TEXT } else { MUTED };
            c.line(535, 23, 547, 35, ink, 2);
            c.line(547, 23, 535, 35, ink, 2);
            c.line(24, 58, 552, 58, STROKE, 1);
            c.text(
                R(25, 69, 385, 46),
                if en {
                    "What’s new"
                } else {
                    "Что нового"
                },
                29,
                TEXT,
                true,
                DT_LEFT,
            );
            c.round(R(458, 78, 92, 28), 16, SELECT, SELECT);
            c.text(
                R(458, 78, 92, 28),
                &format!("v{}", crate::updater::VERSION),
                14,
                ACC,
                true,
                DT_CENTER,
            );
            c.round(R(24, 126, 528, 244), 16, PANEL, STROKE);
            let mut rows = copy(en).lines().filter(|l| !l.trim().is_empty());
            for i in 0..3 {
                let y = 129 + 80 * i;
                if i > 0 {
                    c.line(44, y, 532, y, STROKE, 1);
                }
                symbol(c, i as usize, 62, y + 40);
                c.text(
                    R(96, y + 9, 440, 23),
                    rows.next().unwrap_or_default(),
                    16,
                    TEXT,
                    true,
                    DT_LEFT,
                );
                for j in 0..2 {
                    c.text(
                        R(96, y + 33 + j * 19, 440, 20),
                        rows.next().unwrap_or_default(),
                        14,
                        MUTED,
                        false,
                        DT_LEFT,
                    );
                }
            }
            c.text(
                R(26, 389, 380, 42),
                if en {
                    "Settings  /  What’s new"
                } else {
                    "Настройки  /  Что нового"
                },
                13,
                MUTED,
                false,
                DT_LEFT,
            );
            if self.focus == Some(Control::Done) {
                c.round(R(413, 387, 140, 46), 13, BG, ACC);
            }
            c.button(
                DONE,
                if en { "Got it" } else { "Понятно" },
                false,
                true,
                false,
            );
            if self.hover == Some(Control::Done) {
                let color = if self.pressed == Some(Control::Done) {
                    rgb(48, 192, 179)
                } else {
                    rgb(105, 239, 222)
                };
                c.round(DONE, 11, color, color);
                c.text(
                    DONE,
                    if en { "Got it" } else { "Понятно" },
                    14,
                    BG,
                    true,
                    DT_CENTER,
                );
            }
        }
    }
    fn target(self, x: i32, y: i32) -> Option<Control> {
        let (x, y) = (logical(x, self.scale), logical(y, self.scale));
        if CLOSE.hit(x, y) {
            Some(Control::Close)
        } else if DONE.hit(x, y) {
            Some(Control::Done)
        } else {
            None
        }
    }
    unsafe fn paint(self, dc: HDC) {
        unsafe {
            let buffer = BackBuffer::new(dc, self.scale);
            let save = SaveDC(buffer.dc);
            map_canvas(buffer.dc, self.scale);
            self.draw(&Canvas {
                english: self.english,
                scale: self.scale,
                dc: buffer.dc,
            });
            RestoreDC(buffer.dc, save);
            BitBlt(
                dc,
                0,
                0,
                scaled(WIDTH, self.scale),
                scaled(HEIGHT, self.scale),
                buffer.dc,
                0,
                0,
                SRCCOPY,
            );
        }
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let mut state = NEWS.get();
        if state.hwnd != hwnd {
            return DefWindowProcW(hwnd, msg, wp, lp);
        }
        let target = || {
            let (x, y) = point(lp);
            state.target(x, y)
        };
        match msg {
            WM_ERASEBKGND => return 1,
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                let dc = BeginPaint(hwnd, &mut ps);
                state.paint(dc);
                EndPaint(hwnd, &ps);
                return 0;
            }
            WM_PRINTCLIENT => {
                state.paint(wp as HDC);
                return 0;
            }
            WM_NCHITTEST => {
                let (x, y) = point(lp);
                let mut p = POINT { x, y };
                ScreenToClient(hwnd, &mut p);
                return if logical(p.y, state.scale) < 59 && state.target(p.x, p.y).is_none() {
                    HTCAPTION
                } else {
                    HTCLIENT
                } as LRESULT;
            }
            WM_KEYDOWN if wp == VK_TAB as usize => {
                state.focus = Some(if state.focus == Some(Control::Done) {
                    Control::Close
                } else {
                    Control::Done
                })
            }
            WM_KEYDOWN if [VK_RETURN, VK_ESCAPE, VK_SPACE].contains(&(wp as u16)) => {
                if lp & (1 << 30) == 0 {
                    DestroyWindow(hwnd);
                }
                return 0;
            }
            WM_CHAR => return 0,
            WM_MOUSEMOVE => {
                let next = target();
                if state.hover == next {
                    return 0;
                }
                state.hover = next;
                let mut t = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut t);
            }
            WM_MOUSELEAVE => state.hover = None,
            WM_LBUTTONDOWN => {
                state.pressed = target();
                if state.pressed.is_some() {
                    SetCapture(hwnd);
                }
            }
            WM_LBUTTONUP => {
                let close = state.pressed.is_some() && state.pressed == target();
                if GetCapture() == hwnd {
                    ReleaseCapture();
                }
                if close {
                    DestroyWindow(hwnd);
                    return 0;
                }
                state.pressed = None;
            }
            WM_CAPTURECHANGED => state.pressed = None,
            WM_NCDESTROY => {
                NEWS.set(Window::default());
                return DefWindowProcW(hwnd, msg, wp, lp);
            }
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        NEWS.set(state);
        InvalidateRect(hwnd, null(), 0);
        0
    }
}

unsafe fn create(owner: HWND, english: bool, scale: u32) -> HWND {
    unsafe {
        let name = wide("CursorFluxReleaseNotes");
        let instance = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = zeroed();
        wc.style = CS_DROPSHADOW;
        wc.hInstance = instance;
        wc.lpfnWndProc = Some(proc);
        wc.lpszClassName = name.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        RegisterClassW(&wc);
        let (_, work) = monitor_layout(owner, scale);
        let mut rect = work;
        if !owner.is_null() && IsWindowVisible(owner) != 0 && IsIconic(owner) == 0 {
            GetWindowRect(owner, &mut rect);
        }
        let (w, h) = (scaled(WIDTH, scale), scaled(HEIGHT, scale));
        let x =
            ((rect.left + rect.right - w) / 2).clamp(work.left, (work.right - w).max(work.left));
        let y = ((rect.top + rect.bottom - h) / 2).clamp(work.top, (work.bottom - h).max(work.top));
        let title = wide(&format!(
            "CursorFlux {} — {}",
            crate::updater::VERSION,
            if english {
                "What’s new"
            } else {
                "Что нового"
            }
        ));
        let hwnd = CreateWindowExW(
            0,
            name.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            x,
            y,
            w,
            h,
            owner,
            null_mut(),
            instance,
            null(),
        );
        if !hwnd.is_null() {
            NEWS.set(Window {
                hwnd,
                english,
                scale,
                ..Default::default()
            });
            let rad = scaled(19, scale);
            let region = CreateRoundRectRgn(0, 0, w + 1, h + 1, rad, rad);
            if SetWindowRgn(hwnd, region, 1) == 0 {
                DeleteObject(region);
            }
        }
        hwnd
    }
}

pub(super) fn show(owner: HWND, english: bool, scale: u32) {
    unsafe {
        let mut hwnd = NEWS.get().hwnd;
        if !hwnd.is_null() && (NEWS.get().english != english || NEWS.get().scale != scale) {
            DestroyWindow(hwnd);
            hwnd = null_mut();
        }
        if hwnd.is_null() {
            hwnd = create(owner, english, scale);
        }
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
            SetFocus(hwnd);
        }
    }
}

pub(super) unsafe fn preview(c: &Canvas) -> Res<()> {
    unsafe {
        for action in [None, Some(DONE), Some(CLOSE)] {
            let hwnd = create(null_mut(), c.english, c.scale);
            if hwnd.is_null() {
                return Err(io::Error::last_os_error().into());
            }
            if let Some(R(x, y, w, h)) = action {
                let lp = (scaled(x + w / 2, c.scale) | (scaled(y + h / 2, c.scale) << 16)) as isize;
                SendMessageW(hwnd, WM_LBUTTONDOWN, 1, lp);
                SendMessageW(hwnd, WM_LBUTTONUP, 0, lp);
            } else {
                SendMessageW(hwnd, WM_PRINTCLIENT, c.dc as usize, 0);
                SendMessageW(hwnd, WM_KEYDOWN, VK_TAB as usize, 0);
                SendMessageW(hwnd, WM_KEYDOWN, VK_ESCAPE as usize, 0);
            }
            if !NEWS.get().hwnd.is_null() {
                DestroyWindow(hwnd);
                return Err("Release notes did not close".into());
            }
        }
        Ok(())
    }
}

#[test]
fn notes_fit_the_three_sections() {
    for english in [true, false] {
        let text = copy(english).replace("\r\n", "\n");
        let sections: Vec<_> = text.trim().split("\n\n").collect();
        assert_eq!(sections.len(), 3);
        for section in sections {
            assert_eq!(
                section.lines().count(),
                3,
                "Expected a heading and two lines of text"
            );
        }
    }
}
