use std::path::Path;
use std::process::Command;

pub fn open_dir(dir: &Path) {
    if let Ok(fm) = std::env::var("FILEMANAGER") {
        let _ = Command::new(&fm).arg(dir).spawn();
        return;
    }

    let _ = Command::new("xdg-open").arg(dir).spawn();
}

pub fn terminal_in_dir(dir: &Path) {
    if let Ok(term) = std::env::var("TERMINAL") {
        let _ = spawn_term(&term, dir);
        return;
    }

    for term in &["alacritty", "kitty", "wezterm", "gnome-terminal", "konsole", "xfce4-terminal", "xterm"] {
        if spawn_term(term, dir).is_ok() {
            return;
        }
    }
}

fn spawn_term(term: &str, dir: &Path) -> Result<(), ()> {
    let mut cmd = match term {
        "gnome-terminal" => {
            let mut c = Command::new(term);
            c.arg("--wait").arg("--").arg("bash").arg("-c").arg(format!(
                "cd '{}' && exec bash",
                dir.to_string_lossy()
            ));
            c
        }
        "konsole" => {
            let mut c = Command::new(term);
            c.arg("--workdir").arg(dir);
            c
        }
        "xfce4-terminal" => {
            let mut c = Command::new(term);
            c.arg("--working-directory").arg(dir);
            c
        }
        _ => {
            let mut c = Command::new(term);
            c.arg("-d").arg(dir);
            c
        }
    };
    cmd.spawn().map(|_| ()).map_err(|_| ())
}
