# TinyASR v0.2.0 — verification / Проверка

**Windows x64, 30 December 2026.** Identical fixed input WAVs were tested against v0.1.1 and the v0.2.0 engine with 2 threads and beam 4. The table shows median recognition time in milliseconds (3 separate runs; excludes ASR model start-up, includes initial TinyLID loading in Auto). The RU and EN clips are synthetic Windows voices; the UK clip is a [published synthetic Ukrainian demo](https://huggingface.co/dmytro-m/uk-tts-tetiana). Results are illustrative, not a universal accuracy benchmark.

**Windows x64, 30 декабря 2026.** Сравнили одинаковые WAV на старом и новом движке, по три запуска (2 потока, beam 4). Время распознавания в мс: медиана, без загрузки основной модели, включая первую загрузку TinyLID в Auto. Русский и английский — синтезированные фразы Windows, украинский — публичный синтезированный образец. Это локальные тесты, а не универсальный бенчмарк.

| Language / Язык | Fixed / Вручную, 0.1.1 → 0.2.0 | Auto, 0.1.1 → 0.2.0 |
|---|---:|---:|
| Russian / Русский | 167 → 150 | 600 → 260 |
| English / Английский | 135 → 130 | 455 → 228 |
| Ukrainian / Украинский | 129 → 126 | 278 → 200 |

- 17 automated checks passed, including a real private Windows audio-session volume restoration test and language selection/silence checks. Existing default settings and focus recovery were preserved. Live microphone and interactive focus checks are not included in this table.
- On the longer RU fixture, the old Auto switched the beginning into Ukrainian; new Auto selected Russian correctly. All three longer fixtures selected their expected language. A very short Russian greeting was misclassified as Ukrainian with low confidence; short clips remain ambiguous. Fixed Russian recognized the continuous mixed phrase containing Windows and Telegram and the longer multilingual clip. Silence returned no text.
- 17 автоматических проверок прошли, включая восстановление громкости отдельной аудиосессии Windows и проверки определения языка/тишины. Настройки и механизм возврата фокуса сохранены. Живая диктовка и ручной тест фокуса отдельно.
- Новый Auto верно выбрал язык всех трёх длинных образцов; в старом Auto начало русской фразы было ошибочно украинским. Очень короткое русское приветствие новый TinyLID ошибочно отнёс к украинскому с низкой уверенностью. Ручной русский распознал непрерывную фразу с Windows и Telegram и длинный смешанный RU/EN образец. Тишина не дала текста.

The engine is pinned to [`c2e03f26`](https://github.com/dkaraush/tinyasr/commit/c2e03f26442ab2e4b9e14c3919a85eede2f86d84). The old ASR and Silero weights match byte-for-byte, and TinyLID is embedded. / Движок закреплён указанной ревизией; прежние веса идентичны, TinyLID встроен.
