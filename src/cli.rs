use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "fafinder")]
#[command(version = concat!(env!("CARGO_PKG_VERSION"), " — powered by the NEMESIS ENGINE"))]
#[command(about = "A fast, verb-driven file finder")]
pub struct Cli {
    /// Pattern to search for
    pub pattern: String,

    /// Root directory to search in
    pub root: Option<PathBuf>,

    /// Search hidden files
    #[arg(short = 'H', long)]
    pub hidden: bool,

    /// Do not respect .gitignore
    #[arg(short = 'I', long)]
    pub no_ignore: bool,

    /// Case-sensitive search
    #[arg(short = 's', long)]
    pub case_sensitive: bool,

    /// Exact filename match
    #[arg(short = 'p', long)]
    pub precise: bool,

    /// Substring match (default for most verbs)
    #[arg(short = 'S', long)]
    pub substr: bool,

    /// Maximum search depth
    #[arg(short = 'd', long)]
    pub max_depth: Option<usize>,

    /// Directories to exclude (comma-separated)
    #[arg(short = 'e', long, value_delimiter = ',')]
    pub exclude: Vec<String>,

    /// Show results in interactive picker
    #[arg(short = 'P', long)]
    pub pick: bool,

    /// Open containing directory in file manager after picking
    #[arg(short = 'o', long)]
    pub open: bool,

    /// Spawn terminal in result directory after picking
    #[arg(short = 't', long)]
    pub terminal: bool,

    /// Only files
    #[arg(long)]
    pub files: bool,

    /// Only directories
    #[arg(long)]
    pub dirs: bool,

    /// Suppress NEMESIS header and stats
    #[arg(short = 'q', long)]
    pub quiet: bool,

    /// When to use colors [default: auto] [possible values: auto, always, never]
    #[arg(long, default_value = "auto")]
    pub color: String,
}
