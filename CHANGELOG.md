# Changelog / История изменений

## v0.2.0

- Updated the TinyASR engine to the Apache-2.0 Git revision; the existing English/Russian/Ukrainian ASR weights and Silero VAD remain unchanged.
- Auto now selects one language per recording with embedded TinyLID; fixed-language modes bypass language identification. Very short phrases may still be misclassified.
- The Windows utility is now licensed under Apache-2.0. Existing v0.1.x releases retain their original GPL terms. Russian defaults, settings, shortcut, audio ducking and 1.15-second focus recovery are preserved.

- Обновлён движок TinyASR до ревизии Apache-2.0; веса распознавания трёх языков и Silero VAD не изменены.
- Автоопределение теперь использует встроенный TinyLID для выбора одного языка на запись; ручные режимы работают без определения языка. Короткие фразы могут определяться ошибочно.
- Утилита переведена на Apache-2.0. Старые релизы сохраняют GPL. Русский по умолчанию, настройки, горячие клавиши, приглушение и ожидание возврата фокуса 1,15 секунды сохранены.

## v0.1.1

Improved automatic paste when the original input temporarily loses focus. If it does not return within 1.15 seconds, the text remains on the clipboard. No added delay when focus is unchanged.

Улучшена автовставка при временной потере фокуса. Если исходное поле не вернуло фокус за 1,15 секунды, текст остаётся в буфере. При сохранённом фокусе задержки нет.

## v0.1.0

First public release of the independent Windows tray utility for offline speech recognition. Includes the Russian and English interface, Russian/Ukrainian/English speech recognition, a configurable push-to-talk shortcut, sound cues and optional audio ducking.

Первый публичный релиз независимой утилиты для офлайн-диктовки из трея Windows. Интерфейс на русском и английском, распознавание русского, украинского и английского, настраиваемая клавиша диктовки, звуковые сигналы и приглушение других приложений.
