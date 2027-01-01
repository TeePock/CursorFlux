use super::*;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct Candidate {
    pub name: String,
    pub path: PathBuf,
    pub suggested: Option<&'static str>,
}
pub struct Review {
    dir: PathBuf,
    pub pack: Pack,
    pub files: Vec<Candidate>,
    pub chosen: [Option<usize>; 17],
    pub base: Option<Pack>,
    pub use_base: bool,
    saved: bool,
}
impl Drop for Review {
    fn drop(&mut self) {
        for file in &self.files {
            if !self.saved || !self.pack.paths.values().any(|p| p == &file.path) {
                let _ = fs::remove_file(&file.path);
            }
        }
        let _ = fs::remove_dir(&self.dir);
    }
}
impl Review {
    pub fn from_drawing(bytes: &[u8], role: &'static str, base: Pack) -> Res<Pack> {
        use std::io::Write;
        let ext = if bytes.starts_with(b"RIFF") {
            "ani"
        } else {
            "cur"
        };
        let temp = app_dir().join(format!("drawing-{}.{ext}", now_id()));
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temp)?;
        let result = f.write_all(bytes);
        drop(f);
        let pack = result
            .map_err(Into::into)
            .and_then(|_| import(&temp, role, Some(&base)));
        let _ = fs::remove_file(temp);
        pack
    }

    pub fn prepare(
        path: &Path,
        role: &'static str,
        base: Option<Pack>,
        merge: bool,
        cancel: &AtomicBool,
    ) -> Res<Self> {
        let root = app_dir().join("Packs");
        fs::create_dir_all(&root)?;
        let id = now_id();
        let dir = root.join(&id);
        fs::create_dir(&dir)?;
        let name = base
            .as_ref()
            .filter(|_| merge)
            .map(|p| format!("{} — Custom", p.name))
            .unwrap_or_else(|| {
                path.file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string()
            });
        let pack = Pack {
            id: Some(id),
            name,
            preset: None,
            kind: "ИМПОРТ".into(),
            paths: Default::default(),
        };
        let mut review = Self {
            dir,
            pack,
            files: vec![],
            chosen: [None; 17],
            base,
            use_base: merge,
            saved: false,
        };
        let mut total = 0;
        let mut add = |name: String,
                       len: u64,
                       src: &mut dyn Read,
                       suggested: Option<&'static str>|
         -> Res<()> {
            if cancel.load(Ordering::Acquire) {
                return Err("Отменено".into());
            }
            if len > 12 * 1024 * 1024 || total + len > 80 * 1024 * 1024 {
                return Err("Размер набора превышает лимит".into());
            }
            total += len;
            let index = review.files.len();
            let ext = if name.to_ascii_lowercase().ends_with(".ani") {
                "ani"
            } else {
                "cur"
            };
            let dest = review.dir.join(format!("{index}.{ext}"));
            let mut out = fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&dest)?;
            review.files.push(Candidate {
                name,
                path: dest.clone(),
                suggested,
            });
            if io::copy(&mut src.take(len + 1), &mut out)? != len {
                return Err("Размер файла не совпадает".into());
            }
            out.flush()?;
            drop(out);
            validate(&dest)?;
            if let Some(i) = ROLES.iter().position(|r| Some(r.key) == suggested) {
                review.chosen[i].get_or_insert(index);
            }
            Ok(())
        };
        if path.is_dir() {
            for file in folder_files(path)? {
                let name = file.strip_prefix(path)?.to_string_lossy().to_string();
                let mut src = fs::File::open(file)?;
                let key = canonical(&name);
                add(name, src.metadata()?.len(), &mut src, key)?;
            }
        } else if is_cursor(path) {
            let mut src = fs::File::open(path)?;
            add(
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into(),
                src.metadata()?.len(),
                &mut src,
                Some(role),
            )?;
        } else {
            let mut zip = zip::ZipArchive::new(fs::File::open(path)?)?;
            if zip.len() > 1000 {
                return Err("В архиве более 1000 файлов".into());
            }
            for i in 0..zip.len() {
                let mut file = zip.by_index(i)?;
                let name = file.name().to_owned();
                if name == "cursorflux-v1.json" {
                    let mut data = vec![];
                    file.take(65537).read_to_end(&mut data)?;
                    if data.len() > 65536 {
                        return Err("Слишком большой манифест".into());
                    }
                    let mut style: Settings = serde_json::from_slice(&data)?;
                    style.normalize();
                    style.enabled = false;
                    style.keep_default = false;
                    style.ui_scale = 0;
                    style.pack_id = None;
                    review.pack.preset = Some(style);
                } else if is_cursor(Path::new(&name)) {
                    let key = canonical(&name);
                    add(name, file.size(), &mut file, key)?;
                }
            }
        }
        if review.files.is_empty() {
            return Err("Нет файлов CUR или ANI".into());
        }
        review.rebuild();
        Ok(review)
    }
    pub fn rebuild(&mut self) {
        self.pack.paths = self
            .base
            .as_ref()
            .filter(|_| self.use_base)
            .map(|p| p.paths.clone())
            .unwrap_or_default();
        for (i, r) in ROLES.iter().enumerate() {
            if let Some(file) = self.chosen[i].and_then(|n| self.files.get(n)) {
                self.pack.paths.insert(r.key.into(), file.path.clone());
            }
        }
    }
    pub fn save(&mut self) -> Res<Pack> {
        if self.chosen.iter().all(Option::is_none) {
            return Err("Выберите хотя бы один файл".into());
        }
        self.rebuild();
        if self.use_base {
            self.pack.preset = self.base.as_ref().and_then(|p| p.preset.clone());
            // A manually replaced Arrow must never be covered by the original moving body.
            if self.chosen[0].is_some()
                && let Some(s) = self.pack.preset.as_mut()
                && (s.kind().is_some() || s.classic().is_some())
            {
                s.scheme = "SYSTEM".into();
                s.trail_enabled = s.effect_orbit.is_some() && s.trail_enabled;
            }
        }
        let mut list = read_index(&app_dir())?;
        let base = self.pack.name.clone();
        let all = catalog();
        let mut i = 2;
        while all
            .iter()
            .any(|p| p.name.eq_ignore_ascii_case(&self.pack.name))
        {
            self.pack.name = format!("{base} {i}");
            i += 1;
        }
        list.push(self.pack.clone());
        store_index(list)?;
        self.saved = true;
        Ok(self.pack.clone())
    }
}
pub fn import(path: &Path, role: &'static str, merge: Option<&Pack>) -> Res<Pack> {
    Review::prepare(
        path,
        role,
        merge.cloned(),
        merge.is_some(),
        &AtomicBool::new(false),
    )?
    .save()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drawing_creates_independent_pack_and_preserves_other_roles() {
        let root = app_dir().join(format!("editor-pack-{}", now_id()));
        fs::create_dir_all(&root).unwrap();
        TEST_ROOT.with(|v| *v.borrow_mut() = Some(root.clone()));
        let mut base = catalog().into_iter().find(|p| p.name == "DART").unwrap();
        base.preset = Some(Settings {
            scheme: "DART".into(),
            ..Default::default()
        });
        let data = crate::art::cur("Hand", &Settings::default(), 0.);
        let original = root.join("Hand.cur");
        fs::write(&original, &data).unwrap();
        base.paths.insert("Hand".into(), original.clone());
        let next = Review::from_drawing(&data, "Arrow", base).unwrap();
        assert_eq!(next.paths["Hand"], original);
        assert!(next.paths["Arrow"].is_file());
        assert_eq!(next.preset.as_ref().unwrap().scheme, "SYSTEM");
        assert!(catalog().iter().any(|p| p.id == next.id));
        TEST_ROOT.with(|v| *v.borrow_mut() = None);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn animated_drawing_is_stored_as_a_windows_animation() {
        let root = app_dir().join(format!("animation-pack-{}", now_id()));
        fs::create_dir_all(&root).unwrap();
        TEST_ROOT.with(|v| *v.borrow_mut() = Some(root.clone()));
        let base = catalog().into_iter().next().unwrap();
        let data = crate::art::encode_animation(&[3, 8], |i| {
            crate::art::cur("AppStarting", &Settings::default(), i as f32 * 90.)
        });
        let saved = Review::from_drawing(&data, "Arrow", base).unwrap();
        let path = &saved.paths["Arrow"];
        assert_eq!(path.extension().unwrap(), "ani");
        assert_eq!(fs::read(path).unwrap(), data);
        validate(path).unwrap();
        TEST_ROOT.with(|v| *v.borrow_mut() = None);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn manual_assignment_cancel_and_duplicates() {
        let root = app_dir().join(format!("intake-{}", now_id()));
        let folder = root.join("input");
        fs::create_dir_all(&folder).unwrap();
        TEST_ROOT.with(|v| *v.borrow_mut() = Some(root.clone()));
        let data = crate::art::cur("Arrow", &Settings::default(), 0.);
        for name in ["normal.cur", "arrow.cur", "unknown.cur"] {
            fs::write(folder.join(name), &data).unwrap();
        }
        let cancel = AtomicBool::new(true);
        assert!(Review::prepare(&folder, "Arrow", None, false, &cancel).is_err());
        cancel.store(false, Ordering::Release);
        let prepare = || Review::prepare(&folder, "Arrow", None, false, &cancel).unwrap();
        let first = prepare();
        assert_eq!(first.files.len(), 3);
        assert_eq!(first.chosen.iter().flatten().count(), 1);
        let dir = first.dir.clone();
        drop(first);
        assert!(!dir.exists() && !root.join("Packs/index.json").exists());
        let mut next = prepare();
        next.chosen[0] = Some(1);
        next.chosen[1] = Some(2);
        let saved = next.save().unwrap();
        drop(next);
        assert_eq!(saved.paths.len(), 2);
        assert!(saved.paths["Hand"].exists());
        TEST_ROOT.with(|v| *v.borrow_mut() = None);
        fs::remove_dir_all(root).unwrap();
    }
}
