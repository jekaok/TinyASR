#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum UiLanguage {
    #[default]
    Russian,
    English,
}

impl UiLanguage {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "ru" => Some(Self::Russian),
            "en" => Some(Self::English),
            _ => None,
        }
    }

    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Russian => "ru",
            Self::English => "en",
        }
    }

    pub(crate) fn choose<T>(self, ru: T, en: T) -> T {
        match self {
            Self::Russian => ru,
            Self::English => en,
        }
    }

    pub(crate) fn text(self) -> &'static Text {
        self.choose(&RU, &EN)
    }
}

pub(crate) struct Text {
    pub(crate) model_error: &'static str,
    pub(crate) recording: &'static str,
    pub(crate) processing: &'static str,
    pub(crate) binder: &'static str,
    pub(crate) no_speech: &'static str,
    pub(crate) ready: &'static str,
    pub(crate) save_error: &'static str,
    pub(crate) mic_error: &'static str,
    pub(crate) recording_error: &'static str,
    pub(crate) recognition_error: &'static str,
    pub(crate) model_load_error: &'static str,
    pub(crate) copied: &'static str,
    pub(crate) clipboard_error: &'static str,
    pub(crate) autostart_save_error: &'static str,
    pub(crate) autostart_enable_error: &'static str,
    pub(crate) recording_menu: &'static str,
    pub(crate) recognizing_menu: &'static str,
    pub(crate) idle_menu: &'static str,
    pub(crate) auto_language: &'static str,
    pub(crate) speech_language: &'static str,
    pub(crate) enable_sounds: &'static str,
    pub(crate) sounds: &'static str,
    pub(crate) ducking: &'static str,
    pub(crate) windows_startup: &'static str,
    pub(crate) exit: &'static str,
    pub(crate) binding_hint: &'static str,
    pub(crate) autostart_change_error: &'static str,
    pub(crate) interface_language: &'static str,
    pub(crate) start_error: &'static str,
    pub(crate) class_error: &'static str,
    pub(crate) window_error: &'static str,
    pub(crate) hook_error: &'static str,
    pub(crate) tray_error: &'static str,
    pub(crate) shortcut: &'static str,
    pub(crate) sound_labels: [&'static str; 4],
}

const RU: Text = Text {
    model_error: "ошибка модели",
    recording: "запись",
    processing: "обработка",
    binder: "нажми новую клавишу",
    no_speech: "Речь не распознана",
    ready: "готово",
    save_error: "Не удалось сохранить настройки.",
    mic_error: "Микрофон не открылся. Проверь устройство и разрешения Windows.",
    recording_error: "Запись прервалась: проверь микрофон.",
    recognition_error: "Распознавание недоступно.",
    model_load_error: "Встроенная модель не загрузилась.",
    copied: "Текст в буфере обмена. Вставь его вручную.",
    clipboard_error: "Буфер обмена занят. Не удалось вставить текст.",
    autostart_save_error: "Не удалось сохранить настройку автозапуска.",
    autostart_enable_error: "Не удалось включить автозапуск TinyASR.",
    recording_menu: "Идёт запись",
    recognizing_menu: "Распознавание…",
    idle_menu: "Зажми клавишу, чтобы говорить",
    auto_language: "Авто",
    speech_language: "Язык распознавания",
    enable_sounds: "Включить сигналы",
    sounds: "Звуки",
    ducking: "Приглушать звук при диктовке",
    windows_startup: "Запускать с Windows",
    exit: "Выход",
    binding_hint: "Нажми клавишу, колёсико или боковую кнопку. Esc — отмена.",
    autostart_change_error: "Не удалось изменить автозапуск TinyASR.",
    interface_language: "Язык интерфейса",
    start_error: "Не удалось запустить TinyASR.",
    class_error: "Не удалось зарегистрировать окно TinyASR.",
    window_error: "Не удалось создать окно TinyASR.",
    hook_error: "Не удалось подключить горячую клавишу.",
    tray_error: "Не удалось добавить значок в трей.",
    shortcut: "Горячая клавиша",
    sound_labels: ["Войлок", "Дерево", "Резина", "Капля"],
};

const EN: Text = Text {
    model_error: "model error",
    recording: "recording",
    processing: "processing",
    binder: "press a new shortcut",
    no_speech: "No speech detected",
    ready: "ready",
    save_error: "Couldn't save settings.",
    mic_error: "Couldn't open the microphone. Check the device and Windows permissions.",
    recording_error: "Recording stopped unexpectedly. Check the microphone.",
    recognition_error: "Speech recognition is unavailable.",
    model_load_error: "Couldn't load the built-in model.",
    copied: "Text copied to the clipboard. Paste it manually.",
    clipboard_error: "The clipboard is busy. Couldn't paste the text.",
    autostart_save_error: "Couldn't save the startup setting.",
    autostart_enable_error: "Couldn't enable TinyASR at Windows startup.",
    recording_menu: "Recording",
    recognizing_menu: "Recognizing speech…",
    idle_menu: "Hold the shortcut to dictate",
    auto_language: "Auto",
    speech_language: "Recognition language",
    enable_sounds: "Enable sounds",
    sounds: "Sounds",
    ducking: "Lower other sounds during dictation",
    windows_startup: "Start with Windows",
    exit: "Exit",
    binding_hint: "Press a key, the mouse wheel, or a side button. Press Esc to cancel.",
    autostart_change_error: "Couldn't change the TinyASR startup setting.",
    interface_language: "Interface language",
    start_error: "Couldn't start TinyASR.",
    class_error: "Couldn't register the TinyASR window.",
    window_error: "Couldn't create the TinyASR window.",
    hook_error: "Couldn't set up the global shortcut.",
    tray_error: "Couldn't add the tray icon.",
    shortcut: "Shortcut",
    sound_labels: ["Felt", "Wood", "Rubber", "Drop"],
};
