use super::*;
use std::io::Read;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, TryRecvError},
};
pub(super) struct Import {
    append: bool,
    cancel: Arc<AtomicBool>,
    result: Receiver<Res<(Track, Pt)>>,
}
impl Drop for Import {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

// 360 multi-resolution CURs fit within the 12 MiB pack limit.
pub(in crate::studio) const LIMIT: usize = 360;
#[derive(Clone)]
struct Cel {
    img: Arc<Pixmap>,
    // 1/3000 s represents both GIF centiseconds and ANI jiffies exactly.
    duration: u32,
}
#[derive(Clone)]
pub(super) struct Track {
    frames: Vec<Cel>,
    pub(super) current: usize,
    pub(super) speed: u32,
}
impl Track {
    pub(super) fn single(img: &Pixmap) -> Self {
        Self {
            frames: vec![Cel {
                img: Arc::new(img.clone()),
                duration: 300,
            }],
            current: 0,
            speed: 100,
        }
    }
    pub(super) fn len(&self) -> usize {
        self.frames.len()
    }
    fn rate(&self, i: usize) -> u32 {
        ((self.frames[i].duration * 2 + self.speed / 2) / self.speed).max(1)
    }
    fn at(&self, ticks: u64) -> usize {
        let total: u64 = (0..self.len()).map(|i| self.rate(i) as u64).sum();
        let mut left = ticks % total;
        for i in 0..self.len() {
            let delay = self.rate(i) as u64;
            if left < delay {
                return i;
            }
            left -= delay;
        }
        0
    }
}
fn gif_frames(path: &Path, cancel: &AtomicBool) -> Res<(Track, Pt)> {
    let mut bytes = Vec::new();
    const MAX: u64 = 32 * 1024 * 1024;
    std::fs::File::open(path)?
        .take(MAX + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX {
        return Err("size".into());
    }
    let mut opts = gif::DecodeOptions::new();
    opts.set_color_output(gif::ColorOutput::RGBA);
    opts.check_frame_consistency(true);
    let mut dec = opts.read_info(bytes.as_slice())?;
    let (w, h) = (dec.width() as u32, dec.height() as u32);
    if w * h > 8_000_000 {
        return Err("size".into());
    }
    let mut screen = Pixmap::new(w, h).ok_or("size")?;
    let mut track = Track {
        frames: vec![],
        current: 0,
        speed: 100,
    };
    let mut hot = None;
    while let Some(f) = dec.read_next_frame()? {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancel".into());
        }
        if track.len() >= LIMIT || (track.len() + 1) * w as usize * h as usize > 160_000_000 {
            return Err("limit".into());
        }
        let restore = (f.dispose == gif::DisposalMethod::Previous).then(|| screen.clone());
        let rows = || {
            (0..f.height as usize).map(|j| {
                let pos = (j + f.top as usize) * w as usize + f.left as usize;
                pos..pos + f.width as usize
            })
        };
        if f.left as u32 + f.width as u32 > w || f.top as u32 + f.height as u32 > h {
            return Err("bounds".into());
        }
        let mut pixels = f.buffer.as_chunks::<4>().0.iter();
        for row in rows() {
            for dst in &mut screen.pixels_mut()[row] {
                let p = pixels.next().ok_or("pixels")?;
                if p[3] != 0 {
                    *dst = Pixel::from_rgba(p[0], p[1], p[2], 255).unwrap();
                }
            }
        }
        let frame = fit(&screen);
        if frame.img.pixels().iter().any(|v| v.alpha() > 0) {
            hot.get_or_insert(frame.hot);
        }
        track.frames.push(Cel {
            img: Arc::new(frame.img),
            duration: if f.delay == 0 {
                300
            } else {
                u32::from(f.delay) * 30
            },
        });
        if let Some(old) = restore {
            screen = old
        } else if f.dispose == gif::DisposalMethod::Background {
            for row in rows() {
                screen.pixels_mut()[row].fill(CLEAR)
            }
        }
    }
    if track.len() == 0 {
        return Err("empty".into());
    }
    Ok((track, hot.unwrap_or((32, 32))))
}

fn load_images(paths: &[PathBuf], cancel: &AtomicBool) -> Res<(Track, Pt)> {
    if paths.is_empty() || paths.len() > LIMIT {
        return Err("count".into());
    }
    if paths.len() == 1
        && paths[0]
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("gif"))
    {
        return gif_frames(&paths[0], cancel);
    }
    let mut track = Track {
        frames: vec![],
        current: 0,
        speed: 100,
    };
    let mut hot = None;
    for path in paths {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancel".into());
        }
        let frame = read_png(path)?;
        if frame.img.pixels().iter().any(|v| v.alpha() > 0) {
            hot.get_or_insert(frame.hot);
        }
        track.frames.push(Cel {
            img: Arc::new(frame.img),
            duration: 300,
        });
    }
    Ok((track, hot.unwrap_or((32, 32))))
}

