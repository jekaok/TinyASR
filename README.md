# TinyASR for Windows

[Русский](README.ru.md) · English · [Downloads](https://github.com/jekaok/TinyASR/releases)

Offline voice dictation for Windows. A single executable sits in the system tray. Hold a shortcut, speak, then release it to transcribe and paste. No account, installer, Python, or separate model download required.

This is an independent Windows utility built with [dkaraush/tinyasr](https://github.com/dkaraush/tinyasr), not an official Telegram app.

## Get started

1. Download `TinyASR.exe` from Releases and run it. You may find its tray icon under the hidden-icons arrow.
2. Place the cursor in a text field. Hold **left Ctrl**, wait for the short cue, then speak.
3. Release the key. TinyASR inserts the recognized text without sending it. If the original field temporarily loses focus, TinyASR waits up to 1.15 seconds for it to return. If focus is already there, there is no added delay. If focus does not return or the app does not accept automatic paste, paste manually from the clipboard.

Open the tray menu to change the shortcut, **Interface language**, **Recognition language**, sounds, audio ducking, or Windows startup. Auto uses the embedded TinyLID model to select one of Russian, Ukrainian or English for each recording; very short phrases may be misclassified.

| Setting | First-run default |
| --- | --- |
| Interface | Russian; English is also available |
| Recognition | Russian; Ukrainian, English, and Auto are available |
| Shortcut | Left Ctrl, hold to dictate |
| Sounds | Enabled, Felt |
| Audio ducking | Enabled; other active apps are temporarily reduced to 10% of their previous volume |
| Start with Windows | Enabled for the current user; disable it in the tray menu |

The app opens the default microphone only during recording, up to 60 seconds at a time. A change of default microphone takes effect on the next recording. Recognized text goes through the Windows clipboard. The app itself does not send audio or text over the network or save recordings to disk. Windows clipboard history and synchronization are separate OS settings. The optional `--transcribe` command explicitly writes its result to a file.

Ordinary modifier shortcuts such as Ctrl+C and Ctrl+V remain available. When a modifier is assigned as the recording key, TinyASR waits 160 ms before starting and cancels recording if it becomes a key combination. If another app also temporarily adjusts the same mixer volumes, use audio ducking in only one app.

**Release:** Windows x64, unsigned. Compare the EXE with the SHA‑256 manifest in Releases if you want to verify the download. Before uninstalling, turn off **Start with Windows**, exit from the tray, and remove the executable.

## Build

Use Windows x64, Rust with the MSVC toolchain, Visual Studio Build Tools (Desktop development with C++) and a Windows SDK.

```powershell
cargo test --locked
cargo build --release --locked
```

The executable is `target\release\TinyASR.exe`. The ASR, TinyLID and Silero VAD models, the icon and the sound cues are embedded at build time. See [model provenance](models/SOURCES.txt), [third-party notices](THIRD_PARTY_NOTICES.md), and [release notes](CHANGELOG.md), and [v0.2.0 test results](TEST_RESULTS.md).

## License

From v0.2.0, the Windows utility, linked tinyasr engine and embedded en/ru/uk and TinyLID models are distributed under [Apache-2.0](LICENSE). Silero VAD remains MIT. Older v0.1.x release tags retain their original GPL-3.0-or-later terms. Releases point to the matching source at the release tag. See [third-party notices](THIRD_PARTY_NOTICES.md) for exact origins and license texts.
