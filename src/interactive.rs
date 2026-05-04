use dialoguer::{theme::ColorfulTheme, FuzzySelect};
use std::path::Path;

use crate::search::Hit;
use crate::spawn;

pub fn pick(hits: &[Hit], open: bool, terminal: bool) -> Option<String> {
    if hits.is_empty() {
        eprintln!("[NEMESIS] nothing to pick");
        return None;
    }

    let items: Vec<String> = hits
        .iter()
        .map(|h| {
            let icon = if h.is_dir { "📁" } else { "📄" };
            format!("{} {}", icon, h.path)
        })
        .collect();

    let idx = FuzzySelect::with_theme(&ColorfulTheme::default())
        .with_prompt("NEMESIS TARGET")
        .items(&items)
        .interact_opt()
        .ok()
        .flatten()?;

    let selected = &hits[idx];

    if open {
        let parent = Path::new(&selected.path).parent().unwrap_or(Path::new("."));
        spawn::open_dir(parent);
        return Some(selected.path.clone());
    }

    if terminal {
        let parent = Path::new(&selected.path).parent().unwrap_or(Path::new("."));
        spawn::terminal_in_dir(parent);
        return Some(selected.path.clone());
    }

    Some(selected.path.clone())
}