// Read the simple, sequential multi-size ANI layout written by CursorFlux.
pub(super) fn reopen(path: &Path) -> Option<(Track, Pt)> {
    if !path.extension()?.eq_ignore_ascii_case("ani")
        || path.metadata().ok()?.len() > 12 * 1024 * 1024
    {
        return None;
    }
    let buf = std::fs::read(path).ok()?;
    decode_animation(&buf)
}
pub(super) fn decode_animation(buf: &[u8]) -> Option<(Track, Pt)> {
    let rates = ani_timing(buf);
    if rates.len() < 2 || rates.len() > LIMIT {
        return None;
    }
    fn next<'a>(input: &mut &'a [u8]) -> Option<(&'a [u8], &'a [u8])> {
        let len = u32::from_le_bytes(input.get(4..8)?.try_into().ok()?) as usize;
        let result = (&input[..4], input.get(8..8 + len)?);
        *input = input.get(8 + len + len % 2..)?;
        Some(result)
    }
    let mut rest = buf.get(12..)?;
    let mut track = Track {
        frames: vec![],
        current: 0,
        speed: 100,
    };
    let mut hot = None;
    while !rest.is_empty() {
        let (tag, data) = next(&mut rest)?;
        if tag == b"seq " {
            return None;
        }
        if tag == b"LIST" && data.starts_with(b"fram") {
            let mut list = &data[4..];
            while !list.is_empty() {
                let (kind, bytes) = next(&mut list)?;
                if kind != b"icon" {
                    return None;
                }
                let frame = decode_cur(bytes)?;
                hot.get_or_insert(frame.hot);
                track.frames.push(Cel {
                    img: Arc::new(frame.img),
                    duration: *rates.get(track.len())? * 50,
                });
            }
        }
    }
    if track.len() != rates.len() {
        return None;
    }
    Some((track, hot?))
}

