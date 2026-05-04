use std::io::IsTerminal;

pub struct ColorCtx {
    pub enabled: bool,
}

impl ColorCtx {
    pub fn new(preferred: Option<&str>) -> Self {
        let enabled = match preferred {
            Some("always") => true,
            Some("never") => false,
            _ => std::io::stdout().is_terminal(),
        };
        Self { enabled }
    }
}

const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const UNDERLINE: &str = "\x1b[4m";
const RESET: &str = "\x1b[0m";
const BRIGHT_GREEN: &str = "\x1b[38;5;82m";
const ORANGE: &str = "\x1b[38;5;208m";
const WHITE: &str = "\x1b[37m";

fn paint(s: &str, codes: &str) -> String {
    format!("{}{}{}", codes, s, RESET)
}

pub fn header(ctx: &ColorCtx, pattern: &str) -> String {
    if !ctx.enabled {
        return format!("[NEMESIS ENGINE] acquiring target: '{}'", pattern);
    }
    format!(
        "{} acquiring target: {}",
        paint("[NEMESIS ENGINE]", &format!("{}{}", BOLD, ORANGE)),
        paint(&format!("'{}'", pattern), &format!("{}{}", BRIGHT_GREEN, BOLD))
    )
}

pub fn stats(ctx: &ColorCtx, scanned: u64, found: u64) -> String {
    if !ctx.enabled {
        return format!(
            "[NEMESIS] scanned {} entries, found {} matches",
            scanned, found
        );
    }
    format!(
        "{} scanned {} entries, found {}",
        paint("[NEMESIS]", &format!("{}{}", BOLD, ORANGE)),
        paint(&scanned.to_string(), DIM),
        paint(&format!("{} matches", found), &format!("{}{}", BOLD, BRIGHT_GREEN))
    )
}

pub fn hit(ctx: &ColorCtx, path: &str, pattern: &str, ignore_case: bool) -> String {
    if !ctx.enabled {
        return path.to_string();
    }

    let p = std::path::Path::new(path);
    let name = p.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
    let parent = p.parent().map(|d| d.to_string_lossy()).unwrap_or_default();

    let name_colored = colorize_match(&name, pattern, ignore_case);

    if parent.is_empty() {
        name_colored
    } else {
        format!("{}/{}", paint(&parent, DIM), name_colored)
    }
}

fn colorize_match(name: &str, pattern: &str, ignore_case: bool) -> String {
    if pattern.is_empty() {
        return paint(name, &format!("{}{}", BOLD, WHITE));
    }

    let pat_bytes = if ignore_case {
        pattern.to_lowercase().into_bytes()
    } else {
        pattern.as_bytes().to_vec()
    };

    let name_bytes = name.as_bytes();
    let mut out = String::new();
    let mut i = 0usize;

    while i < name_bytes.len() {
        let hay = if ignore_case {
            name_bytes[i..].iter().map(|b| b.to_ascii_lowercase()).collect::<Vec<u8>>()
        } else {
            name_bytes[i..].to_vec()
        };

        if let Some(pos) = find_subseq(&hay, &pat_bytes) {
            let start = i + pos;
            let end = (start + pat_bytes.len()).min(name_bytes.len());

            if start > i {
                out.push_str(&paint(
                    &String::from_utf8_lossy(&name_bytes[i..start]),
                    &format!("{}{}", BOLD, WHITE),
                ));
            }
            out.push_str(&paint(
                &String::from_utf8_lossy(&name_bytes[start..end]),
                &format!("{}{}{}", BOLD, ORANGE, UNDERLINE),
            ));
            i = end;
        } else {
            out.push_str(&paint(
                &String::from_utf8_lossy(&name_bytes[i..]),
                &format!("{}{}", BOLD, WHITE),
            ));
            break;
        }
    }

    out
}

fn find_subseq(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}
