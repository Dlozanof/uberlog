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
    /// Dummy argument for now 
    #[arg(env, short = 'f', long = "file_in", name = "FILE")]
    pub files_in: Vec<PathBuf>,
}