impl Editor {
    // The selected frame is editable. Other frames share their storage with undo snapshots.
    pub(super) fn image(&self, i: usize) -> &Pixmap {
        if i == self.track.current {
            &self.frame.img
        } else {
            &self.track.frames[i].img
        }
    }
    fn commit_image(&mut self) {
        self.track.frames[self.track.current].img = Arc::new(self.frame.img.clone());
    }
    fn select_frame(&mut self, i: usize) {
        self.scale_base = None;
        self.track.current = i;
        self.frame.img = (*self.track.frames[i].img).clone();
        self.playing = false;
        self.preview = i;
    }
    pub(super) fn reset_preview(&mut self) {
        self.epoch = Instant::now();
        self.preview = self.track.current;
    }
    pub(in crate::studio) fn tick(&mut self) -> bool {
        if !self.playing || self.track.len() == 1 {
            return false;
        }
        let i = self
            .track
            .at((self.epoch.elapsed().as_millis() * 60 / 1000) as u64
                + (0..self.track.current)
                    .map(|i| self.track.rate(i) as u64)
                    .sum::<u64>());
        std::mem::replace(&mut self.preview, i) != i
    }
    pub(super) fn install(&mut self, track: Track, hot: Pt) {
        self.track = track;
        self.select_frame(0);
        self.frame.hot = hot;
        self.tool = Hot;
        self.playing = self.track.len() > 1;
        self.reset_preview();
    }
    pub(in crate::studio) fn import_images(&mut self, paths: &[PathBuf], append: bool) {
        if self.pending.is_some() || self.stroke.is_some() {
            return;
        }
        self.confirm = false;
        self.message = self
            .t(
                "Загрузка кадров…   Esc — отменить",
                "Loading frames…   Esc to cancel",
            )
            .into();
        let paths = paths.to_vec();
        let (tx, result) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        self.pending = Some(Import {
            append,
            result,
            cancel: cancel.clone(),
        });
        if std::thread::Builder::new()
            .spawn(move || {
                let _ = tx.send(load_images(&paths, &cancel));
            })
            .is_err()
        {
            self.pending = None;
            self.message = self
                .t("Не удалось начать загрузку", "Could not start import")
                .into();
        }
    }
    pub(in crate::studio) fn poll_images(&mut self) -> bool {
        let Some(job) = self.pending.as_ref() else {
            return false;
        };
        let append = job.append;
        let result = match job.result.try_recv() {
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Err("worker".into()),
            Ok(v) => v,
        };
        self.pending = None;
        self.finish_import(result, append);
        true
    }
    #[cfg(test)]
    pub(super) fn wait_for_images(&mut self) {
        let job = self.pending.take().unwrap();
        let result = job
            .result
            .recv_timeout(std::time::Duration::from_secs(10))
            .unwrap();
        self.finish_import(result, job.append);
    }
    fn finish_import(&mut self, result: Res<(Track, Pt)>, append: bool) {
        let append = append
            && (self.track.len() > 1 || self.frame.img.pixels().iter().any(|v| v.alpha() > 0));
        let (track, hot) = match result {
            Err(e) if matches!(e.to_string().as_str(), "size" | "limit") => {
                self.message = self
                    .t(
                        "Уменьшите GIF · до 8 Мп, 160 Мп за цикл, 32 МБ и 360 кадров",
                        "Reduce GIF size · 8 MP, 160 MP per loop, 32 MB, 360 frames",
                    )
                    .into();
                return;
            }
            Ok(v) if !append || self.track.len() + v.0.len() <= LIMIT => v,
            _ => {
                self.message = self
                    .t(
                        "Нужен один GIF или серия PNG · до 360 кадров, 32 МБ на файл",
                        "Use one GIF or PNGs · up to 360 frames, 32 MB per file",
                    )
                    .into();
                return;
            }
        };
        self.begin();
        if append {
            self.commit_image();
            let index = self.track.len();
            self.track.frames.extend(track.frames);
            self.select_frame(index);
            self.playing = true;
            self.reset_preview();
        } else {
            self.install(track, hot)
        }
    }
    pub(super) fn cursor_bytes(&self) -> Vec<u8> {
        if self.track.len() == 1 {
            return self.frame.cur();
        }
        let rates = (0..self.track.len())
            .map(|i| self.track.rate(i))
            .collect::<Vec<_>>();
        art::encode_animation(&rates, |i| {
            Frame {
                img: self.image(i).clone(),
                hot: self.frame.hot,
            }
            .cur()
        })
    }
    pub(super) fn reorder(&mut self, right: bool) {
        let k = self.track.current;
        let to = if right {
            (k + 1).min(self.track.len() - 1)
        } else {
            k.saturating_sub(1)
        };
        if k != to {
            self.begin();
            self.commit_image();
            self.track.frames.swap(k, to);
            self.select_frame(to);
        }
    }
    fn first(&self) -> usize {
        self.track
            .current
            .saturating_sub(2)
            .min(self.track.len().saturating_sub(5))
    }
    pub(super) unsafe fn timeline_click(&mut self, hwnd: HWND, id: usize) {
        let n = self.track.len();
        let k = self.track.current;
        match id {
            0 if n > 1 => {
                if self.playing {
                    self.commit_image();
                    self.select_frame(self.preview);
                } else {
                    self.playing = true;
                    self.reset_preview();
                }
            }
            1..=7 if n > 1 => {
                let i = match id {
                    1 => (k + n - 1) % n,
                    7 => (k + 1) % n,
                    _ => self.first() + id - 2,
                };
                if i < n {
                    self.commit_image();
                    self.select_frame(i);
                }
            }
            8 => {
                if let Some(paths) = unsafe { file(hwnd, "png", false) } {
                    self.import_images(&paths, true)
                }
            }
            9 if n < LIMIT => {
                self.begin();
                self.commit_image();
                self.track
                    .frames
                    .insert(k + 1, self.track.frames[k].clone());
                self.select_frame(k + 1);
            }
            9 => self.message = self.t("Максимум 360 кадров", "Maximum 360 frames").into(),
            10 if n > 1 => {
                self.begin();
                self.track.frames.remove(k);
                self.select_frame(k.min(n - 2));
            }
            11..=13 if n > 1 => {
                let speed = match id {
                    11 => (self.track.speed - 25).max(25),
                    12 => 100,
                    _ => (self.track.speed + 25).min(400),
                };
                if speed != self.track.speed {
                    self.begin();
                    self.track.speed = speed;
                    self.reset_preview();
                }
            }
            _ => {}
        }
    }
    pub(super) unsafe fn draw_track(&self, c: &Canvas) {
        unsafe {
            let n = self.track.len();
            let labels = [
                if self.playing {
                    self.t("Пауза", "Pause")
                } else {
                    self.t("Пуск", "Play")
                },
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "+ PNG",
                self.t("Копия", "Copy"),
                self.t("Удалить", "Delete"),
                "−",
                &format!("{}%", self.track.speed),
                "+",
            ];
            for (id, r) in BAR.into_iter().enumerate() {
                if (2..7).contains(&id) {
                    let i = self.first() + id - 2;
                    if i >= n {
                        c.round(r, 8, BG, STROKE);
                        continue;
                    }
                    c.round(
                        r,
                        8,
                        if r.hit(self.hover.0, self.hover.1) {
                            SELECT
                        } else {
                            TILE
                        },
                        if i == self.track.current { ACC } else { STROKE },
                    );
                    c.blit(R(r.0 + 5, r.1 + 4, 32, 32), &resize(self.image(i), 32, 32));
                } else if n == 1 && !matches!(id, 8 | 9) {
                    c.round(r, 10, BG, STROKE);
                    c.text(r, labels[id], 14, MUTED, true, DT_CENTER);
                } else {
                    c.button(
                        r,
                        labels[id],
                        id == 0 && self.playing,
                        false,
                        r.hit(self.hover.0, self.hover.1),
                    );
                }
                if matches!(id, 1 | 7) {
                    let dx = if id == 1 { -3 } else { 3 };
                    let mid = r.0 + r.2 / 2;
                    let ink = if n > 1 { TEXT } else { MUTED };
                    for dy in [-6, 6] {
                        c.line(mid - dx, r.1 + 20 + dy, mid + dx, r.1 + 20, ink, 2);
                    }
                }
            }
            c.text(
                R(422, 698, 88, 40),
                &format!("{} / {}", self.track.current + 1, n),
                14,
                TEXT,
                true,
                DT_CENTER,
            );
            c.text(
                R(801, 698, 100, 40),
                self.t("Скорость", "Speed"),
                14,
                MUTED,
                true,
                DT_CENTER,
            );
        }
    }
}
pub(super) const BAR: [R; 14] = [
    R(24, 698, 80, 40),
    R(112, 698, 36, 40),
    R(154, 698, 42, 40),
    R(200, 698, 42, 40),
    R(246, 698, 42, 40),
    R(292, 698, 42, 40),
    R(338, 698, 42, 40),
    R(386, 698, 36, 40),
    R(511, 698, 88, 40),
    R(607, 698, 88, 40),
    R(703, 698, 96, 40),
    R(906, 698, 40, 40),
    R(952, 698, 88, 40),
    R(1046, 698, 40, 40),
];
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
    fn gif_disposal_delay_and_windows_roundtrip() {
        use gif::DisposalMethod::*;
        let dir = model::app_dir().join(format!("gif-{}", model::now_id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("input.gif");
        {
            let mut enc = gif::Encoder::new(
                std::fs::File::create(&path).unwrap(),
                2,
                2,
                &[0, 0, 0, 255, 0, 0, 0, 255, 0],
            )
            .unwrap();
            for (left, top, color, delay, dispose) in [
                (0, 0, 1, 10, Keep),
                (0, 0, 2, 20, Previous),
                (1, 0, 2, 30, Background),
                (0, 1, 0, 40, Keep),
            ] {
                enc.write_frame(&gif::Frame {
                    width: 1,
                    height: 1,
                    left,
                    top,
                    transparent: Some(0),
                    buffer: vec![color].into(),
                    delay,
                    dispose,
                    ..Default::default()
                })
                .unwrap();
            }
        }
        let mut ed = editor();
        ed.load(&path);
        ed.wait_for_images();
        assert_eq!(ed.track.len(), 4);
        assert_eq!(ed.image(1).pixel(0, 0).unwrap().green(), 255);
        assert_eq!(ed.image(2).pixel(0, 0).unwrap().red(), 255);
        assert_eq!(ed.image(2).pixel(63, 0).unwrap().green(), 255);
        assert_eq!(ed.image(3).pixel(63, 0), Some(CLEAR));
        assert_eq!(ed.image(3).pixel(0, 0).unwrap().red(), 255);
        ed.frame.hot = (11, 13);
        ed.track.speed = 200;
        assert_eq!(ed.track.at(2), 0);
        assert_eq!(ed.track.at(3), 1);
        assert_eq!(ed.track.at(30), 0);
        let cursor = ed.cursor_bytes();
        assert_eq!(ani_timing(&cursor), [3, 6, 9, 12]);
        let out = dir.join("Arrow.ani");
        std::fs::write(&out, &cursor).unwrap();
        model::validate(&out).unwrap();
        let (track, hot) = reopen(&out).unwrap();
        assert_eq!(hot, (11, 13));
        ed.install(track, hot);
        assert_eq!(ed.cursor_bytes(), cursor);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn png_sequence_preserves_edits_across_navigation_and_undo() {
        let dir = model::app_dir().join(format!("pngs-{}", model::now_id()));
        std::fs::create_dir(&dir).unwrap();
        let paths = [dir.join("a.png"), dir.join("b.png")];
        let mut ed = editor();
        for (i, p) in paths.iter().enumerate() {
            let mut pic = blank();
            pic.pixels_mut()[i] = ed.ink;
            pic.save_png(p).unwrap();
        }
        ed.import_images(&paths, true);
        ed.wait_for_images();
        assert_eq!(ani_timing(&ed.cursor_bytes()), [6, 6]);
        ed.reorder(true);
        assert_eq!(ed.image(0).pixels()[1], ed.ink);
        ed.history(true);
        assert_eq!(ed.track.current, 0);
        assert_eq!(ed.image(0).pixels()[0], ed.ink);
        ed.start((23, 17), Pen);
        ed.stroke = None;
        let click = |ed: &mut Editor, id| unsafe { ed.timeline_click(null_mut(), id) };
        click(&mut ed, 7);
        assert_eq!(ed.frame.img.pixels()[1], ed.ink);
        click(&mut ed, 9);
        assert_eq!(ed.track.len(), 3);
        click(&mut ed, 10);
        assert_eq!(ed.track.len(), 2);
        ed.history(true);
        assert_eq!(ed.track.len(), 3);
        ed.history(false);
        click(&mut ed, 1);
        assert_eq!(ed.frame.img.pixel(23, 17), Some(ed.ink));
        ed.import_images(&paths, true);
        ed.wait_for_images();
        assert_eq!(ed.track.len(), 4);
        let saved = ed.cursor_bytes();
        ed.import_images(&[paths[0].clone(), dir.join("missing.png")], false);
        ed.wait_for_images();
        assert_eq!(ed.cursor_bytes(), saved);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
