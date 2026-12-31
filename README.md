# Persian Live Caption

Real-time, fully local English-to-Persian captions for Windows.

Persian Live Caption is an experimental desktop application that listens to system audio, recognizes spoken English, translates it into Persian, and displays the result in a configurable always-on-top subtitle overlay.

> **Project status:** Planning / early development. No working application or packaged release is available yet.

## Goals

- Capture Windows playback audio without recording through a microphone.
- Recognize English speech locally, with a streaming-first ASR engine.
- Translate recognized text from English to Persian on-device.
- Display readable Persian captions in a transparent, always-on-top overlay.
- Keep audio and transcription processing local; no cloud speech or translation API.
- Allow users to save generated captions as SRT or TXT.

## Planned pipeline

`Windows WASAPI loopback → voice activity detection → streaming ASR → local English-to-Persian translation → subtitle overlay`

## Planned technology

| Component | Direction / candidate |
| --- | --- |
| Application and UI | Rust + Slint (initial choice; validate transparent always-on-top support on Windows) |
| Windows audio capture | WASAPI via Windows APIs / Rust bindings |
| Speech recognition | TinyASR (evaluation candidate); compare with Faster-Whisper |
| Voice activity detection | Silero VAD (evaluation candidate) |
| Inference integration | Native Rust where practical; otherwise a local inference runtime behind a small adapter |
| Translation | A compact local model with English-to-Persian support |
| Subtitle output | SRT / TXT |

Rust is selected for the application shell, audio pipeline, and orchestration to keep the native app lean and reduce runtime overhead. This does **not** automatically make the AI models smaller or faster: model size, inference runtime, RAM use, and latency must be benchmarked separately. UI framework and Windows overlay capabilities will be validated in a small prototype before committing to the full implementation.

## Initial milestones

1. **Rust desktop shell** — create a minimal Windows app and validate transparent, always-on-top overlay behavior.
2. **Audio proof of concept** — capture system playback through WASAPI and expose audio chunks.
3. **ASR benchmark** — evaluate TinyASR and a suitable alternative on real English dialogue; measure latency and memory.
4. **Translation benchmark** — select an offline model that produces natural Persian.
5. **Live pipeline** — connect audio, ASR, and translation with sentence buffering.
6. **Overlay UI** — add the sphere-inspired visual, readable Persian captions, controls, and appearance settings.
7. **Export and packaging** — SRT/TXT export and a Windows build.

## Development

The repository is currently being scaffolded. Setup instructions will be added once the first runnable Rust prototype and its dependency versions are established.

## Privacy

The intended design is local-first: audio is processed on the user's device and is not uploaded to a remote service. Model downloads may require an internet connection during initial setup.

## License

This project is licensed under the Apache License 2.0. See [LICENSE](LICENSE).
