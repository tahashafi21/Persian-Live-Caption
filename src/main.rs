#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod pipeline;

slint::include_modules!();

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn main() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
    let stop = Arc::new(AtomicBool::new(false));
    let running = Arc::new(AtomicBool::new(false));

    window.on_start_stop_requested({
        let stop = Arc::clone(&stop);
        let running = Arc::clone(&running);
        let weak = window.as_weak();

        move || {
            if running.load(Ordering::Relaxed) {
                stop.store(true, Ordering::Relaxed);
                if let Some(window) = weak.upgrade() {
                    window.set_status_label("در حال توقف...".into());
                }
                return;
            }

            if running
                .compare_exchange(false, true, Ordering::Relaxed, Ordering::Relaxed)
                .is_err()
            {
                return;
            }

            stop.store(false, Ordering::Relaxed);
            if let Some(window) = weak.upgrade() {
                window.set_running(true);
                window.set_status_label("در حال آماده‌سازی مدل‌ها...".into());
            }

            if let Err(error) =
                pipeline::start(Arc::clone(&stop), Arc::clone(&running), weak.clone())
            {
                stop.store(true, Ordering::Relaxed);
                running.store(false, Ordering::Relaxed);
                if let Some(window) = weak.upgrade() {
                    window.set_running(false);
                    window.set_status_label(format!("خطا: {error:#}").into());
                }
            }
        }
    });

    window.window().on_close_requested({
        let stop = Arc::clone(&stop);
        move || {
            stop.store(true, Ordering::Relaxed);
            slint::CloseRequestResponse::HideWindow
        }
    });

    window.run()
}
