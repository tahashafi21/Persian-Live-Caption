use anyhow::{Context, Result, bail};
use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::json;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

const OLLAMA_BASE_URL: &str = "http://127.0.0.1:11434";
const TRANSLATION_MODEL: &str = "qwen2.5:1.5b";

pub struct Translator {
    client: Client,
    // Keep a server started by this app alive while captions are running.
    server_child: Option<Child>,
}

#[derive(Deserialize)]
struct TagsResponse {
    models: Vec<ModelTag>,
}

#[derive(Deserialize)]
struct ModelTag {
    name: String,
}

#[derive(Deserialize)]
struct GenerateResponse {
    response: String,
}

impl Translator {
    pub fn prepare<F>(stop: &Arc<AtomicBool>, status: F) -> Result<Self>
    where
        F: Fn(&str),
    {
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(120))
            .build()?;

        let mut server_child = None;

        if !server_is_ready(&client) {
            status("در حال راه‌اندازی موتور ترجمه‌ی محلی...");
            let mut command = ollama_command();
            command
                .arg("serve")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());

            let mut child = command.spawn().with_context(|| {
                "Ollama نصب نیست یا در PATH ویندوز پیدا نشد. ابتدا Ollama را از https://ollama.com/download/windows نصب کنید و دوباره تلاش کنید."
            })?;

            let mut ready = false;
            for _ in 0..60 {
                if stop.load(Ordering::Relaxed) {
                    let _ = child.kill();
                    bail!("راه‌اندازی موتور ترجمه متوقف شد.");
                }

                if server_is_ready(&client) {
                    ready = true;
                    break;
                }

                if let Some(exit) = child.try_wait()? {
                    if !exit.success() && server_is_ready(&client) {
                        ready = true;
                    }
                    break;
                }

                thread::sleep(Duration::from_millis(350));
            }

            if !ready {
                let _ = child.kill();
                bail!("موتور Ollama روی نشانی محلی 127.0.0.1:11434 راه‌اندازی نشد.");
            }

            server_child = Some(child);
        }

        if !model_is_installed(&client)? {
            status("بار اول است: در حال دریافت مدل ترجمه‌ی Qwen 1.5B (حدود ۱ گیگابایت)...");
            let mut command = ollama_command();
            command
                .args(["pull", TRANSLATION_MODEL])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());

            let mut pull = command
                .spawn()
                .context("Could not start the local Qwen model download")?;

            loop {
                if stop.load(Ordering::Relaxed) {
                    let _ = pull.kill();
                    bail!("دریافت مدل ترجمه متوقف شد. دفعه‌ی بعد می‌توانی دوباره تلاش کنی.");
                }

                if let Some(exit) = pull.try_wait()? {
                    if !exit.success() {
                        bail!("دریافت مدل Qwen ناموفق بود. اتصال اینترنت و فضای دیسک را بررسی کن.");
                    }
                    break;
                }

                thread::sleep(Duration::from_millis(500));
            }

            if !model_is_installed(&client)? {
                bail!("مدل ترجمه پس از دانلود در Ollama پیدا نشد.");
            }
        }

        Ok(Self {
            client,
            server_child,
        })
    }

    pub fn translate(&self, english: &str) -> Result<String> {
        let system = "You are a professional English-to-Persian (Farsi) subtitle translator. Translate only the supplied English speech into natural, concise, conversational Persian. Preserve the exact meaning, names, numbers, and technical terms. Use standard Persian script and punctuation. Output only the Persian translation. Do not add explanations, quotes, labels, or transliteration.";

        let response: GenerateResponse = self
            .client
            .post(format!("{OLLAMA_BASE_URL}/api/generate"))
            .json(&json!({
                "model": TRANSLATION_MODEL,
                "system": system,
                "prompt": english,
                "stream": false,
                "options": {
                    "temperature": 0.1,
                    "num_predict": 180,
                    "num_ctx": 1024
                }
            }))
            .send()
            .context("Could not reach the local Ollama translation model")?
            .error_for_status()
            .context("The local translation model returned an error")?
            .json()
            .context("Could not decode the local translation response")?;

        let translated = response.response.trim().to_owned();
        if translated.is_empty() {
            bail!("The local translation model returned an empty result.");
        }

        Ok(translated)
    }
}

impl Drop for Translator {
    fn drop(&mut self) {
        if let Some(child) = self.server_child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn server_is_ready(client: &Client) -> bool {
    client
        .get(format!("{OLLAMA_BASE_URL}/api/tags"))
        .timeout(Duration::from_secs(2))
        .send()
        .map(|response| response.status().is_success())
        .unwrap_or(false)
}

fn model_is_installed(client: &Client) -> Result<bool> {
    let response: TagsResponse = client
        .get(format!("{OLLAMA_BASE_URL}/api/tags"))
        .send()
        .context("Could not list local Ollama models")?
        .error_for_status()?
        .json()
        .context("Could not read the local Ollama model list")?;

    Ok(response
        .models
        .iter()
        .any(|model| model.name == TRANSLATION_MODEL))
}

fn ollama_command() -> Command {
    let mut command = Command::new("ollama");

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    command
}
