use ignore::WalkBuilder;
use memchr::memmem;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use crate::config::Config;

pub struct Hit {
    pub path: String,
    pub is_dir: bool,
}

pub fn run(config: &Config, pattern: &str) -> (Vec<Hit>, u64, u64) {
    let root = config.root.clone().unwrap_or_else(|| Path::new(".").to_path_buf());
    let target = if config.case_sensitive {
        pattern.as_bytes().to_vec()
    } else {
        pattern.to_lowercase().into_bytes()
    };

    let scanned = Arc::new(AtomicU64::new(0));
    let found = Arc::new(AtomicU64::new(0));
    let mut hits = Vec::new();

    let mut builder = WalkBuilder::new(&root);
    builder.hidden(!config.hidden);
    builder.git_ignore(!config.no_ignore);
    builder.git_global(!config.no_ignore);
    builder.git_exclude(!config.no_ignore);
    builder.ignore(!config.no_ignore);
    builder.follow_links(false);

    if let Some(depth) = config.max_depth {
        builder.max_depth(Some(depth));
    }

    for ex in &config.exclude {
        builder.add_custom_ignore_filename(ex);
    }

    let walker = builder.build();
    for entry in walker {
        let Ok(ent) = entry else { continue };
        scanned.fetch_add(1, Ordering::Relaxed);

        let is_dir = ent.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if config.files && is_dir { continue; }
        if config.dirs && !is_dir { continue; }

        let name = ent.file_name();
        let name_bytes = name.as_encoded_bytes();
        let matched = if config.precise {
            if config.case_sensitive {
                name_bytes == target.as_slice()
            } else {
                name_bytes.len() == target.len() &&
                name_bytes.iter().zip(target.iter()).all(|(a, b)| {
                    a.to_ascii_lowercase() == *b
                })
            }
        } else if config.substr {
            if config.case_sensitive {
                memmem::find(name_bytes, &target).is_some()
            } else {
                let lower: Vec<u8> = name_bytes.iter().map(|b| b.to_ascii_lowercase()).collect();
                memmem::find(&lower, &target).is_some()
            }
        } else {
            let stem = stem_of(name_bytes);
            if config.case_sensitive {
                stem == target.as_slice()
            } else {
                stem.iter().map(|b| b.to_ascii_lowercase()).eq(target.iter().copied())
            }
        };

        if matched {
            found.fetch_add(1, Ordering::Relaxed);
            hits.push(Hit {
                path: ent.path().to_string_lossy().into_owned(),
                is_dir,
            });
        }
    }

    let s = scanned.load(Ordering::Relaxed);
    let f = found.load(Ordering::Relaxed);
    (hits, s, f)
}

fn stem_of(bytes: &[u8]) -> &[u8] {
    if let Some(pos) = bytes.iter().rposition(|&b| b == b'.') {
        if pos > 0 { return &bytes[..pos]; }
    }
    bytes
}
