use anyhow::{Context, Result};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use wasapi::{AudioClient, Direction, SampleType, StreamMode, WaveFormat};

const SAMPLE_RATE: usize = 16_000;
const CHUNK_SECONDS: usize = 5;
const SAMPLES_PER_CHUNK: usize = SAMPLE_RATE * CHUNK_SECONDS;

pub fn capture_loop(
    stop: Arc<AtomicBool>,
    sender: Sender<std::result::Result<Vec<f32>, String>>,
) -> Result<()> {
    // WASAPI uses COM. Each capture thread must initialize its own apartment.
    let _com_initialized =
        windows_core::init_mta().context("Could not initialize Windows audio COM services")?;

    // Open the default render endpoint and initialize it as a loopback capture stream.
    let mut audio_client = AudioClient::new_default_device_client(Direction::Render)
        .join()
        .context("Could not open the default Windows playback device")?;

    let desired_format =
        WaveFormat::new(32, 32, SampleType::Float, SAMPLE_RATE, 1, None);
    let (default_period, _) = audio_client
        .get_device_period()
        .context("Could not query the playback device period")?;

    let mode = StreamMode::EventsShared {
        autoconvert: true,
        buffer_duration_hns: default_period,
    };

    audio_client
        .initialize_client(&desired_format, Direction::Capture, mode, None)
        .context("Could not initialize WASAPI loopback capture")?;

    let event = audio_client
        .set_get_eventhandle()
        .context("Could not create the WASAPI audio event")?;
    let capture = audio_client
        .get_audiocaptureclient()
        .context("Could not get the WASAPI capture client")?;

    audio_client
        .start_stream()
        .context("Could not start system-audio capture")?;

    let mut samples = Vec::with_capacity(SAMPLES_PER_CHUNK * 2);

    while !stop.load(Ordering::Relaxed) {
        // Audio events normally wake this thread as soon as a new packet is ready.
        if event.wait_for_event(500).is_err() {
            continue;
        }

        loop {
            if stop.load(Ordering::Relaxed) {
                break;
            }

            let frames = capture
                .get_next_packet_size()
                .context("Could not query the next WASAPI packet")?
                .unwrap_or(0);

            if frames == 0 {
                break;
            }

            let mut raw = vec![0_u8; frames as usize * 4];
            let (frames_read, _) = capture
                .read_from_device(&mut raw)
                .context("Could not read a WASAPI audio packet")?;

            let valid_bytes = (frames_read as usize * 4).min(raw.len());
            for bytes in raw[..valid_bytes].chunks_exact(4) {
                let sample = f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                samples.push(if sample.is_finite() {
                    sample.clamp(-1.0, 1.0)
                } else {
                    0.0
                });
            }

            while samples.len() >= SAMPLES_PER_CHUNK {
                let remainder = samples.split_off(SAMPLES_PER_CHUNK);
                let chunk = std::mem::replace(&mut samples, remainder);

                if sender.send(Ok(chunk)).is_err() {
                    audio_client.stop_stream().ok();
                    return Ok(());
                }
            }
        }
    }

    audio_client
        .stop_stream()
        .context("Could not stop WASAPI loopback capture")?;

    // Send the final partial chunk only if it is long enough for Whisper.
    if samples.len() >= SAMPLE_RATE {
        let _ = sender.send(Ok(samples));
    }

    Ok(())
}

pub fn is_speech(samples: &[f32]) -> bool {
    if samples.is_empty() {
        return false;
    }

    let rms = (samples.iter().map(|sample| sample * sample).sum::<f32>()
        / samples.len() as f32)
        .sqrt();

    rms > 0.006
}
