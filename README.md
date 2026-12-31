# Persian Live Caption

A local-first Windows desktop app for English system-audio captions with Persian translation.

The app captures the default Windows playback device, recognizes English speech locally, translates each recognized segment locally, and displays the Persian result in a frameless, always-on-top overlay.

> **Status:** Runnable prototype under active testing. The audio/ASR/translation path is connected in code, but end-to-end operation still needs verification on a real Windows desktop with an audio device and the required model downloads.

## Current pipeline

`WASAPI loopback → 5-second audio chunks → Whisper tiny.en Q5_1 → Qwen2.5 1.5B via local Ollama → Persian overlay + SRT/TXT export`

The first prototype processes fixed five-second windows. It is not yet token-streaming: captions normally appear after a window has been captured and processed. The small ASR and translation models are a compromise for local resource use; recognition and Persian translation quality must be tested with real dialogue.

## Requirements

- Windows 10 version 1607 or later.
- 64-bit Windows.
- Microsoft Visual C++ Build Tools (only needed to compile from source).
- LLVM/Clang and CMake (only needed to compile the Whisper native engine from source).
- [Ollama for Windows](https://ollama.com/download/windows), required for local translation.

## First run

1. Install Ollama for Windows.
2. Download or build the application.
3. Start the app and press **شروع زیرنویس زنده**.
4. On first use, the app starts the local Ollama service if necessary, downloads `qwen2.5:1.5b` (about 986 MB), and downloads the Whisper English model (about 32 MB).
5. Play English audio through the default Windows playback device. Persian captions should appear after each processed audio window.

Ollama and both model files are kept on the device. After setup, inference uses the local Ollama API at `127.0.0.1:11434`; audio and recognized text are not uploaded by this app. Internet access is needed for the first model downloads.

The translation model is an experimental compact model. If Persian output quality is not good enough, a larger model can be evaluated later.

## Build from source

Install Rust stable, Visual Studio Build Tools with the C++ workload, LLVM, and CMake.

```powershell
git clone https://github.com/tahashafi21/Persian-Live-Caption.git
cd Persian-Live-Caption
cargo run
```

Build an optimized Windows executable:

```powershell
cargo build --release
```

The executable is written to `target\release\persian-live-caption.exe`.

## Overlay

- Frameless and transparent window.
- Always on top.
- Drag from the header to move the window.
- Start/stop system-audio captioning.
- Show or hide the English source line.
- Persian text is right-aligned; English source text is secondary.

## Exported captions

Each run creates a fresh pair of files in the application's user data folder:

- `captions\captions.txt`
- `captions\captions.srt`

On Windows this is under the current user's application data directory, normally within `%APPDATA%\Neverest\PersianLiveCaption`.

## Models

- Speech recognition: Whisper tiny.en, Q5_1 quantization, using whisper.cpp through `whisper-rs`.
- Translation: Qwen2.5 1.5B Q4_K_M through Ollama.
- Audio capture: Windows WASAPI loopback in shared mode.

The application currently uses CPU inference for Whisper. It does not claim or require NPU acceleration.

## Known limitations

- Five-second non-overlapping audio windows add latency and can split a sentence at a window boundary.
- No advanced VAD is connected yet; the current silence filter is a simple RMS threshold.
- Translation quality and latency have not yet been benchmarked on different accents, games, and video sources.
- The overlay has basic controls but no settings panel, tray icon, or click-through mode yet.
- The app currently exports one fresh TXT/SRT pair per run, replacing the previous pair.

## License

This project is licensed under the Apache License 2.0. See [LICENSE](LICENSE).
