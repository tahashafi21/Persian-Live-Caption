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

`Windows audio loopback → voice activity detection → streaming ASR → local English-to-Persian translation → subtitle overlay`

## Planned technology

| Component | Candidate |
| --- | --- |
| Desktop UI | Python + PySide6 |
| Windows audio capture | WASAPI loopback |
| Speech recognition | TinyASR (evaluation candidate) |
| Voice activity detection | Silero VAD (evaluation candidate) |
| Translation | A compact local model with English-to-Persian support |
| Subtitle output | SRT / TXT |

Technology choices are provisional and will be validated with real-time latency, accuracy, memory use, and licensing tests before being finalized.

## Initial milestones

1. **Audio proof of concept** — capture system playback and expose audio chunks.
2. **ASR benchmark** — evaluate TinyASR on real English dialogue and measure latency.
3. **Translation benchmark** — select an offline model that produces natural Persian.
4. **Live pipeline** — connect audio, ASR, and translation with sentence buffering.
5. **Overlay UI** — add subtitle display, controls, and appearance settings.
6. **Export and packaging** — SRT/TXT export and a Windows build.

## Development

The repository is currently being scaffolded. Setup instructions will be added once the first runnable prototype and its dependency versions are established.

## Privacy

The intended design is local-first: audio is processed on the user's device and is not uploaded to a remote service. Model downloads may require an internet connection during initial setup.

## License

This project is licensed under the Apache License 2.0. See [LICENSE](LICENSE).
