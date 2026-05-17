use std::{fs::OpenOptions, path::Path};

use tracing_subscriber::{Registry, fmt, filter::EnvFilter, prelude::*};

/// Initializes the global tracing subscriber, writing log output to `out_path`.
///
/// The log level is controlled by the `RUST_LOG` environment variable.
/// If the variable is absent or invalid, the level defaults to `info`.
pub fn setup_logging(out_path: impl AsRef<Path>) {
    let log_file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(out_path)
        .expect("Failed to open log file");

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    Registry::default()
        .with(fmt::layer().with_writer(log_file).with_ansi(false))
        .with(env_filter)
        .init();
}
