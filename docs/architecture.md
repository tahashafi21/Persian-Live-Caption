# Architecture (proposed)

## Runtime flow

1. Capture playback audio from Windows using WASAPI loopback.
2. Convert audio to the sample rate and format expected by the selected ASR engine.
3. Optionally run voice activity detection to avoid processing silence.
4. Feed short overlapping audio chunks to a streaming-capable ASR engine.
5. Stabilize partial hypotheses and commit completed phrases.
6. Translate committed English phrases to Persian using a local translation model.
7. Render Persian text in a transparent, always-on-top desktop overlay.

## Implementation direction

- **Primary language: Rust.** Use Rust for the application shell, audio capture, buffering, pipeline orchestration, and UI integration.
- **UI: Slint is the initial candidate.** First validate a frameless, translucent, always-on-top Windows window, Persian font rendering, and right-to-left text layout. If a required overlay feature is not supported reliably, evaluate a small native Win32 layer rather than adding a heavyweight web runtime.
- **Windows audio:** use WASAPI through Windows APIs and Rust bindings. Keep loopback capture isolated behind an audio-source interface.
- **AI inference:** keep ASR and translation behind independent interfaces. Use a compatible local runtime; a model or runtime may use native libraries where that is more practical than a pure-Rust implementation.
- **Model assets:** keep downloaded weights separate from the executable and out of Git.

## Design constraints

- **Offline after setup:** inference must not depend on a network connection.
- **Low latency:** partial recognition should appear quickly without excessive subtitle flicker.
- **Stable captions:** prefer phrase-level commits over translating every unstable partial token.
- **Resource-aware:** measure CPU, RAM, GPU/NPU use where supported, and end-to-end latency on target hardware.
- **Lean native shell:** avoid shipping a browser engine unless a concrete UI requirement makes it necessary.
- **Replaceable engines:** keep ASR and translation behind interfaces so models can be swapped.
- **Graceful fallback:** the sphere animation must be optional and must not interfere with caption rendering.

## Open evaluation questions

- Slint support and behavior for transparent, always-on-top, click-through Windows overlays.
- WASAPI loopback integration and audio-device edge cases.
- TinyASR runtime availability and integration path on Windows.
- Recognition quality for conversational English, accents, fast speech, and background music.
- Translation model quality and latency for English-to-Persian.
- Audio chunk duration, overlap, and subtitle timing strategy.
- Packaging model weights separately from the application.
