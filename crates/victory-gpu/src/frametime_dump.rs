//! Optional one-second frame samples, written outside the repository.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();
static FILE: OnceLock<Mutex<Option<File>>> = OnceLock::new();

/// Record the one-second meter sample when `VICTORY_FRAMETIME_DUMP=1`.
pub(crate) fn record(fps: f64, frame_ms: f64, draws: f64) {
    if std::env::var_os("VICTORY_FRAMETIME_DUMP").as_deref() != Some(std::ffi::OsStr::new("1")) {
        return;
    }
    let file = FILE.get_or_init(|| {
        let path = std::env::var_os("VICTORY_FRAMETIME_DUMP_PATH")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join("RbitPort").join("frametime.csv"));
        let opened = (|| {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut file = OpenOptions::new().create(true).truncate(true).write(true).open(&path)?;
            writeln!(file, "elapsed_s,fps,frame_ms,draws")?;
            tracing::info!(path = %path.display(), "frame-time CSV enabled");
            Ok::<_, std::io::Error>(file)
        })()
        .map_err(|error| tracing::warn!(path = %path.display(), %error, "could not create frame-time CSV"))
        .ok();
        Mutex::new(opened)
    });
    let mut output = file.lock().unwrap_or_else(|e| e.into_inner());
    let Some(file) = output.as_mut() else { return };
    let elapsed = START.get_or_init(Instant::now).elapsed().as_secs_f64();
    if let Err(error) = writeln!(file, "{elapsed:.3},{fps:.3},{frame_ms:.3},{draws:.1}") {
        tracing::warn!(%error, "could not append frame-time CSV sample");
        *output = None;
    }
}
