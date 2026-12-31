use anyhow::Result;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

pub struct TranscriptWriter {
    text_file: std::fs::File,
    srt_file: std::fs::File,
    next_index: u64,
}

impl TranscriptWriter {
    pub fn new(data_dir: &Path) -> Result<Self> {
        let export_dir = data_dir.join("captions");
        fs::create_dir_all(&export_dir)?;

        let text_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(export_dir.join("captions.txt"))?;
        let srt_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(export_dir.join("captions.srt"))?;

        Ok(Self {
            text_file,
            srt_file,
            next_index: 1,
        })
    }

    pub fn append(&mut self, start_ms: u64, end_ms: u64, source: &str, translated: &str) -> Result<()> {
        writeln!(self.text_file, "EN: {source}")?;
        writeln!(self.text_file, "FA: {translated}\n")?;

        writeln!(self.srt_file, "{}", self.next_index)?;
        writeln!(
            self.srt_file,
            "{} --> {}",
            format_srt_time(start_ms),
            format_srt_time(end_ms)
        )?;
        writeln!(self.srt_file, "{translated}\n")?;

        self.text_file.flush()?;
        self.srt_file.flush()?;
        self.next_index += 1;
        Ok(())
    }
}

fn format_srt_time(milliseconds: u64) -> String {
    let hours = milliseconds / 3_600_000;
    let minutes = (milliseconds / 60_000) % 60;
    let seconds = (milliseconds / 1_000) % 60;
    let millis = milliseconds % 1_000;
    format!("{hours:02}:{minutes:02}:{seconds:02},{millis:03}")
}
