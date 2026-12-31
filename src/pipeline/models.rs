use anyhow::{Context, Result, bail};
use directories::ProjectDirs;
use reqwest::blocking::Client;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const WHISPER_MODEL_NAME: &str = "ggml-tiny.en-q5_1.bin";
const WHISPER_MODEL_URL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.en-q5_1.bin";

pub fn data_dir() -> Result<PathBuf> {
    let path = if let Some(project_dirs) =
        ProjectDirs::from("com", "Neverest", "PersianLiveCaption")
    {
        project_dirs.data_dir().to_path_buf()
    } else {
        std::env::current_dir()
            .context("Could not determine the application data directory")?
            .join("app-data")
    };

    fs::create_dir_all(&path)
        .with_context(|| format!("Could not create data directory: {}", path.display()))?;
    Ok(path)
}

pub fn ensure_whisper_model<F>(stop: &AtomicBool, status: F) -> Result<PathBuf>
where
    F: Fn(&str),
{
    let models_dir = data_dir()?.join("models");
    fs::create_dir_all(&models_dir)?;
    let model_path = models_dir.join(WHISPER_MODEL_NAME);

    if model_path.exists() {
        let metadata = fs::metadata(&model_path)?;
        if metadata.len() > 20_000_000 {
            return Ok(model_path);
        }
        let _ = fs::remove_file(&model_path);
    }

    if stop.load(Ordering::Relaxed) {
        bail!("Model setup was cancelled.");
    }

    status("در حال دریافت مدل تشخیص گفتار (حدود ۳۲ مگابایت)...");
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(20 * 60))
        .user_agent("Persian-Live-Caption/0.2")
        .build()?;

    let mut response = client
        .get(WHISPER_MODEL_URL)
        .send()
        .context("Could not connect to Hugging Face to download the speech model")?
        .error_for_status()
        .context("The speech model download returned an error")?;

    let partial_path = model_path.with_extension("bin.part");
    let mut output = File::create(&partial_path)
        .with_context(|| format!("Could not create {}", partial_path.display()))?;

    let mut copied = 0_u64;
    let mut buffer = [0_u8; 64 * 1024];

    loop {
        if stop.load(Ordering::Relaxed) {
            drop(output);
            let _ = fs::remove_file(&partial_path);
            bail!("Speech model download was cancelled.");
        }

        let read = response
            .read(&mut buffer)
            .context("Could not read the speech model download")?;

        if read == 0 {
            break;
        }

        output
            .write_all(&buffer[..read])
            .context("Could not save the speech model")?;
        copied += read as u64;
    }

    output.sync_all()?;
    drop(output);

    if copied < 20_000_000 {
        let _ = fs::remove_file(&partial_path);
        bail!("The downloaded speech model is incomplete ({} bytes).", copied);
    }

    if model_path.exists() {
        fs::remove_file(&model_path)?;
    }
    fs::rename(&partial_path, &model_path)?;
    Ok(model_path)
}
