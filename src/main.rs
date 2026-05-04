mod cli;
mod color;
mod config;
mod interactive;
mod search;
mod spawn;

use clap::Parser;
use std::path::Path;

fn main() {
    let invocation = std::env::args()
        .next()
        .and_then(|s| Path::new(&s).file_stem().map(|f| f.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "fafinder".into());

    let is_verb = matches!(invocation.as_str(), "scan" | "look" | "hunt" | "dig" | "seek" | "peek");

    if is_verb {
        run_verb(&invocation);
    } else {
        run_fafinder();
    }
}

fn run_verb(verb: &str) {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("[NEMESIS] {} needs a target", verb);
        std::process::exit(1);
    }

    let mut cfg = config::Config::from_verb(verb);
    let pattern = args[0].clone();

    let rest: Vec<String> = args.into_iter().skip(1).collect();
    if !rest.is_empty() {
        let mut fake = vec!["fafinder".into(), pattern.clone()];
        fake.extend(rest);
        if let Ok(cli) = cli::Cli::try_parse_from(&fake) {
            cfg.merge_cli(&cli);
        }
    }

    execute(cfg, &pattern);
}

fn run_fafinder() {
    let cli = cli::Cli::parse();
    let mut cfg = config::Config::load();
    cfg.merge_cli(&cli);
    execute(cfg, &cli.pattern);
}

fn execute(cfg: config::Config, pattern: &str) {
    let ctx = color::ColorCtx::new(Some(&cfg.color));

    if !cfg.quiet {
        eprintln!("{}", color::header(&ctx, pattern));
    }

    let (hits, scanned, found) = search::run(&cfg, pattern);

    if cfg.pick {
        if let Some(chosen) = interactive::pick(&hits, cfg.open, cfg.terminal) {
            println!("{}", chosen);
        }
        if !cfg.quiet {
            eprintln!("{}", color::stats(&ctx, scanned, found));
        }
        return;
    }

    for hit in &hits {
        println!("{}", color::hit(&ctx, &hit.path, pattern, !cfg.case_sensitive));
    }

    if !cfg.quiet {
        eprintln!("{}", color::stats(&ctx, scanned, found));
    }
}
