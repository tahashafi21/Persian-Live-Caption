# Local model choices

## English speech recognition

- Model: `ggml-tiny.en-q5_1.bin`
- Format: Whisper.cpp GGML, 5-bit quantized.
- Download: Hugging Face `ggerganov/whisper.cpp`.
- Runtime: `whisper-rs` / whisper.cpp.
- Expected file size: approximately 32 MB.

The application downloads this file into its per-user model directory the first time it is started. It is an English-only model, selected because the app's source audio is expected to be English and the quantized Tiny model is relatively small.

## English-to-Persian translation

- Model: `qwen2.5:1.5b`
- Runtime: Ollama, through its local HTTP API.
- Approximate download size: 986 MB (Q4_K_M).
- Use: concise English-to-Persian subtitle translation.

Ollama must be installed separately. The app starts `ollama serve` if a local Ollama server is not already responding, and pulls the model when it is missing.

## Privacy and network behavior

Audio samples, recognized English, and Persian translations are handled locally. The app sends inference requests only to the local Ollama endpoint `127.0.0.1:11434`. Network access is used for first-run downloads of model files; this is not a cloud transcription or translation service.

## Quality and performance caveats

The Qwen model is deliberately small. Multilingual capability does not guarantee high-quality Persian subtitles in every domain. Test technical terms, fast dialogue, colloquial speech, and names before relying on the output. CPU/GPU behavior depends on the installed Ollama runtime and machine configuration; the application does not explicitly target the laptop NPU.
