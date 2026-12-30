use super::*;

pub(super) const MIX: R = R(190, 660, 36, 31);
pub(super) const PICK: R = R(232, 660, 36, 31);
pub(super) const SWATCHES: usize = 4;

fn channels(v: u32) -> [u8; 3] {
    [v as u8, (v >> 8) as u8, (v >> 16) as u8]
}

unsafe fn sample() -> Option<[u8; 3]> {
    unsafe {
        let mut p: POINT = zeroed();
        if GetCursorPos(&mut p) == 0 {
            return None;
        }
        let dc = GetDC(null_mut());
        if dc.is_null() {
            return None;
        }
        let value = GetPixel(dc, p.x, p.y);
        ReleaseDC(null_mut(), dc);
        (value != u32::MAX).then(|| channels(value))
    }
}

type Hint = (R, &'static str, &'static str);
impl Studio {
    pub(super) fn hints(&self) -> Vec<Hint> {
        let mut a = Vec::with_capacity(14);
        if self.intake.is_some() || self.edit.is_some() || self.picking.is_some() {
            return a;
        }
        let mut add = |x, y, ru, en| a.push((R(x, y, 20, 22), ru, en));
        if self.settings_page {
            add(
                418,
                218,
                "Сохраняет схему после выхода. Анимации требуют CursorFlux.",
                "Keeps the scheme on exit. Animations need CursorFlux running.",
            );
            add(
                418,
                419,
                "Запускает CursorFlux при входе в Windows.",
                "Starts CursorFlux when you sign in to Windows.",
            );
            add(
                1038,
                419,
                "Загрузка и перезапуск без запроса после проверки SHA-256.",
                "Download and restart automatically after SHA-256 verification.",
            );
            add(
                418,
                600,
                "Меняет размер окна и надписей, не меняя курсор.",
                "Resizes the app and text without changing the pointer.",
            );
            add(
                PROFILES.0 - 24,
                105,
                "Настройте движение для отдельных приложений.",
                "Customize motion for individual apps.",
            );
            add(
                1063,
                105,
                "Переключает язык интерфейса.",
                "Switches the interface language.",
            );
            return a;
        }
        if !ROLES.iter().all(|r| self.pack().paths.contains_key(r.key)) {
            if self.draft.classic().is_none() {
                add(
                    246,
                    531,
                    "Задаёт форму создаваемых указателей для разных ролей.",
                    "Sets the shape of generated pointers for Windows roles.",
                );
            }
            add(
                246,
                633,
                "Выберите оттенок, возьмите цвет с экрана или введите #RRGGBB.",
                "Pick a shade, sample the screen or enter #RRGGBB.",
            );
        }
        add(
            469,
            582,
            "Выберите родной эффект, след, кольцо или только клики.",
            "Choose the original effect, a trail, a ring or clicks only.",
        );
        add(
            344,
            700,
            "Эффект нажатия работает и в режиме «Без следа».",
            "Click effects also work when the trail is off.",
        );
        add(
            850,
            622,
            "В предпросмотре курсор следует за мышью или движется сам.",
            "Preview follows your mouse or moves automatically.",
        );
        add(
            850,
            660,
            "Приостанавливает эффекты в полноэкранных приложениях.",
            "Pauses effects in full-screen apps.",
        );
        for r in [SLIDER_SIZE, SLIDER_SMOOTH, SLIDER_LENGTH, SLIDER_WIDTH] {
            if let Some(i) = self.slider_at(r.0, r.1) {
                let (ru, en) = [
                    (
                        "Меняет размер создаваемых указателей.",
                        "Changes the size of generated pointers.",
                    ),
                    (
                        "Чем выше значение, тем плавнее изгибы следа.",
                        "Higher values smooth out bends in the trail.",
                    ),
                    (
                        "Время до исчезновения следа. Больше — длиннее след.",
                        "Time before the trail fades. Longer times leave a longer trail.",
                    ),
                    (
                        "Меняет толщину линий эффекта.",
                        "Adjusts the line width of the effect.",
                    ),
                    (
                        "Задержка кольца. Меньше — быстрее отклик.",
                        "Ring delay. Lower values follow the pointer faster.",
                    ),
                    (
                        "Длительность анимации нажатия в миллисекундах.",
                        "Duration of the click animation in milliseconds.",
                    ),
                ][i as usize];
                add(r.0 - 98, r.1 + 1, ru, en);
            }
        }
        a
    }
    pub(super) fn hint_at(&self, p: (i32, i32)) -> bool {
        if !self.settings_page && p.1 < 530 {
            return false;
        }
        MIX.hit(p.0, p.1)
            || PICK.hit(p.0, p.1)
            || self.hints().iter().any(|(r, _, _)| r.hit(p.0, p.1))
    }
    pub(super) unsafe fn draw_hints(&self, c: &Canvas) {
        unsafe {
            if self.intake.is_some() || self.edit.is_some() || self.picking.is_some() {
                return;
            }
            let mut tip = None;
            let focus = self.focus.and_then(|i| self.targets().get(i).copied());
            let over = self.hint_at(self.hover);
            let active = |r: R| {
                if over {
                    return r.hit(self.hover.0, self.hover.1);
                }
                focus.is_some_and(|f| f.0 == r.0 && f.1 == r.1)
            };
            for (r, ru, en) in self.hints() {
                let on = active(r);
                let ink = if on { ACC } else { MUTED };
                c.ellipse(
                    R(r.0 + 3, r.1 + 4, 14, 14),
                    if on { SELECT } else { TILE },
                    ink,
                );
                c.text(r, "i", 11, ink, true, DT_CENTER);
                if on {
                    tip = Some((r, if c.english { en } else { ru }));
                }
            }
            if !self.settings_page && !ROLES.iter().all(|r| self.pack().paths.contains_key(r.key)) {
                for (r, ru, en) in [
                    (
                        MIX,
                        "Открыть палитру и настроить цвет по RGB.",
                        "Open the full palette and adjust RGB values.",
                    ),
                    (
                        PICK,
                        "Пипетка. Щёлкните по цвету на экране. Esc — отмена.",
                        "Eyedropper. Click a screen pixel. Esc cancels.",
                    ),
                ] {
                    if active(r) {
                        tip = Some((r, if c.english { en } else { ru }));
                    }
                }
            }
            if let Some((r, t)) = tip {
                let x = (r.0 - 32).clamp(16, W - 516);
                let y = if r.1 < 140 { r.1 + 27 } else { r.1 - 44 };
                c.round(R(x, y, 500, 39), 10, BG, ACC);
                c.text(R(x + 12, y, 476, 39), t, 14, TEXT, false, DT_LEFT);
            }
        }
    }
    pub(super) unsafe fn palette(&self, c: &Canvas) {
        unsafe {
            for (i, &col) in COLORS.iter().take(SWATCHES).enumerate() {
                let x = 40 + i as i32 * 37;
                if self.draft.rgb() == col {
                    c.ellipse(R(x, 660, 31, 31), PANEL, ACC);
                }
                let k = rgb(col[0], col[1], col[2]);
                c.ellipse(R(x + 5, 665, 21, 21), k, k);
            }
            let [r, g, b] = self.picking.unwrap_or(self.draft.rgb());
            for rect in [MIX, PICK] {
                c.round(
                    rect,
                    8,
                    TILE,
                    if rect.hit(self.hover.0, self.hover.1) {
                        ACC
                    } else {
                        STROKE
                    },
                );
            }
            c.round(R(197, 667, 22, 17), 5, rgb(r, g, b), MUTED);
            c.line(244, 679, 254, 669, TEXT, 4);
            c.line(245, 671, 254, 680, TEXT, 2);
            c.line(241, 682, 247, 676, ACC, 2);
            if self.picking.is_some() {
                c.round(R(40, 698, 228, 30), 7, BG, ACC);
                c.text(
                    R(46, 698, 217, 30),
                    &format!(
                        "#{r:02X}{g:02X}{b:02X}    Esc · {}",
                        if c.english { "Cancel" } else { "Отмена" }
                    ),
                    14,
                    TEXT,
                    true,
                    DT_CENTER,
                );
            } else {
                c.round(
                    R(40, 698, 148, 30),
                    8,
                    if self.hex_edit { TILE } else { BG },
                    if self.hex_edit { ACC } else { STROKE },
                );
                c.text(R(49, 698, 135, 30), &self.hex, 15, TEXT, false, DT_LEFT);
                c.button(R(195, 698, 73, 30), "OK", false, false, false);
            }
        }
    }
    pub(super) unsafe fn palette_click(&mut self, hwnd: HWND, x: i32, y: i32) -> bool {
        unsafe {
            if ROLES.iter().all(|r| self.pack().paths.contains_key(r.key)) {
                return false;
            }
            if MIX.hit(x, y) {
                let [r, g, b] = self.draft.rgb();
                let mut dlg: CHOOSECOLORW = zeroed();
                dlg.lStructSize = size_of::<CHOOSECOLORW>() as u32;
                dlg.hwndOwner = hwnd;
                dlg.rgbResult = rgb(r, g, b);
                dlg.lpCustColors = self.custom_colors.as_mut_ptr();
                dlg.Flags = CC_FULLOPEN | CC_RGBINIT;
                if ChooseColorW(&mut dlg) != 0 {
                    self.color(channels(dlg.rgbResult));
                }
                return true;
            }
            if PICK.hit(x, y) {
                SetCapture(hwnd);
                if GetCapture() == hwnd {
                    self.picking = Some(self.draft.rgb());
                    SetCursor(LoadCursorW(null_mut(), IDC_CROSS));
                }
                return true;
            }
            false
        }
    }
    pub(super) unsafe fn picker_event(&mut self, hwnd: HWND, msg: u32, wp: usize) -> bool {
        unsafe {
            if self.picking.is_none() {
                return false;
            }
            match msg {
                WM_MOUSEMOVE | WM_SETCURSOR => {
                    SetCursor(LoadCursorW(null_mut(), IDC_CROSS));
                    if msg == WM_MOUSEMOVE
                        && let Some(v) = sample()
                        && self.picking != Some(v)
                    {
                        self.picking = Some(v);
                        InvalidateRect(hwnd, &pixel_rect(R(36, 658, 236, 74), self.scale), 0);
                    }
                    return true;
                }
                WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN | WM_CANCELMODE
                | WM_CAPTURECHANGED | WM_KILLFOCUS => {}
                WM_KEYDOWN if wp == VK_ESCAPE as usize || wp == VK_RETURN as usize => {}
                WM_KEYDOWN | WM_CHAR | WM_MOUSEWHEEL => return true,
                _ => return false,
            }
            if (matches!(msg, WM_LBUTTONDOWN | WM_LBUTTONDBLCLK)
                || msg == WM_KEYDOWN && wp == VK_RETURN as usize)
                && let Some(v) = sample()
            {
                self.color(v);
            }
            self.picking = None;
            self.hover = (-1, -1);
            if GetCapture() == hwnd {
                ReleaseCapture();
            }
            SetCursor(LoadCursorW(null_mut(), IDC_ARROW));
            InvalidateRect(hwnd, null(), 0);
            msg != WM_KILLFOCUS
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn screen_colors_preserve_channel_order() {
        for col in COLORS
            .into_iter()
            .chain([[0, 0, 0], [1, 128, 255], [255, 0, 0]])
        {
            let [r, g, b] = col;
            assert_eq!(channels(rgb(r, g, b)), col);
        }
    }
    #[test]
    fn screen_picker_buttons_have_distinct_targets() {
        for pct in [83, 100, 125, 150, 175, 200] {
            for r in [MIX, PICK] {
                let x = logical(scaled(r.0 + 18, pct), pct);
                assert!(r.hit(x, 675));
                assert_ne!(PICK.hit(x, 675), MIX.hit(x, 675));
                assert!(x > 40 + 37 * (SWATCHES as i32 - 1) + 31);
            }
        }
    }
}
