use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
pub(super) const PROFILES: R = R(655, 96, 220, 40);
pub(super) const KEY_ID: i32 = 440;
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
enum Mode {
    Off,
    Trail,
    Orbit,
}
#[derive(Default, Serialize, Deserialize, Clone)]
struct Preferences {
    #[serde(default)]
    favorites: std::collections::BTreeSet<String>,
    hotkey: bool,
    apps: BTreeMap<String, Mode>,
}
#[derive(Default)]
pub(super) struct Profiles {
    data: Preferences,
    pub paused: bool,
    last: Option<Instant>,
    window: usize,
    mode: Option<Mode>,
    invalid: bool,
}
fn path() -> PathBuf {
    model::app_dir().join("motion-profiles.json")
}
fn current_exe(window: HWND) -> Option<String> {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(window, &mut pid);
        if pid == 0 {
            return None;
        }
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut buf = vec![0u16; 32768];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(process);
        (ok != 0).then(|| String::from_utf16_lossy(&buf[..len as usize]).to_lowercase())
    }
}
impl Profiles {
    fn favorite_key(p: &Pack) -> String {
        p.id.as_ref()
            .map(|id| format!("id:{id}"))
            .unwrap_or_else(|| format!("name:{}", p.name))
    }
    pub fn favorite(&self, p: &Pack) -> bool {
        self.data.favorites.contains(&Self::favorite_key(p))
    }
    pub fn toggle(&mut self, p: &Pack) -> Res<()> {
        if self.invalid {
            return Err("Check motion-profiles.json".into());
        }
        let mut next = self.data.clone();
        let k = Self::favorite_key(p);
        if !next.favorites.remove(&k) {
            next.favorites.insert(k);
        }
        model::atomic_json(&path(), &next)?;
        self.data = next;
        Ok(())
    }

    pub fn load() -> Self {
        let mut p = Self::default();
        match std::fs::read(path()) {
            Ok(data) => match serde_json::from_slice(&data) {
                Ok(v) => p.data = v,
                Err(_) => p.invalid = true,
            },
            Err(e) => p.invalid = e.kind() != io::ErrorKind::NotFound,
        }
        p
    }
    pub fn refresh(&mut self, force: bool) -> bool {
        if self.data.apps.is_empty() {
            return self.mode.take().is_some();
        }
        if !force && self.last.is_some_and(|t| t.elapsed().as_millis() < 180) {
            return false;
        }
        self.last = Some(Instant::now());
        let hwnd = unsafe { GetForegroundWindow() };
        if !force && self.window == hwnd as usize {
            return false;
        }
        self.window = hwnd as usize;
        let mode = current_exe(hwnd).and_then(|path| self.data.apps.get(&path).copied());
        let changed = mode != self.mode;
        self.mode = mode;
        changed
    }
    pub fn effective(&self, s: &Settings) -> Settings {
        let mut out = s.clone();
        if let Some(mode) = self.mode {
            out.trail_enabled = mode != Mode::Off;
            out.effect_orbit = Some(mode == Mode::Orbit);
        }
        out
    }
    pub unsafe fn register(&mut self, hwnd: HWND) -> Res<()> {
        if self.data.hotkey
            && unsafe { RegisterHotKey(hwnd, KEY_ID, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x50) }
                == 0
        {
            self.data.hotkey = false;
            return Err("Ctrl+Alt+P is unavailable".into());
        }
        Ok(())
    }
    pub unsafe fn menu(&mut self, hwnd: HWND, en: bool, scale: u32) -> Res<()> {
        unsafe {
            if self.invalid {
                return Err("Check motion-profiles.json".into());
            }
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return Err(io::Error::last_os_error().into());
            }
            let labels = if en {
                [
                    "Pause with Ctrl+Alt+P",
                    "Disable effects for…",
                    "Use trail for…",
                    "Use ring for…",
                ]
            } else {
                [
                    "Пауза по Ctrl+Alt+P",
                    "Отключить эффекты для…",
                    "Включить след для…",
                    "Включить кольцо для…",
                ]
            };
            for (i, text) in labels.iter().enumerate() {
                AppendMenuW(
                    menu,
                    if i == 0 && self.data.hotkey {
                        MF_CHECKED
                    } else {
                        MF_STRING
                    },
                    i + 1,
                    wide(text).as_ptr(),
                );
            }
            if !self.data.apps.is_empty() {
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
            }
            for (i, (app, mode)) in self.data.apps.iter().enumerate() {
                let action = if en { "Remove" } else { "Удалить" };
                AppendMenuW(
                    menu,
                    MF_STRING,
                    i + 5,
                    wide(&format!("{action} · {mode:?} · {}", app.replace("&", "&&"))).as_ptr(),
                );
            }
            let mut pt = POINT {
                x: scaled(PROFILES.0, scale),
                y: scaled(PROFILES.1 + PROFILES.3, scale),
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
            let before = self.data.clone();
            match id {
                0 => return Ok(()),
                1 => {
                    self.data.hotkey = !self.data.hotkey;
                    if self.data.hotkey {
                        self.register(hwnd)?;
                    } else {
                        UnregisterHotKey(hwnd, KEY_ID);
                    }
                }
                2..=4 => {
                    let Some(file) = pick_executable(hwnd) else {
                        return Ok(());
                    };
                    self.data.apps.insert(
                        file.to_string_lossy().to_lowercase(),
                        [Mode::Off, Mode::Trail, Mode::Orbit][id as usize - 2],
                    );
                }
                _ => {
                    if let Some(app) = self.data.apps.keys().nth(id as usize - 5).cloned() {
                        self.data.apps.remove(&app);
                    }
                }
            }
            if let Err(e) = model::atomic_json(&path(), &self.data) {
                if id == 1 {
                    UnregisterHotKey(hwnd, KEY_ID);
                }
                self.data = before;
                if id == 1 {
                    self.register(hwnd)?;
                }
                return Err(e);
            }
            Ok(())
        }
    }
}
#[test]
fn profiles_keep_the_shape_and_default_preferences() {
    let settings = Settings::default();
    let mut p = Profiles::default();
    p.mode = Some(Mode::Orbit);
    assert!(p.effective(&settings).orbit());
    assert_eq!(p.effective(&settings).scheme, "ION");
    p.mode = Some(Mode::Off);
    assert!(!p.effective(&settings).trail_enabled);
    p.mode = None;
    assert_eq!(p.effective(&settings), settings);
}
