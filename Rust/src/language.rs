pub fn label(text: &str, english: bool) -> &str {
    if !english {
        return text;
    }
    match text {
        "Живые" => "Motion",
        "Классика" => "Classic",
        "Остальные указатели" => "Other pointers",
        "Стандартная схема Windows" => "Windows default scheme",
        "Схемы" => "Packs",
        "Белая стрелка с тонкой каймой" => "White with a fine outline",
        "Графит со светлым кантом" => "Graphite with a white edge",
        "Узкая вытянутая стрелка" => "Slender, elongated arrow",
        "Скруглённые углы и хвост" => "Soft corners and stem",
        "Светлая стрелка с гранью" => "Light arrow with a facet",
        "Графит с цветной насечкой" => "Graphite with an accent cut",
        "ЦВЕТ ДЕТАЛИ" => "ACCENT COLOR",
        "Цвет по умолчанию" => "Default color",
        "Без следа" => "No trail",
        "Выберите анимацию клика или оставьте её выключенной." => {
            "Choose a click animation or leave it off."
        }
        "Здесь можно добавить эффект только при нажатии." => {
            "Add a click effect without a trail."
        }
        "ФОРМА ДРУГИХ РОЛЕЙ" => "OTHER POINTERS",
        "Проверить клик" => "Test click",
        "Оригинал" => "Original",
        "Клик" => "Click",
        "Клик, мс" => "Click, ms",
        "Вспышка" => "Flash",
        "Волна" => "Ripple",
        "Искры" => "Sparks",
        "Пульс" => "Pulse",
        "Грани" => "Shards",
        "Захват" => "Lock",
        "Петли" => "Loops",
        "Бочка" => "Roll",
        "Пиксели" => "Pixels",
        "Лапка" => "Paw",
        "Рябь" => "Ripples",
        "Брызги" => "Splash",
        "Сжатие" => "Snap",
        "Сияние" => "Starburst",
        "Стекло и цветные грани" => "Refracted glass",
        "Подвижная рамка прицела" => "Floating reticle",
        "Две шёлковые ленты" => "Twin silk ribbons",
        "Бумажный самолётик" => "Paper plane",
        "Пиксельная перчатка" => "Pixel glove",
        "Кот ловит звезду" => "Cat chasing a star",
        "Карп с гибким хвостом" => "Gliding koi fish",
        "Упругая капля" => "Elastic droplet",
        "Двойное остриё" => "Twin points",
        "След из созвездий" => "Constellation trail",
        "Мои наборы" => "My packs",
        "Экспорт ZIP" => "Export ZIP",
        "⚙ Настройки" => "Settings",
        "↻  Проверить обновления" => "Check for updates",
        "Библиотека" => "Library",
        "ЭФФЕКТЫ ДВИЖЕНИЯ" => "MOTION EFFECTS",
        "Мягкий след" => "Soft trail",
        "Инерция" => "Inertia",
        "УСТАНОВЛЕННЫЕ" => "INSTALLED",
        "+ Файл / ZIP" => "+ File / ZIP",
        "Папка" => "Folder",
        "↻  Обновить список" => "Refresh library",
        "ФОРМА" => "SHAPE",
        "ЦВЕТ" => "COLOR",
        "ВЫБРАННЫЙ НАБОР" => "SELECTED PACK",
        "Минималистичная стрелка" => "Minimal arrow",
        "Точка + инерционное кольцо" => "Dot and trailing ring",
        "Нативная схема Windows" => "Windows cursor scheme",
        "Оригинальные файлы" => "Original files",
        "○  Предпросмотр" => "○  Preview",
        "●  Схема активна" => "●  Active",
        "●  Есть изменения" => "●  Unsaved changes",
        "Указатели" => "Pointers",
        "Форма" => "Shape",
        "Импорт в роль" => "Replace file",
        "Файл" => "File",
        "Движение и размер" => "Motion and size",
        "Выкл" => "Off",
        "След" => "Trail",
        "Кольцо" => "Ring",
        "Размер" => "Size",
        "Сглаж." => "Smooth",
        "Толщина" => "Width",
        "След, мс" => "Trail, ms",
        "ORBIT, мс" => "Ring, ms",
        "За мышью" => "Follow mouse",
        "Автодвижение" => "Auto motion",
        "Пауза в играх: вкл" => "Pause in games on",
        "Пауза в играх: выкл" => "Pause in games off",
        "Пульс ORBIT: вкл" => "Click pulse on",
        "Пульс ORBIT: выкл" => "Click pulse off",
        "ПРИМЕНИТЬ" => "APPLY",
        "Выйти" => "Exit",
        "Вернуть системный курсор" => "Restore Windows cursors",
        "Настройки приложения" => "Application settings",
        "Назад" => "Back",
        "НАЗАД В СТУДИЮ" => "BACK TO STUDIO",
        "Отменить изменения" => "Discard changes",
        "Двойной щелчок по указателю меняет его форму" => {
            "Double-click a pointer to change its shape"
        }
        "Esc  ·  Вернуться к сохранённым настройкам" => {
            "Esc  ·  Discard changes"
        }
        "ГОТОВ К НАСТРОЙКЕ" => "READY",
        "Схема применена" => "Applied",
        "СХЕМА ПРИМЕНЕНА" => "APPLIED",
        "НАСТРОЙ КУРСОР И ПРИМЕНИ" => "PREVIEW YOUR CHANGES",
        "Для анимаций оставьте CursorFlux в трее." => {
            "Keep CursorFlux running for motion effects."
        }
        "СВЕТЛЫЙ ФОН" => "LIGHT",
        "ТЁМНЫЙ ФОН" => "DARK",
        "Ⅱ ПАУЗА" => "Ⅱ PAUSE",
        "▶ ПУСК" => "▶ PLAY",
        "Авто" => "Auto",
        "Схема Windows и запуск приложения — независимые настройки." => {
            "Cursor persistence and automatic startup are independent."
        }
        "Курсор по умолчанию" => "Default cursors",
        "Выбранные указатели останутся после выхода из CursorFlux." => {
            "Your pointers will stay in place after CursorFlux exits."
        }
        "После выхода вернутся прежние указатели Windows." => {
            "Your previous Windows cursors will return on exit."
        }
        "При полном выходе анимации отключатся. Оставь приложение в трее и включи автозапуск." => {
            "Motion effects stop on exit. Keep CursorFlux in the tray and enable startup to retain them."
        }
        "Сохранение включено: «Применить» меняет схему по умолчанию" => {
            "Apply changes your default cursor scheme"
        }
        "При выходе схема Windows восстанавливается" => {
            "Restore Windows cursors on exit"
        }
        "Сбрасывать при выходе" => "Restore on exit",
        "Сделать выбранную схему по умолчанию" => {
            "Make selected scheme the default"
        }
        "Запуск вместе с Windows" => "Start with Windows",
        "CursorFlux запустится тихо в трее после входа в Windows." => {
            "CursorFlux starts in the tray when you sign in."
        }
        "АВТОЗАПУСК ВКЛЮЧЁН" => "STARTUP ENABLED",
        "АВТОЗАПУСК ВЫКЛЮЧЕН" => "STARTUP DISABLED",
        "Включить автозапуск" => "Enable startup",
        "Отключить автозапуск" => "Disable startup",
        "Масштаб интерфейса" => "Interface scale",
        "Масштаб меняет только интерфейс, не размер системного курсора." => {
            "Interface scale does not affect the cursor size."
        }
        "Найти набор…" => "Find pack…",
        "Переименовать…" => "Rename…",
        "Убрать из библиотеки" => "Remove from library",
        "Сохранить копию…" => "Save a copy…",
        "Поиск в библиотеке" => "Search library",
        "Сохранить копию" => "Save a copy",
        "Новое имя набора" => "New pack name",
        "Отмена" => "Cancel",
        "Найти" => "Find",
        "Сохранить" => "Save",
        "Включите эффект, чтобы настроить движение" => {
            "Enable an effect to adjust motion"
        }
        "Размер задан файлами" => "Size defined by files",
        "ФАЙЛЫ НАБОРА" => "PACK FILES",
        "17 из 17 указателей" => "17 of 17 pointers",
        "Для замены выберите роль" => "Select a pointer and click",
        "и нажмите «Импорт в роль»." => "Replace file to change it.",
        "Выберите указатель для просмотра на двух фонах" => {
            "Select a pointer to see both backgrounds"
        }
        "Изменения вступят в силу после применения." => {
            "Click Apply to activate your changes."
        }
        "Проверяю GitHub…" => "Checking GitHub…",
        "✓  Последняя версия" => "Up to date",
        "↻  Повторить проверку" => "Retry",
        "Скачиваю обновление…" => "Downloading…",
        "Изменения отменены" => "Changes discarded",
        "Набор сохранён" => "Pack saved",
        "Набор загружен для просмотра" => "Pack loaded",
        "СИСТЕМНЫЙ КУРСОР ВОССТАНОВЛЕН" => "WINDOWS CURSORS RESTORED",
        "Указатель" => "Arrow",
        "Стандартный выбор" => "Arrow",
        "Ссылка" => "Link",
        "Интерактивная ссылка" => "Link",
        "Текст" => "Text",
        "Редактирование текста" => "Text",
        "Загрузка" => "Busy",
        "Ожидание" => "Busy",
        "Фон" => "Working",
        "Приложение запускается" => "Working",
        "Точность" => "Precision",
        "Перекрестие" => "Precision",
        "Ширина" => "Width",
        "Горизонтальный размер" => "Width",
        "Высота" => "Height",
        "Вертикальный размер" => "Height",
        "Диаг. ↘" => "NW–SE",
        "Диагональное изменение" => "NE–SW",
        "Диаг. ↗" => "NE–SW",
        "Сдвиг" => "Move",
        "Четыре направления" => "Move",
        "Запрет" => "Unavailable",
        "Недоступное действие" => "Unavailable",
        "Альтерн." => "Alternate",
        "Альтернативный выбор" => "Alternate",
        "Справка" => "Help",
        "Помощь" => "Help",
        "Перо" => "Pen",
        "Рукописный ввод" => "Pen",
        "Метка" => "Location",
        "Выбор места" => "Location",
        "Контакт" => "Person",
        "Выбор человека" => "Person",
        "Автозапуск включён" => "Startup enabled",
        "Автозапуск выключен" => "Startup disabled",
        "Windows — стандарт" => "Windows default",
        "Windows — крупный" => "Windows large",
        "Windows — очень крупный" => "Windows extra large",
        "Текущая схема Windows" => "Current Windows scheme",
        "ZIP сохранён · 17 указателей" => "ZIP saved · 17 pointers",
        "КАТАЛОГ ОБНОВЛЁН" => "LIBRARY REFRESHED",
        "У ФАЙЛА СВОЯ ФОРМА" => "Shape defined by file",
        _ => text,
    }
}
