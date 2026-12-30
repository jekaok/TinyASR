# Third-party notices / Сторонние компоненты

This repository is an independent Windows dictation utility. Its code is Apache-2.0 from v0.2.0. The components below keep their own notices and terms.

Это независимая утилита диктовки под Windows. Начиная с v0.2.0 её код распространяется под Apache-2.0. У сторонних компонентов сохраняются их условия и уведомления.

## Embedded models / Встроенные модели

- **tinyasr en/ru/uk**: [original unchanged model at `fcb04d3b46fde69a6f73461a75567f94d613f0f9`](https://github.com/dkaraush/tinyasr/blob/fcb04d3b46fde69a6f73461a75567f94d613f0f9/models/en-ru-uk.tzf.gz), now distributed under Apache-2.0 as confirmed by the [current model repository](https://huggingface.co/TelegramMessenger/TinyASR/blob/main/models/en-ru-uk.tzf.gz). See [upstream license change](https://github.com/dkaraush/tinyasr/commit/ded454fb883c967cbb970a866170ada4b7f85fc9), [model checkpoints and training information](https://huggingface.co/TelegramMessenger/TinyASR), and [YODAS v3 dataset attribution](https://huggingface.co/datasets/espnet/yodas3).
- **TinyLID**: [unchanged upstream quantized language identification model](https://huggingface.co/TelegramMessenger/TinyASR/blob/main/models/tinylid.bin.gz), Apache-2.0; used only for Auto. [Apache license](LICENSE).
- **Silero VAD**: [unchanged copy bundled upstream](https://github.com/dkaraush/tinyasr/blob/fcb04d3b46fde69a6f73461a75567f94d613f0f9/models/silero_vad.onnx.gz), [MIT license](licenses/SILERO-MIT.txt).
- [File versions and SHA-256 / Версии и контрольные суммы](models/SOURCES.txt).

## App assets / Ресурсы приложения

The tray icon and the four pairs of local cue sounds are project assets. No Telegram or GitHub logos or system audio samples are bundled as project assets.

Значок трея и четыре пары звуковых сигналов относятся к ресурсам проекта. Логотипы Telegram и GitHub и звуковые файлы Windows не входят в поставку.

## Rust dependencies / Зависимости Rust

Versions are pinned in [Cargo.lock](Cargo.lock). This list covers the Windows x64 build graph, including build-time dependencies. The original license choices are preserved.

Версии зафиксированы в [Cargo.lock](Cargo.lock). Ниже зависимости сборки Windows x64, включая инструменты сборки.

| Component | License as declared | Source |
| --- | --- | --- |
| adler2 2.0.1 | 0BSD OR MIT OR Apache-2.0 | [crate](https://crates.io/crates/adler2/2.0.1) · [LICENSE-0BSD](licenses/adler2-2.0.1/LICENSE-0BSD), [LICENSE-APACHE](licenses/adler2-2.0.1/LICENSE-APACHE), [LICENSE-MIT](licenses/adler2-2.0.1/LICENSE-MIT) |
| cc 1.14.0 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/cc/1.14.0) · [LICENSE-APACHE](licenses/cc-1.14.0/LICENSE-APACHE), [LICENSE-MIT](licenses/cc-1.14.0/LICENSE-MIT) |
| cfg-if 1.0.5 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/cfg-if/1.0.5) · [LICENSE-APACHE](licenses/cfg-if-1.0.5/LICENSE-APACHE), [LICENSE-MIT](licenses/cfg-if-1.0.5/LICENSE-MIT) |
| cpal 0.16.0 | Apache-2.0 | [crate](https://crates.io/crates/cpal/0.16.0) · [LICENSE](licenses/cpal-0.16.0/LICENSE) |
| crc32fast 1.5.6 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/crc32fast/1.5.6) · [LICENSE-APACHE](licenses/crc32fast-1.5.6/LICENSE-APACHE), [LICENSE-MIT](licenses/crc32fast-1.5.6/LICENSE-MIT) |
| dasp_sample 0.11.0 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/dasp_sample/0.11.0) · [LICENSE-MIT](licenses/dasp_sample-0.11.0/LICENSE-MIT), [LICENSE-APACHE](licenses/dasp_sample-0.11.0/LICENSE-APACHE) |
| embed-resource 3.0.12 | MIT | [crate](https://crates.io/crates/embed-resource/3.0.12) · [LICENSE](licenses/embed-resource-3.0.12/LICENSE) |
| equivalent 1.0.3 | Apache-2.0 OR MIT | [crate](https://crates.io/crates/equivalent/1.0.3) · [LICENSE-APACHE](licenses/equivalent-1.0.3/LICENSE-APACHE), [LICENSE-MIT](licenses/equivalent-1.0.3/LICENSE-MIT) |
| find-msvc-tools 0.1.18 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/find-msvc-tools/0.1.18) · [LICENSE-APACHE](licenses/find-msvc-tools-0.1.18/LICENSE-APACHE), [LICENSE-MIT](licenses/find-msvc-tools-0.1.18/LICENSE-MIT) |
| flate2 1.1.11 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/flate2/1.1.11) · [LICENSE-APACHE](licenses/flate2-1.1.11/LICENSE-APACHE), [LICENSE-MIT](licenses/flate2-1.1.11/LICENSE-MIT) |
| hashbrown 0.17.2 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/hashbrown/0.17.2) · [LICENSE-APACHE](licenses/hashbrown-0.17.2/LICENSE-APACHE), [LICENSE-MIT](licenses/hashbrown-0.17.2/LICENSE-MIT) |
| hound 3.5.1 | Apache-2.0 | [crate](https://crates.io/crates/hound/3.5.1) · [license](licenses/hound-3.5.1/license) |
| indexmap 2.15.0 | Apache-2.0 OR MIT | [crate](https://crates.io/crates/indexmap/2.15.0) · [LICENSE-APACHE](licenses/indexmap-2.15.0/LICENSE-APACHE), [LICENSE-MIT](licenses/indexmap-2.15.0/LICENSE-MIT) |
| libc 0.2.191 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/libc/0.2.191) · [LICENSE-APACHE](licenses/libc-0.2.191/LICENSE-APACHE), [LICENSE-MIT](licenses/libc-0.2.191/LICENSE-MIT) |
| memchr 2.8.4 | Unlicense OR MIT | [crate](https://crates.io/crates/memchr/2.8.4) · [COPYING](licenses/memchr-2.8.4/COPYING), [LICENSE-MIT](licenses/memchr-2.8.4/LICENSE-MIT), [UNLICENSE](licenses/memchr-2.8.4/UNLICENSE) |
| miniz_oxide 0.9.1 | MIT OR Zlib OR Apache-2.0 | [crate](https://crates.io/crates/miniz_oxide/0.9.1) · [LICENSE](licenses/miniz_oxide-0.9.1/LICENSE), [LICENSE-APACHE.md](licenses/miniz_oxide-0.9.1/LICENSE-APACHE.md), [LICENSE-MIT.md](licenses/miniz_oxide-0.9.1/LICENSE-MIT.md), [LICENSE-ZLIB.md](licenses/miniz_oxide-0.9.1/LICENSE-ZLIB.md) |
| proc-macro2 1.0.107 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/proc-macro2/1.0.107) · [LICENSE-APACHE](licenses/proc-macro2-1.0.107/LICENSE-APACHE), [LICENSE-MIT](licenses/proc-macro2-1.0.107/LICENSE-MIT) |
| quote 1.0.47 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/quote/1.0.47) · [LICENSE-APACHE](licenses/quote-1.0.47/LICENSE-APACHE), [LICENSE-MIT](licenses/quote-1.0.47/LICENSE-MIT) |
| rustc_version 0.4.1 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/rustc_version/0.4.1) · [LICENSE-APACHE](licenses/rustc_version-0.4.1/LICENSE-APACHE), [LICENSE-MIT](licenses/rustc_version-0.4.1/LICENSE-MIT) |
| semver 1.0.28 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/semver/1.0.28) · [LICENSE-APACHE](licenses/semver-1.0.28/LICENSE-APACHE), [LICENSE-MIT](licenses/semver-1.0.28/LICENSE-MIT) |
| serde_core 1.0.230 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/serde_core/1.0.230) · [LICENSE-APACHE](licenses/serde_core-1.0.230/LICENSE-APACHE), [LICENSE-MIT](licenses/serde_core-1.0.230/LICENSE-MIT) |
| serde_spanned 1.1.3 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/serde_spanned/1.1.3) · [LICENSE-APACHE](licenses/serde_spanned-1.1.3/LICENSE-APACHE), [LICENSE-MIT](licenses/serde_spanned-1.1.3/LICENSE-MIT) |
| shlex 2.0.1 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/shlex/2.0.1) · [LICENSE-APACHE](licenses/shlex-2.0.1/LICENSE-APACHE), [LICENSE-MIT](licenses/shlex-2.0.1/LICENSE-MIT) |
| simd-adler32 0.3.10 | MIT | [crate](https://crates.io/crates/simd-adler32/0.3.10) · [LICENSE.md](licenses/simd-adler32-0.3.10/LICENSE.md) |
| syn 2.0.119 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/syn/2.0.119) · [LICENSE-APACHE](licenses/syn-2.0.119/LICENSE-APACHE), [LICENSE-MIT](licenses/syn-2.0.119/LICENSE-MIT) |
| tinyasr 0.1.0 (Git revision c2e03f26) | Apache-2.0 | [pinned upstream source](https://github.com/dkaraush/tinyasr/tree/c2e03f26442ab2e4b9e14c3919a85eede2f86d84) · [LICENSE](licenses/tinyasr-0.1.0/LICENSE) |
| toml 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/toml/1.2.3+spec-1.1.0) · [LICENSE-APACHE](licenses/toml-1.2.3+spec-1.1.0/LICENSE-APACHE), [LICENSE-MIT](licenses/toml-1.2.3+spec-1.1.0/LICENSE-MIT) |
| toml_datetime 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/toml_datetime/1.1.3+spec-1.1.0) · [LICENSE-APACHE](licenses/toml_datetime-1.1.3+spec-1.1.0/LICENSE-APACHE), [LICENSE-MIT](licenses/toml_datetime-1.1.3+spec-1.1.0/LICENSE-MIT) |
| toml_parser 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/toml_parser/1.1.7+spec-1.1.0) · [LICENSE-APACHE](licenses/toml_parser-1.1.7+spec-1.1.0/LICENSE-APACHE), [LICENSE-MIT](licenses/toml_parser-1.1.7+spec-1.1.0/LICENSE-MIT) |
| toml_writer 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/toml_writer/1.2.0+spec-1.1.0) · [LICENSE-APACHE](licenses/toml_writer-1.2.0+spec-1.1.0/LICENSE-APACHE), [LICENSE-MIT](licenses/toml_writer-1.2.0+spec-1.1.0/LICENSE-MIT) |
| unicode-ident 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | [crate](https://crates.io/crates/unicode-ident/1.0.27) · [LICENSE-APACHE](licenses/unicode-ident-1.0.27/LICENSE-APACHE), [LICENSE-MIT](licenses/unicode-ident-1.0.27/LICENSE-MIT), [LICENSE-UNICODE](licenses/unicode-ident-1.0.27/LICENSE-UNICODE) |
| vswhom 0.1.0 | MIT | [crate](https://crates.io/crates/vswhom/0.1.0) · [LICENSE](licenses/vswhom-0.1.0/LICENSE) |
| vswhom-sys 0.1.3 | MIT | [crate](https://crates.io/crates/vswhom-sys/0.1.3) · [LICENSE](licenses/vswhom-sys-0.1.3/LICENSE) |
| windows 0.54.0 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows/0.54.0) · [license-apache-2.0](licenses/windows-0.54.0/license-apache-2.0), [license-mit](licenses/windows-0.54.0/license-mit) |
| windows 0.62.2 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows/0.62.2) · [license-apache-2.0](licenses/windows-0.62.2/license-apache-2.0), [license-mit](licenses/windows-0.62.2/license-mit) |
| windows-collections 0.3.2 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-collections/0.3.2) · [license-apache-2.0](licenses/windows-collections-0.3.2/license-apache-2.0), [license-mit](licenses/windows-collections-0.3.2/license-mit) |
| windows-core 0.54.0 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-core/0.54.0) · [license-apache-2.0](licenses/windows-core-0.54.0/license-apache-2.0), [license-mit](licenses/windows-core-0.54.0/license-mit) |
| windows-core 0.62.2 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-core/0.62.2) · [license-apache-2.0](licenses/windows-core-0.62.2/license-apache-2.0), [license-mit](licenses/windows-core-0.62.2/license-mit) |
| windows-future 0.3.2 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-future/0.3.2) · [license-apache-2.0](licenses/windows-future-0.3.2/license-apache-2.0), [license-mit](licenses/windows-future-0.3.2/license-mit) |
| windows-implement 0.60.2 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-implement/0.60.2) · [license-apache-2.0](licenses/windows-implement-0.60.2/license-apache-2.0), [license-mit](licenses/windows-implement-0.60.2/license-mit) |
| windows-interface 0.59.3 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-interface/0.59.3) · [license-apache-2.0](licenses/windows-interface-0.59.3/license-apache-2.0), [license-mit](licenses/windows-interface-0.59.3/license-mit) |
| windows-link 0.2.1 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-link/0.2.1) · [license-apache-2.0](licenses/windows-link-0.2.1/license-apache-2.0), [license-mit](licenses/windows-link-0.2.1/license-mit) |
| windows-numerics 0.3.1 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-numerics/0.3.1) · [license-apache-2.0](licenses/windows-numerics-0.3.1/license-apache-2.0), [license-mit](licenses/windows-numerics-0.3.1/license-mit) |
| windows-result 0.1.2 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-result/0.1.2) · [license-apache-2.0](licenses/windows-result-0.1.2/license-apache-2.0), [license-mit](licenses/windows-result-0.1.2/license-mit) |
| windows-result 0.4.1 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-result/0.4.1) · [license-apache-2.0](licenses/windows-result-0.4.1/license-apache-2.0), [license-mit](licenses/windows-result-0.4.1/license-mit) |
| windows-strings 0.5.1 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-strings/0.5.1) · [license-apache-2.0](licenses/windows-strings-0.5.1/license-apache-2.0), [license-mit](licenses/windows-strings-0.5.1/license-mit) |
| windows-sys 0.61.2 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-sys/0.61.2) · [license-apache-2.0](licenses/windows-sys-0.61.2/license-apache-2.0), [license-mit](licenses/windows-sys-0.61.2/license-mit) |
| windows-targets 0.52.6 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-targets/0.52.6) · [license-apache-2.0](licenses/windows-targets-0.52.6/license-apache-2.0), [license-mit](licenses/windows-targets-0.52.6/license-mit) |
| windows-threading 0.2.1 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows-threading/0.2.1) · [license-apache-2.0](licenses/windows-threading-0.2.1/license-apache-2.0), [license-mit](licenses/windows-threading-0.2.1/license-mit) |
| windows_x86_64_msvc 0.52.6 | MIT OR Apache-2.0 | [crate](https://crates.io/crates/windows_x86_64_msvc/0.52.6) · [license-apache-2.0](licenses/windows_x86_64_msvc-0.52.6/license-apache-2.0), [license-mit](licenses/windows_x86_64_msvc-0.52.6/license-mit) |
| winnow 1.0.5 | MIT | [crate](https://crates.io/crates/winnow/1.0.5) · [LICENSE-MIT](licenses/winnow-1.0.5/LICENSE-MIT) |
| winreg 0.56.0 | MIT | [crate](https://crates.io/crates/winreg/0.56.0) · [LICENSE](licenses/winreg-0.56.0/LICENSE) |
| zlib-rs 0.6.10 | Zlib | [crate](https://crates.io/crates/zlib-rs/0.6.10) · [LICENSE](licenses/zlib-rs-0.6.10/LICENSE) |
