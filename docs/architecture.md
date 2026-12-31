# Architecture (proposed)

## Runtime flow

1. Capture playback audio from Windows using WASAPI loopback.
2. Convert audio to the sample rate and format expected by the selected ASR engine.
3. Optionally run voice activity detection to avoid processing silence.
4. Feed short overlapping audio chunks to a streaming-capable ASR engine.
5. Stabilize partial hypotheses and commit completed phrases.
6. Translate committed English phrases to Persian using a local translation model.
7. Render Persian text in a transparent, always-on-top desktop overlay.

## Design constraints

- **Offline after setup:** inference must not depend on a network connection.
- **Low latency:** partial recognition should appear quickly without excessive subtitle flicker.
- **Stable captions:** prefer phrase-level commits over translating every unstable partial token.
- **Resource-aware:** measure CPU, RAM, and, where supported, accelerator use on target hardware.
- **Replaceable engines:** keep ASR and translation behind interfaces so models can be swapped.

## Open evaluation questions

- TinyASR runtime availability and integration path on Windows.
- Recognition quality for conversational English, accents, fast speech, and background music.
- Translation model quality and latency for English-to-Persian.
- Audio chunk duration, overlap, and subtitle timing strategy.
- Packaging model weights separately from the application.
