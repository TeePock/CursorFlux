use super::*;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, TryRecvError},
};
const BACK: R = R(30, 766, 166, 45);
const SAVE: R = R(855, 766, 225, 45);
const BASE: R = R(664, 92, 416, 42);
fn row(i: usize) -> R {
    R(
        30 + (i / 9) as i32 * 532,
        161 + (i % 9) as i32 * 63,
        518,
        56,
    )
}
pub(super) struct Intake {
    rx: Option<Receiver<Res<model::Review>>>,
    cancel: Arc<AtomicBool>,
    review: Option<model::Review>,
    focus: usize,
    worker: Option<std::thread::JoinHandle<()>>,
}
impl Drop for Intake {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        if let Some(job) = self.worker.take() {
            if job.is_finished() {
                let _ = job.join();
            }
        }
    }
}
impl Intake {
    pub fn start(path: PathBuf, role: &'static str, base: Pack, merge: bool) -> Self {
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let (tx, rx) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            let _ = tx.send(model::Review::prepare(
                &path,
                role,
                Some(base),
                merge,
                &flag,
            ));
        });
        Self {
            rx: Some(rx),
            cancel,
            review: None,
            focus: 0,
            worker: Some(worker),
        }
    }
    pub fn example(path: PathBuf, base: Pack) -> Res<Self> {
        let mut view = Self::start(path, "Arrow", base, false);
        view.review = Some(view.rx.take().unwrap().recv()??);
        Ok(view)
    }
    pub fn poll(&mut self) -> Res<bool> {
        let Some(rx) = &self.rx else { return Ok(false) };
        match rx.try_recv() {
            Ok(result) => {
                self.review = Some(result?);
                self.rx = None;
                Ok(true)
            }
            Err(TryRecvError::Empty) => Ok(false),
            Err(_) => Err("Import interrupted".into()),
        }
    }
    pub unsafe fn draw(&self, c: &Canvas, draft: &Settings) {
        unsafe {
            let en = c.english;
            c.text(
                R(32, 15, 1000, 54),
                if en {
                    "Review pointers"
                } else {
                    "Импорт указателей"
                },
                28,
                TEXT,
                true,
                DT_LEFT,
            );
            c.button(
                BACK,
                if en {
                    "Cancel  ·  Esc"
                } else {
                    "Отмена  ·  Esc"
                },
                self.focus == 19,
                false,
                false,
            );
            let Some(r) = &self.review else {
                c.text(
                    R(30, 100, 900, 60),
                    if en {
                        "Checking files…"
                    } else {
                        "Проверка файлов…"
                    },
                    20,
                    ACC,
                    false,
                    DT_LEFT,
                );
                return;
            };
            let count = r.chosen.iter().flatten().count();
            let summary = if en {
                format!("{count} of 17 assigned   ·   {} files", r.files.len())
            } else {
                format!(
                    "Назначено {count} из 17   ·   Файлов в наборе — {}",
                    r.files.len()
                )
            };
            c.text(R(32, 84, 612, 48), &summary, 17, ACC, true, DT_LEFT);
            let source = if r.use_base {
                r.base.as_ref().map(|p| p.name.as_str()).unwrap_or("ION")
            } else {
                if en { "Auto" } else { "Авто" }
            };
            c.button(
                BASE,
                &format!(
                    "{}  ·  {source}",
                    if en {
                        "Fill missing from"
                    } else {
                        "Заполнить пропуски"
                    }
                ),
                r.use_base,
                false,
                self.focus == 17,
            );
            for (i, role) in ROLES.iter().enumerate() {
                let rect = row(i);
                let selected = r.chosen[i].map(|n| &r.files[n]);
                let dup = r
                    .files
                    .iter()
                    .filter(|f| f.suggested == Some(role.key))
                    .count()
                    > 1;
                c.round(rect, 10, PANEL, if i == self.focus { ACC } else { STROKE });
                c.glyph(
                    R(rect.0 + 12, rect.1 + 10, 36, 36),
                    r.pack.preset.as_ref().unwrap_or(draft),
                    &r.pack,
                    role.key,
                    0.,
                    PANEL,
                );
                c.text(
                    R(rect.0 + 60, rect.1, 130, 56),
                    role.label,
                    15,
                    TEXT,
                    true,
                    DT_LEFT,
                );
                c.text(
                    R(rect.0 + 192, rect.1, 286, 56),
                    selected.map(|f| f.name.as_str()).unwrap_or(source),
                    14,
                    if dup {
                        rgb(244, 205, 127)
                    } else if selected.is_some() {
                        ACC
                    } else {
                        MUTED
                    },
                    false,
                    DT_LEFT,
                );
                c.text(
                    R(rect.0 + 477, rect.1, 35, 56),
                    "⌄",
                    18,
                    MUTED,
                    false,
                    DT_CENTER,
                );
            }
            c.text(
                R(220, 768, 617, 42),
                if en {
                    "Select a row to change its file. Yellow marks duplicates."
                } else {
                    "Нажмите на роль для замены файла. Жёлтым отмечены дубликаты."
                },
                14,
                MUTED,
                false,
                DT_LEFT,
            );
            c.button(
                SAVE,
                if en {
                    "Add to library"
                } else {
                    "В библиотеку"
                },
                false,
                true,
                self.focus == 18,
            );
        }
    }
    pub fn key(&mut self, k: usize) -> Option<(i32, i32)> {
        match k as u16 {
            VK_UP => self.focus = (self.focus + 19) % 20,
            VK_DOWN | VK_TAB => self.focus = (self.focus + 1) % 20,
            VK_LEFT | VK_RIGHT => self.focus = (self.focus + 9) % 18,
            VK_RETURN | VK_SPACE => {
                let r = match self.focus {
                    17 => BASE,
                    18 => SAVE,
                    19 => BACK,
                    i => row(i),
                };
                return Some((r.0 + 8, r.1 + 8));
            }
            _ => {}
        }
        None
    }
    pub unsafe fn click(&mut self, hwnd: HWND, x: i32, y: i32) -> Res<Option<Option<Pack>>> {
        unsafe {
            if BACK.hit(x, y) {
                return Ok(Some(None));
            }
            let Some(r) = &mut self.review else {
                return Ok(None);
            };
            if SAVE.hit(x, y) {
                return Ok(Some(Some(r.save()?)));
            }
            if BASE.hit(x, y) {
                r.use_base = !r.use_base;
                r.rebuild();
                self.focus = 17;
            }
            if let Some(i) = (0..17).find(|&i| row(i).hit(x, y)) {
                self.focus = i;
                let menu = CreatePopupMenu();
                if menu.is_null() {
                    return Err(io::Error::last_os_error().into());
                }
                AppendMenuW(menu, MF_STRING, 1, wide("Auto").as_ptr());
                for (n, file) in r.files.iter().enumerate() {
                    let flags = if r.chosen[i] == Some(n) {
                        MF_CHECKED
                    } else {
                        MF_STRING
                    };
                    AppendMenuW(
                        menu,
                        flags,
                        n + 2,
                        wide(&file.name.replace("&", "&&")).as_ptr(),
                    );
                }
                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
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
                if id > 0 {
                    r.chosen[i] = (id as usize).checked_sub(2);
                    r.rebuild();
                }
            }
            Ok(None)
        }
    }
}
