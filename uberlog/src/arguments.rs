use clap::Parser;
use std::path::PathBuf;

// Shamelessly copied from `Binsider` -> https://github.com/orhun/binsider

/// Argument parser powered by [`clap`].
#[derive(Clone, Debug, Default, Parser)]
#[clap(
    version,
    author = clap::crate_authors!("\n"),
    about,
    rename_all_env = "screaming-snake",
    help_template = "\
{before-help}{name} {version}
{author-with-newline}{about-with-newline}
{usage-heading}
  {usage}

{all-args}{after-help}
",
)]
pub struct Args {
    /// Input file(s) to tail. Can be specified multiple times for multiple sources.
    #[arg(env, short = 'i', long = "in-file", name = "IN_FILE")]
    pub in_files: Vec<PathBuf>,
    /// Output file(s) to stream logs into. Can be specified multiple times for multiple sinks.
    #[arg(env, short = 'o', long = "out-file", name = "OUT_FILE")]
    pub out_files: Vec<PathBuf>,
    /// Input UARTs. Can be specified multiple times. Specified as `/dev/ttyACM3,115200,8N1`
    #[arg(env, short = 'u', long = "in-uart", name = "IN_UART")]
    pub in_uarts: Vec<String>,
}
