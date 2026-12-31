mod asr;
mod audio;
mod models;
mod transcript;
mod translate;

use anyhow::{Context, Result, bail};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::MainWindow;

pub fn start(
    stop: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
    weak_window: slint::Weak<MainWindow>,
) -> Result<()> {
    thread::Builder::new()
        .name("persian-live-caption-pipeline".to_owned())
        .spawn(move || {
            let result = run_pipeline(&stop, weak_window.clone());

            // Remember whether the user requested a stop before forcing the capture thread
            // to leave, so genuine pipeline errors are not mistaken for user cancellation.
            let user_stopped = stop.load(Ordering::Relaxed);
            stop.store(true, Ordering::Relaxed);
            running.store(false, Ordering::Relaxed);
            post_running(&weak_window, false);

            match result {
                Ok(()) => post_status(&weak_window, "زیرنویس متوقف شد."),
                Err(_error) if user_stopped => {
                    post_status(&weak_window, "زیرنویس متوقف شد.")
                }
                Err(error) => post_status(&weak_window, &format!("خطا: {error:#}")),
            }
        })
        .context("Could not start the subtitle worker thread")?;

    Ok(())
}

fn run_pipeline(stop: &Arc<AtomicBool>, weak: slint::Weak<MainWindow>) -> Result<()> {
    let status_window = weak.clone();
    let status = move |message: &str| post_status(&status_window, message);

    status("در حال آماده‌سازی مدل ترجمه‌ی محلی...");
    let translator = translate::Translator::prepare(stop, &status)?;

    if stop.load(Ordering::Relaxed) {
        bail!("راه‌اندازی متوقف شد.");
    }

    status("در حال بررسی مدل تشخیص گفتار...");
    let model_path = models::ensure_whisper_model(stop, &status)?;
    let whisper = asr::load_model(&model_path)?;

    if stop.load(Ordering::Relaxed) {
        bail!("راه‌اندازی متوقف شد.");
    }

    let data_dir = models::data_dir()?;
    let mut transcript = transcript::TranscriptWriter::new(&data_dir)?;

    let (sender, receiver) =
        mpsc::channel::<std::result::Result<Vec<f32>, String>>();
    let capture_stop = Arc::clone(stop);
    let capture_thread = thread::Builder::new()
        .name("windows-wasapi-loopback".to_owned())
        .spawn(move || {
            if let Err(error) = audio::capture_loop(capture_stop, sender.clone()) {
                let _ = sender.send(Err(format!("{error:#}")));
            }
        })
        .context("Could not start the Windows audio-capture thread")?;

    status("در حال گوش‌دادن به صدای خروجی ویندوز...");
    let mut elapsed_ms = 0_u64;

    while !stop.load(Ordering::Relaxed) {
        let samples = match receiver.recv_timeout(Duration::from_millis(350)) {
            Ok(Ok(samples)) => samples,
            Ok(Err(error)) => {
                if !stop.load(Ordering::Relaxed) {
                    bail!("دریافت صدای سیستم ناموفق بود: {error}");
                }
                break;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                if !stop.load(Ordering::Relaxed) {
                    bail!("جریان صدای ویندوز به‌طور غیرمنتظره قطع شد.");
                }
                break;
            }
        };

        let chunk_duration_ms = (samples.len() as u64 * 1_000) / 16_000;
        let chunk_start_ms = elapsed_ms;
        elapsed_ms = elapsed_ms.saturating_add(chunk_duration_ms);

        if !audio::is_speech(&samples) {
            continue;
        }

        status("در حال تشخیص گفتار انگلیسی...");
        let english = asr::transcribe(&whisper, &samples)?;
        let english = english.trim();

        if english.is_empty() {
            continue;
        }

        post_source(&weak, english);
        status("در حال ترجمه‌ی محلی به فارسی...");
        let persian = translator.translate(english)?;

        transcript.append(chunk_start_ms, elapsed_ms, english, &persian)?;
        post_captions(&weak, english, &persian);
        status("در حال گوش‌دادن به صدای خروجی ویندوز...");
    }

    stop.store(true, Ordering::Relaxed);
    let _ = capture_thread.join();
    Ok(())
}

fn post_status(weak: &slint::Weak<MainWindow>, message: &str) {
    let weak = weak.clone();
    let message = message.to_owned();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(window) = weak.upgrade() {
            window.set_status_label(message.into());
        }
    });
}

fn post_running(weak: &slint::Weak<MainWindow>, running: bool) {
    let weak = weak.clone();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(window) = weak.upgrade() {
            window.set_running(running);
        }
    });
}

fn post_source(weak: &slint::Weak<MainWindow>, english: &str) {
    let weak = weak.clone();
    let english = english.to_owned();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(window) = weak.upgrade() {
            window.set_source_caption(english.into());
        }
    });
}

fn post_captions(weak: &slint::Weak<MainWindow>, english: &str, persian: &str) {
    let weak = weak.clone();
    let english = english.to_owned();
    let persian = persian.to_owned();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(window) = weak.upgrade() {
            window.set_source_caption(english.into());
            window.set_translated_caption(persian.into());
        }
    });
}
