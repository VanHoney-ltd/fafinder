use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub hidden: bool,
    pub no_ignore: bool,
    pub case_sensitive: bool,
    pub precise: bool,
    pub substr: bool,
    pub max_depth: Option<usize>,
    pub exclude: Vec<String>,
    pub files: bool,
    pub dirs: bool,
    pub quiet: bool,
    pub color: String,
    pub root: Option<PathBuf>,
    #[serde(skip)]
    pub pick: bool,
    #[serde(skip)]
    pub open: bool,
    #[serde(skip)]
    pub terminal: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hidden: false,
            no_ignore: false,
            case_sensitive: false,
            precise: false,
            substr: true,
            max_depth: None,
            exclude: vec![],
            files: false,
            dirs: false,
            quiet: false,
            color: "auto".into(),
            root: None,
            pick: false,
            open: false,
            terminal: false,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let path = dirs::config_dir()
            .map(|p| p.join("fafinder").join("config.toml"))
            .filter(|p| p.exists());
        match path {
            Some(p) => std::fs::read_to_string(p)
                .ok()
                .and_then(|s| toml::from_str(&s).ok())
                .unwrap_or_default(),
            None => Self::default(),
        }
    }

    pub fn from_verb(verb: &str) -> Self {
        let mut cfg = Self::load();
        match verb {
            "scan" => {
                cfg.root = Some(PathBuf::from("."));
                cfg.hidden = false;
                cfg.no_ignore = false;
                cfg.substr = true;
            }
            "look" => {
                cfg.root = dirs::home_dir();
                cfg.hidden = false;
                cfg.no_ignore = false;
                cfg.substr = true;
            }
            "hunt" => {
                cfg.root = Some(PathBuf::from("/"));
                cfg.hidden = true;
                cfg.no_ignore = true;
                cfg.case_sensitive = false;
                cfg.substr = true;
            }
            "dig" => {
                cfg.root = Some(PathBuf::from("."));
                cfg.hidden = true;
                cfg.no_ignore = true;
                cfg.max_depth = Some(8);
                cfg.substr = true;
            }
            "seek" => {
                cfg.root = dirs::home_dir();
                cfg.hidden = true;
                cfg.no_ignore = true;
                cfg.substr = true;
            }
            "peek" => {
                cfg.root = Some(PathBuf::from("."));
                cfg.hidden = false;
                cfg.no_ignore = false;
                cfg.substr = true;
                cfg.pick = true;
            }
            _ => {}
        }
        cfg
    }

    pub fn merge_cli(&mut self, cli: &crate::cli::Cli) {
        if cli.hidden { self.hidden = true; }
        if cli.no_ignore { self.no_ignore = true; }
        if cli.case_sensitive { self.case_sensitive = true; }
        if cli.precise { self.precise = true; }
        if cli.substr { self.substr = true; }
        if cli.files { self.files = true; }
        if cli.dirs { self.dirs = true; }
        if cli.quiet { self.quiet = true; }
        if cli.pick { self.pick = true; }
        if cli.open { self.open = true; }
        if cli.terminal { self.terminal = true; }
        if !cli.color.is_empty() && cli.color != "auto" { self.color = cli.color.clone(); }
        if let Some(d) = cli.max_depth { self.max_depth = Some(d); }
        if !cli.exclude.is_empty() { self.exclude = cli.exclude.clone(); }
        if let Some(ref r) = cli.root { self.root = Some(r.clone()); }
    }
}
