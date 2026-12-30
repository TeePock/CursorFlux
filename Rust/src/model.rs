use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DestroyCursor, LoadCursorFromFileW, SPI_SETCURSORS, SetSystemCursor, SystemParametersInfoW,
};
use winreg::{RegKey, RegValue, enums::*};
pub type Res<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
pub fn pathwide(p: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    p.as_os_str().encode_wide().chain(Some(0)).collect()
}
#[cfg(test)]
thread_local! {static TEST_ROOT:std::cell::RefCell<Option<PathBuf>>=const{std::cell::RefCell::new(None)};}
pub fn app_dir() -> PathBuf {
    #[cfg(test)]
    if let Some(dir) = TEST_ROOT.with(|v| v.borrow().clone()) {
        return dir;
    }
    std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned()
}
pub fn legacy_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join("CursorFlux")
        .join("App")
}
pub fn now_id() -> String {
    format!(
        "{}-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis(),
        std::process::id()
    )
}
pub fn atomic_json<T: Serialize>(path: &Path, val: &T) -> Res<()> {
    let tmp = path.with_extension("tmp");
    let mut f = fs::File::create(&tmp)?;
    serde_json::to_writer_pretty(&mut f, val)?;
    f.sync_all()?;
    drop(f);
    if path.exists() {
        unsafe {
            use windows_sys::Win32::Storage::FileSystem::{
                MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
            };
            if MoveFileExW(
                pathwide(&tmp).as_ptr(),
                pathwide(path).as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            ) == 0
            {
                return Err(io::Error::last_os_error().into());
            }
        }
    } else {
        fs::rename(tmp, path)?;
    }
    Ok(())
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Settings {
    pub accent: i32,
    pub trail_milliseconds: u32,
    pub trail_width: f32,
    pub pointer_size: u32,
    pub smoothness: u32,
    pub effect_orbit: Option<bool>,
    pub scheme: String,
    pub shape: String,
    pub pack_name: String,
    pub pack_id: Option<String>,
    pub trail_enabled: bool,
    pub no_trail: std::collections::BTreeSet<String>,
    pub enabled: bool,
    pub suspend_fullscreen: bool,
    pub overrides: BTreeMap<String, String>,
    pub orbit_response: u32,
    pub click_pulse: bool,
    pub click_ms: u32,
    pub clicks: BTreeMap<String, crate::motion::Click>,
    pub pulse_strength: f32,
    pub keep_default: bool,
    pub ui_scale: u32,
    pub english: bool,
    pub auto_update: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            accent: 0xff2ed8cb_u32 as i32,
            trail_milliseconds: 170,
            trail_width: 2.4,
            pointer_size: 17,
            smoothness: 3,
            effect_orbit: None,
            scheme: "ION".into(),
            shape: "Dart".into(),
            pack_name: "ION".into(),
            pack_id: None,
            trail_enabled: true,
            no_trail: Default::default(),
            enabled: false,
            suspend_fullscreen: true,
            overrides: BTreeMap::new(),
            orbit_response: 26,
            click_pulse: true,
            click_ms: 400,
            clicks: BTreeMap::new(),
            pulse_strength: 4.5,
            keep_default: false,
            ui_scale: 0,
            english: false,
            auto_update: false,
        }
    }
}
impl Settings {
    pub fn without_trail(&self) -> bool {
        self.effect_orbit.is_none()
            && (self.classic().is_some() || self.no_trail.contains(&self.scheme))
    }
    pub fn orbit(&self) -> bool {
        !self.without_trail() && self.effect_orbit.unwrap_or(self.scheme == "ORBIT")
    }
    pub fn load() -> Res<Self> {
        let p = app_dir().join("settings.json");
        let legacy = legacy_dir().join("settings.json");
        let p = if p.try_exists()? {
            p
        } else if legacy.try_exists()? {
            legacy
        } else {
            return Ok(Self::default());
        };
        let bytes = fs::read(&p)?;
        let mut s = serde_json::from_slice::<Self>(&bytes).map_err(|e| {
            let copy = p.with_extension(format!("invalid-{}.json", now_id()));
            match fs::copy(&p, &copy) {
                Ok(_) => format!(
                    "Настройки повреждены. Копия сохранена в {}. {e}",
                    copy.display()
                ),
                Err(err) => format!("Не удалось сохранить копию настроек: {err}"),
            }
        })?;
        s.normalize();
        Ok(s)
    }
    fn normalize(&mut self) {
        let s = self;
        if s.kind().is_none()
            && s.classic().is_none()
            && !matches!(s.scheme.as_str(), "ION" | "ORBIT" | "SYSTEM")
        {
            s.scheme = "SYSTEM".into()
        }
        s.pointer_size = s.pointer_size.clamp(12, 26);
        s.click_ms = s.click_ms.clamp(150, 650);
        s.trail_milliseconds = s.trail_milliseconds.clamp(70, 330);
        s.trail_width = s.trail_width.clamp(1.2, 5.0);
        s.smoothness = s.smoothness.clamp(1, 4);
        s.orbit_response = s.orbit_response.clamp(12, 65);
        s.pulse_strength = s.pulse_strength.clamp(1.0, 8.0);
        if ![0, 100, 125, 150, 175, 200].contains(&s.ui_scale) {
            s.ui_scale = 0;
        }
    }
    pub fn save(&self) -> Res<()> {
        atomic_json(&app_dir().join("settings.json"), self)
    }
    pub fn rgb(&self) -> [u8; 3] {
        let k = self.accent as u32;
        [(k >> 16) as u8, (k >> 8) as u8, k as u8]
    }
    pub fn style(&self, key: &str) -> &str {
        self.overrides
            .get(key)
            .map(|s| s.as_str())
            .unwrap_or(&self.shape)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Role {
    pub key: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
    pub id: usize,
}
pub const ROLES: [Role; 17] = [
    Role {
        key: "Arrow",
        label: "Указатель",
        hint: "Стандартный выбор",
        id: 32512,
    },
    Role {
        key: "Hand",
        label: "Ссылка",
        hint: "Интерактивная ссылка",
        id: 32649,
    },
    Role {
        key: "IBeam",
        label: "Текст",
        hint: "Редактирование текста",
        id: 32513,
    },
    Role {
        key: "Wait",
        label: "Загрузка",
        hint: "Ожидание",
        id: 32514,
    },
    Role {
        key: "AppStarting",
        label: "Фон",
        hint: "Приложение запускается",
        id: 32650,
    },
    Role {
        key: "Crosshair",
        label: "Точность",
        hint: "Перекрестие",
        id: 32515,
    },
    Role {
        key: "SizeWE",
        label: "Ширина",
        hint: "Горизонтальный размер",
        id: 32644,
    },
    Role {
        key: "SizeNS",
        label: "Высота",
        hint: "Вертикальный размер",
        id: 32645,
    },
    Role {
        key: "SizeNWSE",
        label: "Диаг. ↘",
        hint: "Диагональное изменение",
        id: 32642,
    },
    Role {
        key: "SizeNESW",
        label: "Диаг. ↗",
        hint: "Диагональное изменение",
        id: 32643,
    },
    Role {
        key: "SizeAll",
        label: "Сдвиг",
        hint: "Четыре направления",
        id: 32646,
    },
    Role {
        key: "No",
        label: "Запрет",
        hint: "Недоступное действие",
        id: 32648,
    },
    Role {
        key: "UpArrow",
        label: "Альтерн.",
        hint: "Альтернативный выбор",
        id: 32516,
    },
    Role {
        key: "Help",
        label: "Справка",
        hint: "Помощь",
        id: 32651,
    },
    Role {
        key: "NWPen",
        label: "Перо",
        hint: "Рукописный ввод",
        id: 32631,
    },
    Role {
        key: "Pin",
        label: "Метка",
        hint: "Выбор места",
        id: 32671,
    },
    Role {
        key: "Person",
        label: "Контакт",
        hint: "Выбор человека",
        id: 32672,
    },
];
pub const STYLES: [&str; 4] = ["Dart", "Outline", "Compact", "Diamond"];
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Pack {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub preset: Option<Settings>,
    pub name: String,
    pub kind: String,
    pub paths: BTreeMap<String, PathBuf>,
}
fn stock(suffix: &str) -> BTreeMap<String, PathBuf> {
    let base =
        PathBuf::from(std::env::var_os("WINDIR").unwrap_or("C:\\Windows".into())).join("Cursors");
    [
        ("Arrow", "aero_arrow"),
        ("Help", "aero_helpsel"),
        ("AppStarting", "aero_working"),
        ("Wait", "aero_busy"),
        ("Crosshair", "cross_r"),
        ("IBeam", "beam_r"),
        ("NWPen", "aero_pen"),
        ("No", "aero_unavail"),
        ("SizeNS", "aero_ns"),
        ("SizeWE", "aero_ew"),
        ("SizeNWSE", "aero_nwse"),
        ("SizeNESW", "aero_nesw"),
        ("SizeAll", "aero_move"),
        ("UpArrow", "aero_up"),
        ("Hand", "aero_link"),
        ("Pin", "aero_pin"),
        ("Person", "aero_person"),
    ]
    .iter()
    .map(|(r, n)| {
        let ext = if matches!(*r, "AppStarting" | "Wait") {
            "ani"
        } else {
            "cur"
        };
        let suf = if n.starts_with("aero_") { suffix } else { "" };
        (r.to_string(), base.join(format!("{n}{suf}.{ext}")))
    })
    .collect()
}
const ORDER: [&str; 17] = [
    "Arrow",
    "Help",
    "AppStarting",
    "Wait",
    "Crosshair",
    "IBeam",
    "NWPen",
    "No",
    "SizeNS",
    "SizeWE",
    "SizeNWSE",
    "SizeNESW",
    "SizeAll",
    "UpArrow",
    "Hand",
    "Pin",
    "Person",
];
pub fn is_cursor(p: &Path) -> bool {
    p.extension()
        .and_then(|s| s.to_str())
        .map(|e| e.eq_ignore_ascii_case("cur") || e.eq_ignore_ascii_case("ani"))
        .unwrap_or(false)
}
fn expand(s: &str) -> PathBuf {
    let mut text = s.trim().trim_matches('"').to_owned();
    for _ in 0..8 {
        let Some(i) = text.find('%') else { break };
        let Some(n) = text[i + 1..].find('%') else {
            break;
        };
        let j = i + 1 + n;
        let Ok(value) = std::env::var(&text[i + 1..j]) else {
            break;
        };
        text.replace_range(i..=j, &value);
    }
    PathBuf::from(text)
}
fn read_index(root: &Path) -> Res<Vec<Pack>> {
    let index = root.join("Packs/index.json");
    if !index.try_exists()? {
        return Ok(vec![]);
    }
    let mut list: Vec<Pack> = serde_json::from_slice(&fs::read(index)?)?;
    for p in &mut list {
        for path in p.paths.values_mut() {
            if path.is_relative() {
                if path
                    .components()
                    .any(|c| !matches!(c, std::path::Component::Normal(_)))
                {
                    return Err("Некорректный путь набора".into());
                }
                *path = root.join("Packs").join(&*path);
            }
        }
    }
    Ok(list)
}
fn imports(root: &Path) -> Vec<Pack> {
    read_index(root).unwrap_or_default()
}
fn store_index(mut list: Vec<Pack>) -> Res<()> {
    let root = app_dir().join("Packs");
    let index = root.join("index.json");
    if index.try_exists()? {
        fs::copy(&index, root.join("index.previous.json"))?;
    }
    for p in &mut list {
        for path in p.paths.values_mut() {
            if let Ok(rel) = path.strip_prefix(&root) {
                *path = rel.to_owned();
            }
        }
    }
    atomic_json(&index, &list)
}
pub fn edit_pack(name: &str, new: Option<&str>) -> Res<()> {
    let mut list = read_index(&app_dir())?;
    let i = list
        .iter()
        .position(|p| p.name == name)
        .ok_or("Можно изменять только локальные наборы")?;
    if let Some(new) = new {
        if new.is_empty() || catalog().iter().any(|p| p.name.eq_ignore_ascii_case(new)) {
            return Err("Введите уникальное имя".into());
        }
        list[i].name = new.into();
    } else {
        list.remove(i);
    }
    store_index(list)
}
pub fn catalog() -> Vec<Pack> {
    let mut packs = vec![
        Pack {
            id: None,
            preset: None,
            name: "ION".into(),
            kind: "НОВЫЙ".into(),
            paths: BTreeMap::new(),
        },
        Pack {
            id: None,
            preset: None,
            name: "ORBIT".into(),
            kind: "НОВЫЙ".into(),
            paths: BTreeMap::new(),
        },
    ];
    for k in crate::motion::STYLES {
        packs.push(Pack {
            id: None,
            preset: None,
            name: k.name().into(),
            kind: "НОВЫЙ".into(),
            paths: BTreeMap::new(),
        });
    }
    // Resolve the stock companion cursors on the local Windows installation.
    let mut companions = stock("");
    companions.retain(|role, path| role != "Arrow" && path.is_file());
    for kind in crate::classic::ALL {
        packs.push(Pack {
            id: None,
            preset: None,
            name: kind.name().into(),
            kind: "КЛАССИКА".into(),
            paths: companions.clone(),
        });
    }
    for (s, n) in [
        ("", "Windows — стандарт"),
        ("_l", "Windows — крупный"),
        ("_xl", "Windows — очень крупный"),
    ] {
        packs.push(Pack {
            id: None,
            preset: None,
            name: n.into(),
            kind: "WINDOWS".into(),
            paths: stock(s),
        });
    }
    for (h, path) in [
        (HKEY_CURRENT_USER, r"Control Panel\Cursors\Schemes"),
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Control Panel\Cursors\Schemes",
        ),
        (HKEY_LOCAL_MACHINE, r"Control Panel\Cursors\Schemes"),
    ] {
        if let Ok(k) = RegKey::predef(h).open_subkey(path) {
            for (name, _) in k.enum_values().flatten() {
                if packs.iter().any(|p| p.name == name) {
                    continue;
                }
                if let Ok(v) = k.get_value::<String, _>(&name) {
                    let mut m = stock("");
                    for (i, f) in v.split(',').take(17).enumerate() {
                        let f = expand(f);
                        if is_cursor(&f) && f.exists() {
                            m.insert(ORDER[i].into(), f);
                        }
                    }
                    packs.push(Pack {
                        id: None,
                        preset: None,
                        name,
                        kind: "СХЕМА".into(),
                        paths: m,
                    });
                }
            }
        }
    }
    if let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Control Panel\Cursors") {
        let mut m = stock("");
        for r in ROLES {
            if let Ok(v) = k.get_value::<String, _>(r.key) {
                let p = expand(&v);
                if is_cursor(&p)
                    && p.exists()
                    && !p.starts_with(cursorroot())
                    && !p.starts_with(app_dir().join("Cursors"))
                    && !p.starts_with(legacy_dir().join("Cursors"))
                {
                    m.insert(r.key.into(), p);
                }
            }
        }
        packs.push(Pack {
            id: None,
            preset: None,
            name: "Текущая схема Windows".into(),
            kind: "ТЕКУЩАЯ".into(),
            paths: m,
        });
    }
    for p in imports(&legacy_dir())
        .into_iter()
        .chain(imports(&app_dir()))
    {
        if !packs.iter().any(|q| q.name == p.name) {
            packs.push(p);
        }
    }
    packs
}
pub fn validate(path: &Path) -> Res<()> {
    let n = fs::metadata(path)?.len();
    if !is_cursor(path) || n > 12 * 1024 * 1024 {
        return Err("Ожидается .cur/.ani размером до 12 МБ".into());
    }
    unsafe {
        let h = LoadCursorFromFileW(pathwide(path).as_ptr());
        if h.is_null() {
            return Err(format!("Windows отклонила {}", path.display()).into());
        }
        DestroyCursor(h);
    }
    Ok(())
}
pub fn export_zip(path: &Path, s: &Settings, pack: &Pack) -> Res<()> {
    use zip::write::SimpleFileOptions;
    let dir = app_dir().join(format!("Export-{}", now_id()));
    fs::create_dir(&dir)?;
    let result = (|| -> Res<()> {
        let files = crate::art::generate(s, pack, &dir)?;
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let mut total = 0;
        for (role, file) in files {
            let bytes = fs::read(&file)?;
            total += bytes.len();
            if total > 80 * 1024 * 1024 {
                return Err("Размер набора превышает 80 МБ".into());
            }
            zip.start_file(
                format!("{}.{}", role, file.extension().unwrap().to_string_lossy()),
                SimpleFileOptions::default(),
            )?;
            zip.write_all(&bytes)?;
        }
        let mut clean = s.clone();
        clean.enabled = false;
        clean.keep_default = false;
        clean.ui_scale = 0;
        clean.pack_name.clear();
        clean.clicks.retain(|name, _| name == &clean.scheme);
        clean.no_trail.retain(|name| name == &clean.scheme);
        clean.pack_id = None;
        clean.english = false;
        clean.auto_update = false;
        zip.start_file("cursorflux-v1.json", SimpleFileOptions::default())?;
        zip.write_all(&serde_json::to_vec(&clean)?)?;
        let bytes = zip.finish()?.into_inner();
        let mut output = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?;
        if let Err(e) = output.write_all(&bytes).and_then(|_| output.sync_all()) {
            drop(output);
            let _ = fs::remove_file(path);
            return Err(e.into());
        }
        Ok(())
    })();
    if let Ok(entries) = fs::read_dir(&dir) {
        for f in entries.flatten() {
            if is_cursor(&f.path()) {
                let _ = fs::remove_file(f.path());
            }
        }
    }
    let _ = fs::remove_dir(dir);
    result
}
fn canonical(name: &str) -> Option<&'static str> {
    let n: String = Path::new(name)
        .file_stem()?
        .to_string_lossy()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let rules: [(&str, &[&str]); 17] = [
        ("AppStarting", &["appstarting", "working", "background"]),
        ("SizeNWSE", &["nwse", "diagonal1", "size1"]),
        ("SizeNESW", &["nesw", "diagonal2", "size2"]),
        ("SizeWE", &["sizewe", "horizontal", "ew", "size3"]),
        ("SizeNS", &["sizens", "vertical", "ns", "size4"]),
        ("SizeAll", &["sizeall", "move", "allmove"]),
        ("Crosshair", &["crosshair", "cross", "precision"]),
        ("IBeam", &["ibeam", "beam", "text"]),
        ("Hand", &["hand", "link", "pointing"]),
        ("Wait", &["busy", "wait", "loading"]),
        ("No", &["unavail", "nodrop", "forbidden", "no"]),
        ("Help", &["help", "helpsel", "question"]),
        ("NWPen", &["pen", "handwriting"]),
        ("UpArrow", &["uparrow", "alternate", "up"]),
        ("Pin", &["pin", "location"]),
        ("Person", &["person", "contact"]),
        ("Arrow", &["arrow", "normal", "pointer", "default"]),
    ];
    for (key, tokens) in rules {
        if tokens.contains(&n.as_str()) {
            return Some(key);
        }
    }
    for (key, tokens) in rules {
        if tokens
            .iter()
            .any(|t| n.ends_with(t) || (t.len() > 2 && n.starts_with(t)))
        {
            return Some(key);
        }
    }
    None
}
fn folder_files(root: &Path) -> Res<Vec<PathBuf>> {
    let mut files = vec![];
    let mut stack = vec![root.to_owned()];
    let mut count = 0;
    while let Some(dir) = stack.pop() {
        for e in fs::read_dir(dir)? {
            count += 1;
            if count > 1000 {
                return Err("В папке более 1000 объектов".into());
            }
            let e = e?;
            let ft = e.file_type()?;
            if ft.is_dir() {
                stack.push(e.path())
            } else if ft.is_file() && is_cursor(&e.path()) {
                files.push(e.path());
            }
        }
    }
    files.sort();
    Ok(files)
}
mod intake;
pub use intake::{Review, import};
#[derive(Serialize, Deserialize)]
struct Backup {
    key: String,
    bytes: Option<Vec<u8>>,
    expand: bool,
}
pub fn storage_for(app: &Path) -> PathBuf {
    // Finish old portable sessions in place so their registry paths remain valid.
    if app.join("cursor-backup.json").try_exists().unwrap_or(true) {
        return app.to_owned();
    }
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .map(|p| p.join("CursorFlux/Runtime"))
        .unwrap_or_else(|| app.to_owned())
}
pub fn backupfile() -> PathBuf {
    storage_for(&app_dir()).join("cursor-backup.json")
}
fn cursorroot() -> PathBuf {
    storage_for(&app_dir()).join("Cursors")
}
fn read_backup(path: &Path) -> Res<Vec<Backup>> {
    checked_rows(serde_json::from_slice(&fs::read(path)?)?)
}
fn checked_rows(rows: Vec<Backup>) -> Res<Vec<Backup>> {
    if rows.len() != ROLES.len()
        || ROLES
            .iter()
            .any(|r| rows.iter().filter(|v| v.key == r.key).count() != 1)
    {
        return Err("Повреждена резервная копия схемы".into());
    }
    Ok(rows)
}
fn write_row(key: &RegKey, v: Backup) -> Res<()> {
    if let Some(bytes) = v.bytes {
        key.set_raw_value(
            &v.key,
            &RegValue {
                bytes,
                vtype: if v.expand { REG_EXPAND_SZ } else { REG_SZ },
            },
        )?;
    } else if let Err(e) = key.delete_value(&v.key) {
        if e.kind() != io::ErrorKind::NotFound {
            return Err(e.into());
        }
    }
    Ok(())
}
pub fn apply(s: &Settings, pack: &Pack) -> Res<usize> {
    apply_with(s, pack, || Ok(()))
}
fn journal() -> PathBuf {
    storage_for(&app_dir()).join("apply-pending.json")
}
type Paths = BTreeMap<String, PathBuf>;
#[derive(Serialize, Deserialize)]
struct Pending {
    before: Vec<Backup>,
    written: Paths,
    previous_paths: Option<Paths>,
    first: bool,
    settings_root: PathBuf,
    settings_before: Option<Settings>,
    settings_after: Settings,
}
fn manifest_path() -> PathBuf {
    storage_for(&app_dir()).join("active-paths.json")
}
fn previous_paths() -> Res<Option<Paths>> {
    let path = manifest_path();
    if path.try_exists()? {
        let paths: Paths = serde_json::from_slice(&fs::read(path)?)?;
        if ROLES.iter().any(|r| !paths.contains_key(r.key)) {
            return Err("Неполная карта указателей".into());
        }
        Ok(Some(paths))
    } else {
        Ok(None)
    }
}
// Only the live Arrow slot is replaced. The complete static CUR stays on disk
// and in the registry, so SPI_SETCURSORS always brings back a usable pointer.
fn runtime_arrow(mask: bool) -> Res<()> {
    let paths = previous_paths()?.ok_or("Missing active pointer map")?;
    let arrow = &paths["Arrow"];
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Control Panel\Cursors")?;
    if Path::new(&key.get_value::<String, _>("Arrow")?) != arrow {
        return Err("Windows cursor changed outside CursorFlux".into());
    }
    let h = if mask {
        // Monochrome AND=1, XOR=0 leaves every screen pixel untouched.
        let and_bits = [0xffu8; 128];
        let xor_bits = [0u8; 128];
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::CreateCursor(
                std::ptr::null_mut(),
                0,
                0,
                32,
                32,
                and_bits.as_ptr().cast(),
                xor_bits.as_ptr().cast(),
            )
        }
    } else {
        unsafe { LoadCursorFromFileW(pathwide(arrow).as_ptr()) }
    };
    if h.is_null() {
        return Err("Failed to load runtime arrow".into());
    }
    unsafe {
        if SetSystemCursor(h, 32512) == 0 {
            let error = io::Error::last_os_error();
            DestroyCursor(h);
            return Err(error.into());
        }
    }
    Ok(())
}
// An out-of-process reader survives an abort, unlike Drop. It never writes
// registry values and only reloads the current Windows scheme on a broken pipe.
pub fn watch_arrow() -> Res<()> {
    use std::io::Read;
    let mut pipe = io::stdin().lock();
    let mut byte = [0];
    pipe.read_exact(&mut byte)?;
    if byte != *b"A" {
        return Err("Invalid guard request".into());
    }
    let mut out = io::stdout().lock();
    out.write_all(b"R")?;
    out.flush()?;
    if pipe.read_exact(&mut byte).is_err() || byte != *b"D" {
        reload_scheme()?;
    }
    Ok(())
}
fn reload_scheme() -> Res<()> {
    if unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, std::ptr::null_mut(), 0) } == 0 {
        return Err(io::Error::last_os_error().into());
    }
    Ok(())
}
pub struct ArrowGuard {
    watcher: std::process::Child,
    masked: bool,
}
impl ArrowGuard {
    pub fn start() -> Res<Self> {
        use std::{
            io::Read,
            process::{Command, Stdio},
        };
        let mut watcher = Command::new(std::env::current_exe()?)
            .arg("--watch-arrow")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        watcher.stdin.as_mut().unwrap().write_all(b"A")?;
        let mut response = [0];
        watcher.stdout.take().unwrap().read_exact(&mut response)?;
        if response != *b"R" {
            return Err("Arrow recovery unavailable".into());
        }
        Ok(Self {
            watcher,
            masked: false,
        })
    }
    pub fn mask(&mut self) -> Res<()> {
        if !self.masked {
            if self.watcher.try_wait()?.is_some() {
                return Err("Arrow guard exited".into());
            }
            runtime_arrow(true)?;
            self.masked = true;
        }
        Ok(())
    }
    pub fn restore(&mut self) -> Res<()> {
        if self.masked {
            runtime_arrow(false).or_else(|_| reload_scheme())?;
            self.masked = false;
        }
        Ok(())
    }
    // Disposable Windows integration test. Closing the pipe without a "D"
    // exercises the same recovery path as an unexpected parent exit.
    pub fn test_disconnect(mut self) -> Res<()> {
        drop(self.watcher.stdin.take());
        if !self.watcher.wait()?.success() {
            return Err("Cursor recovery process failed".into());
        }
        self.masked = false;
        Ok(())
    }
    pub fn alive(&mut self) -> bool {
        matches!(self.watcher.try_wait(), Ok(None))
    }
}
impl Drop for ArrowGuard {
    fn drop(&mut self) {
        if self.restore().is_ok()
            && let Some(pipe) = self.watcher.stdin.as_mut()
        {
            let _ = pipe.write_all(b"D");
        }
        drop(self.watcher.stdin.take());
        let _ = self.watcher.wait();
    }
}
fn rollback_rows(
    rows: Vec<Backup>,
    expected: Option<&Paths>,
    root: &Path,
    mut current: impl FnMut(&str) -> Res<Option<PathBuf>>,
    mut write: impl FnMut(Backup) -> Res<()>,
) -> Res<()> {
    for row in checked_rows(rows)? {
        let Some(value) = current(&row.key)? else {
            continue;
        };
        if value.starts_with(root)
            && expected.is_none_or(|paths| paths.get(&row.key) == Some(&value))
        {
            write(row)?;
        }
    }
    Ok(())
}
fn restore_rows(rows: Vec<Backup>, expected: Option<&Paths>) -> Res<()> {
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(r"Control Panel\Cursors", KEY_READ | KEY_WRITE)?;
    rollback_rows(
        rows,
        expected,
        &cursorroot(),
        |name| match key.get_value::<String, _>(name) {
            Ok(path) => Ok(Some(path.into())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        },
        |row| write_row(&key, row),
    )?;
    if unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, std::ptr::null_mut(), 0) } == 0 {
        return Err(io::Error::last_os_error().into());
    }
    Ok(())
}
fn remove_if_present(path: &Path) -> Res<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}
pub fn recover() -> Res<bool> {
    let file = journal();
    if !file.try_exists()? {
        return Ok(false);
    }
    let data = fs::read(&file)?;
    if let Ok(pending) = serde_json::from_slice::<Pending>(&data) {
        if ROLES.iter().any(|r| !pending.written.contains_key(r.key)) {
            return Err("Неполный журнал применения".into());
        }
        restore_rows(pending.before, Some(&pending.written))?;
        let path = app_dir().join("settings.json");
        if pending.settings_root == app_dir()
            && path.try_exists()?
            && serde_json::from_slice::<Settings>(&fs::read(&path)?)
                .ok()
                .as_ref()
                == Some(&pending.settings_after)
        {
            if let Some(old) = pending.settings_before {
                atomic_json(&path, &old)?
            } else {
                remove_if_present(&path)?
            }
        }
        if let Some(paths) = pending.previous_paths {
            atomic_json(&manifest_path(), &paths)?
        } else {
            remove_if_present(&manifest_path())?
        }
        if pending.first {
            remove_if_present(&backupfile())?
        }
    } else {
        restore_rows(read_backup(&file)?, None)?;
    }
    fs::remove_file(file)?;
    Ok(true)
}
pub fn apply_with(s: &Settings, pack: &Pack, commit: impl FnOnce() -> Res<()>) -> Res<usize> {
    if journal().try_exists()? {
        return Err("Перезапустите CursorFlux для завершения восстановления".into());
    }
    if app_dir().join("cursor-backup.json").exists()
        && std::env::var_os("LOCALAPPDATA").is_some_and(|p| {
            PathBuf::from(p)
                .join("CursorFlux/Runtime/cursor-backup.json")
                .exists()
        })
    {
        return Err("Обнаружены две сохранённые схемы. Сначала восстановите прежнюю схему.".into());
    }
    let dir = cursorroot().join(now_id());
    let files = crate::art::generate(s, pack, &dir)?;
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(r"Control Panel\Cursors", KEY_READ | KEY_WRITE)?;
    let backup = backupfile();
    let had_backup = backup.try_exists()?;
    if had_backup {
        read_backup(&backup)?;
    }
    let mut old = Vec::new();
    for r in ROLES {
        let item = match key.get_raw_value(r.key) {
            Ok(v) => {
                if !matches!(v.vtype, REG_SZ | REG_EXPAND_SZ) {
                    return Err("Неожиданный тип параметра Windows".into());
                }
                Backup {
                    key: r.key.into(),
                    bytes: Some(v.bytes),
                    expand: v.vtype == REG_EXPAND_SZ,
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Backup {
                key: r.key.into(),
                bytes: None,
                expand: false,
            },
            Err(e) => return Err(e.into()),
        };
        old.push(item);
    }
    let settings_path = app_dir().join("settings.json");
    let settings_before = if settings_path.try_exists()? {
        serde_json::from_slice(&fs::read(settings_path)?).ok()
    } else {
        None
    };
    let pending = Pending {
        before: old,
        written: files.clone(),
        previous_paths: previous_paths()?,
        first: !had_backup,
        settings_root: app_dir(),
        settings_before,
        settings_after: s.clone(),
    };
    atomic_json(&journal(), &pending)?;
    if !had_backup {
        atomic_json(&backup, &pending.before)?;
    }
    let result = (|| -> Res<usize> {
        for r in ROLES {
            let p = files.get(r.key).ok_or("Missing role")?;
            key.set_value(r.key, &p.to_string_lossy().as_ref())?;
        }
        unsafe {
            if SystemParametersInfoW(SPI_SETCURSORS, 0, std::ptr::null_mut(), 0) == 0 {
                return Err(io::Error::last_os_error().into());
            }
        }
        let mut applied = 0;
        for r in ROLES {
            if matches!(
                r.id,
                32512
                    | 32513
                    | 32514
                    | 32515
                    | 32516
                    | 32642
                    | 32643
                    | 32644
                    | 32645
                    | 32646
                    | 32648
                    | 32649
                    | 32650
            ) {
                let h =
                    unsafe { LoadCursorFromFileW(pathwide(files.get(r.key).unwrap()).as_ptr()) };
                if !h.is_null() {
                    unsafe {
                        if SetSystemCursor(h, r.id as u32) != 0 {
                            applied += 1
                        } else {
                            DestroyCursor(h);
                        }
                    }
                }
            }
        }
        if applied != 13 {
            return Err(format!("Только {applied}/13 стандартных ролей обновились").into());
        }
        atomic_json(&manifest_path(), &files)?;
        commit()?;
        fs::remove_file(journal())?;
        let _ = fs::write(
            app_dir().join("active-scheme.txt"),
            format!(
                "{}; {}; 17 files; {applied}/13 runtime cursor slots",
                pack.name, s.shape
            ),
        );
        // A manifest, not the directory name, establishes which files we own.
        if let Some(paths) = pending.previous_paths {
            for (role, file) in paths {
                let Some(parent) = file.parent() else {
                    continue;
                };
                if parent.parent() != Some(cursorroot().as_path())
                    || parent == dir
                    || !is_cursor(&file)
                    || !ROLES.iter().any(|r| r.key == role)
                    || file.file_stem() != Some(std::ffi::OsStr::new(&role))
                    || !parent
                        .symlink_metadata()
                        .is_ok_and(|f| f.is_dir() && !f.is_symlink())
                {
                    continue;
                }
                let _ = fs::remove_file(&file);
                let _ = fs::remove_dir(parent);
            }
        }
        Ok(applied)
    })();
    if let Err(err) = &result {
        if let Err(e) = recover() {
            return Err(format!("{err}. Ошибка отката: {e}").into());
        }
    }
    result
}
pub fn restore() -> Res<()> {
    recover()?;
    let backup = backupfile();
    if backup.try_exists()? {
        let old = read_backup(&backup)?;
        let manifest = manifest_path();
        restore_rows(old, previous_paths()?.as_ref())?;
        fs::remove_file(backup)?;
        let _ = fs::remove_file(manifest);
    }
    Ok(())
}
pub fn snapshot() -> Res<Vec<(String, Option<Vec<u8>>, Option<String>)>> {
    let k = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Control Panel\Cursors")?;
    Ok(ROLES
        .iter()
        .map(|r| {
            let v = k.get_raw_value(r.key).ok();
            (
                r.key.into(),
                v.as_ref().map(|a| a.bytes.clone()),
                v.map(|a| format!("{:?}", a.vtype)),
            )
        })
        .collect())
}

pub fn should_restore_on_exit(keep_default: bool, updating: bool) -> bool {
    !keep_default || updating
}
fn run_command() -> String {
    format!(
        "\"{}\" --background",
        app_dir().join("CursorFluxRust.exe").display()
    )
}
pub fn autostart_enabled() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
        .ok()
        .and_then(|k| k.get_value::<String, _>("CursorFlux").ok())
        .is_some_and(|v| v.eq_ignore_ascii_case(&run_command()))
}
pub fn set_autostart(enabled: bool) -> Res<()> {
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
    let current = key.get_value::<String, _>("CursorFlux").ok();
    if current
        .as_ref()
        .is_some_and(|v| !v.eq_ignore_ascii_case(&run_command()))
    {
        return Err("В автозапуске уже есть другая запись CursorFlux; она не изменена.".into());
    }
    if enabled {
        key.set_value("CursorFlux", &run_command())?;
    } else if current.is_some() {
        key.delete_value("CursorFlux")?;
    }
    Ok(())
}
#[cfg(test)]
mod settings_tests {
    use super::*;
    #[test]
    fn safe_start() {
        assert!(!Settings::default().enabled);
        assert!(!serde_json::from_str::<Settings>("{}").unwrap().enabled);
    }
    #[test]
    fn names() {
        for (file, role) in [
            ("normal.cur", "Arrow"),
            ("no.cur", "No"),
            ("aero_helpsel.cur", "Help"),
            ("aero_arrow.cur", "Arrow"),
            ("link.cur", "Hand"),
        ] {
            assert_eq!(canonical(file), Some(role))
        }
    }
    #[test]
    fn persist_default_logic() {
        assert!(should_restore_on_exit(false, false));
        assert!(!should_restore_on_exit(true, false));
        assert!(should_restore_on_exit(true, true));
    }
    #[test]
    fn settings_serialization() {
        let mut s = Settings::default();
        s.keep_default = true;
        let bytes = serde_json::to_vec(&s).unwrap();
        let round: Settings = serde_json::from_slice(&bytes).unwrap();
        assert!(round.keep_default);
        assert!(!serde_json::from_str::<Settings>("{}").unwrap().keep_default);
    }
    #[test]
    fn startup_command_safe() {
        let cmd = run_command();
        assert!(cmd.starts_with('"'));
        assert!(cmd.ends_with("CursorFluxRust.exe\" --background"));
    }
}

#[cfg(test)]
mod portable_tests {
    use super::*;
    #[test]
    fn all_role_names() {
        for role in ROLES {
            assert_eq!(canonical(&format!("{}.cur", role.key)), Some(role.key));
        }
    }
    #[test]
    fn zip_roundtrip() {
        let root = app_dir().join(format!("roundtrip-{}", now_id()));
        fs::create_dir(&root).unwrap();
        TEST_ROOT.with(|v| *v.borrow_mut() = Some(root.clone()));
        let path = app_dir().join(format!("test-{}.zip", now_id()));
        let settings = Settings {
            effect_orbit: Some(true),
            keep_default: true,
            enabled: true,
            ..Settings::default()
        };
        export_zip(&path, &settings, &catalog()[0]).unwrap();
        let mut zip = zip::ZipArchive::new(fs::File::open(&path).unwrap()).unwrap();
        assert_eq!(zip.len(), 18);
        let style: Settings =
            serde_json::from_reader(zip.by_name("cursorflux-v1.json").unwrap()).unwrap();
        assert!(style.orbit() && !style.keep_default && !style.enabled);
        for r in ROLES {
            assert!(zip.file_names().any(|n| canonical(n) == Some(r.key)));
        }
        drop(zip);
        let imported = import(&path, "Arrow", None).unwrap();
        assert_eq!(imported.paths.len(), 17);
        assert!(imported.preset.unwrap().orbit());
        let index = fs::read_to_string(root.join("Packs/index.json")).unwrap();
        assert!(!index.contains("roundtrip-"));
        edit_pack(&imported.name, Some("Roundtrip copy")).unwrap();
        let packs = read_index(&root).unwrap();
        assert_eq!(packs[0].id, imported.id);
        assert!(packs[0].paths.values().all(|p| p.is_file()));
        TEST_ROOT.with(|v| *v.borrow_mut() = None);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn animated_pack_roundtrip_preserves_only_its_click() {
        use crate::motion::{Click, Kind};
        let root = app_dir().join(format!("animated-{}", now_id()));
        fs::create_dir(&root).unwrap();
        TEST_ROOT.with(|v| *v.borrow_mut() = Some(root.clone()));
        let mut s = Settings {
            scheme: "PIXEL".into(),
            click_ms: 520,
            ..Default::default()
        };
        s.clicks.insert("PIXEL".into(), Click::Sparks);
        s.clicks.insert("NOVA".into(), Click::Off);
        s.no_trail.insert("NOVA".into());
        s.no_trail.insert("PIXEL".into());
        let path = root.join("click.zip");
        let p = catalog().into_iter().find(|p| p.name == s.scheme).unwrap();
        export_zip(&path, &s, &p).unwrap();
        let pack = import(&path, "Arrow", None).unwrap();
        let style = pack.preset.unwrap();
        assert_eq!(style.signature(), Some(Kind::Pixel));
        assert_eq!(style.reaction(), Click::Sparks);
        assert_eq!(style.click_ms, 520);
        assert_eq!(style.clicks.len(), 1);
        assert!(style.without_trail());
        assert_eq!(style.no_trail.len(), 1);
        TEST_ROOT.with(|v| *v.borrow_mut() = None);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn incomplete_backup_rejected() {
        let path = app_dir().join(format!("test-{}.json", now_id()));
        fs::write(&path, "[]").unwrap();
        assert!(read_backup(&path).is_err());
        fs::remove_file(path).unwrap();
    }
}

#[test]
fn rollback_preserves_external_edits_and_retries_partial_writes() {
    let root = Path::new("managed");
    let paths: Paths = ROLES
        .iter()
        .map(|r| (r.key.to_owned(), root.join(r.key)))
        .collect();
    let rows = || {
        ROLES
            .iter()
            .map(|r| Backup {
                key: r.key.into(),
                bytes: None,
                expand: false,
            })
            .collect()
    };
    for stop in 0..=17 {
        let mut restored = vec![];
        rollback_rows(
            rows(),
            Some(&paths),
            root,
            |key| {
                let index = ROLES.iter().position(|r| r.key == key).unwrap();
                Ok(if index >= stop {
                    None
                } else if index == 2 {
                    Some(root.join("other"))
                } else if index == 4 {
                    Some("external".into())
                } else {
                    Some(paths[key].clone())
                })
            },
            |r| {
                restored.push(r.key);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(
            restored.len(),
            (0..stop).filter(|i| *i != 2 && *i != 4).count()
        );
    }
    assert!(
        rollback_rows(
            rows(),
            Some(&paths),
            root,
            |key| Ok(Some(paths[key].clone())),
            |_| Err("write failed".into())
        )
        .is_err()
    );
}
