use anyhow::{Context, Result};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

pub fn load_model(path: &std::path::Path) -> Result<WhisperContext> {
    WhisperContext::new_with_params(
        path.to_string_lossy().as_ref(),
        WhisperContextParameters::default(),
    )
    .context("Could not load the local Whisper model")
}

pub fn transcribe(context: &WhisperContext, samples: &[f32]) -> Result<String> {
    if samples.len() < 8_000 {
        return Ok(String::new());
    }

    let mut state = context
        .create_state()
        .context("Could not create a Whisper inference state")?;

    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_language(Some("en"));
    params.set_n_threads(4);
    params.set_print_special(false);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);
    params.set_no_timestamps(true);
    params.set_no_context(true);
    params.set_single_segment(true);

    state
        .full(params, samples)
        .context("Whisper failed while transcribing the captured audio")?;

    let text = state
        .as_iter()
        .map(|segment| segment.to_string())
        .collect::<Vec<_>>()
        .join(" ");

    Ok(text.trim().to_owned())
}
