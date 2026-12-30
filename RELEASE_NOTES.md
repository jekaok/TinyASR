## TinyASR v0.2.0 · Windows x64

**Русский:** обновлён движок TinyASR, добавлено отдельное автоопределение языка TinyLID, переход на Apache 2.0. Сохранены русский по умолчанию, настройки, горячие клавиши, приглушение и восстановление фокуса. Программа остаётся автономным EXE, без установки и скачивания моделей.

**English:** updated TinyASR engine, dedicated TinyLID language identification in Auto, Apache 2.0 license. Existing settings, Russian defaults, hotkeys, audio ducking and focus recovery are preserved. One standalone EXE, no installer or model downloads.

**Проверка / Testing:** на одинаковых тестовых записях Auto стал быстрее и верно выбрал язык длинных фраз; очень короткие фразы всё ещё могут определяться ошибочно. Ручной русский режим остаётся по умолчанию и поддерживает распространённые английские слова. / On identical test recordings, Auto was faster and selected the correct language for longer phrases; very short phrases may still be misclassified. Russian remains the default and supports common English words.

[Test results / Результаты тестов](TEST_RESULTS.md).

Windows x64, unsigned. Check `SHA256SUMS.txt`. Previous releases are retained under their original licenses.
