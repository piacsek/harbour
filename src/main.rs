use std::io::{IsTerminal, Read};
use std::process::ExitCode;

use harbour::agent::Agent;
use harbour::agent::codex::hook;
use harbour::changelog::CHANGELOG;
use harbour::config::Config;
use harbour::{handoff, log, state, summary, topics, tui};

const HOOK_INPUT: u64 = 16 * 1024 * 1024;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.iter().map(|arg| arg.to_str()).collect::<Vec<_>>()[..] {
        [Some("--version" | "-V" | "version")] => {
            println!("harbour {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        [Some("--help" | "-h" | "help")] => {
            print!("{}", topics::first_page(styled()));
            ExitCode::SUCCESS
        }
        [Some("help"), Some(word)] => help(word),
        [Some("edit"), Some("--help" | "-h")] => help("editor"),
        [Some("changelog")] => {
            print!("{CHANGELOG}");
            ExitCode::SUCCESS
        }
        [Some("status")] => {
            print_status();
            ExitCode::SUCCESS
        }
        [Some("codex-hook"), ..] => {
            codex_hook();
            ExitCode::SUCCESS
        }
        [Some("log")] => print_log(),
        [Some("config")] => print_config(),
        [Some("edit"), Some("--"), file] if file != Some("") => edit(&args[2]),
        [Some("edit"), file] if !matches!(file, Some("--" | "")) => edit(&args[1]),
        [] if on_a_terminal() => match Config::from_env() {
            Ok(config) => shown(tui::run(config)),
            Err(refusal) => refused(&refusal),
        },
        [Some("--demo")] if on_a_terminal() => shown(tui::demo()),
        _ => {
            eprint!("{}", topics::USAGE);
            ExitCode::FAILURE
        }
    }
}

fn help(word: &str) -> ExitCode {
    match topics::answer(word, styled()) {
        Ok(shown) => {
            print!("{shown}");
            ExitCode::SUCCESS
        }
        Err(refusal) => {
            eprint!("{refusal}");
            ExitCode::FAILURE
        }
    }
}

fn styled() -> bool {
    std::io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
}

fn print_status() {
    let Some(dir) = summary::directory_from_env() else {
        return;
    };
    let line = state::status_line(summary::total(&dir));
    if !line.is_empty() {
        println!("{line}");
    }
}

fn codex_hook() {
    let mut stdin = std::io::stdin().lock();
    let mut input = Vec::new();
    let read = (&mut stdin).take(HOOK_INPUT).read_to_end(&mut input);
    let drained = std::io::copy(&mut stdin, &mut std::io::sink());
    if read.is_err() || drained.is_err() {
        return;
    }
    if let Some(dir) = summary::directory_from_env() {
        let statuses = hook::statuses(&dir);
        hook::record(&statuses, &input);
        if let Ok(card) = std::env::var(hook::CARD) {
            hook::record_card(&statuses, &card, &input);
        }
    }
}

fn print_config() -> ExitCode {
    match Config::from_env() {
        Ok(config) => {
            for line in config.report().lines() {
                println!("{}", escaped(line));
            }
            if tui::on_path(&config)
                .iter()
                .any(|(agent, _)| *agent == Agent::Codex)
            {
                print_codex_hook(&config);
            }
            ExitCode::SUCCESS
        }
        Err(refusal) => refused(&refusal),
    }
}

fn print_codex_hook(config: &Config) {
    let Some(file) = hook::config_from_env() else {
        println!("{}", escaped(hook::RELATIVE_HOME));
        return;
    };
    match hook::version_known(&config.command_for(Agent::Codex)) {
        None => println!("{}", escaped(hook::VERSION_UNKNOWN)),
        Some(false) => println!("{}", escaped(hook::NOT_SUPPORTED)),
        Some(true) => {
            if let Err(failure) = hook::check(&file) {
                println!("{}", escaped(&hook::not_installed(&failure)));
            }
        }
    }
}

fn refused(refusal: &harbour::config::Refusal) -> ExitCode {
    eprintln!("harbour: {}", escaped(&refusal.to_string()));
    ExitCode::FAILURE
}

fn print_log() -> ExitCode {
    match log::directory_from_env().and_then(|dir| log::newest(&dir)) {
        Some(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        None => ExitCode::FAILURE,
    }
}

fn edit(file: &std::ffi::OsStr) -> ExitCode {
    match handoff::edit(file) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("harbour: {}", escaped(failure.message()));
            ExitCode::from(failure.status())
        }
    }
}

fn escaped(message: &str) -> String {
    message
        .chars()
        .map(|character| match character {
            control if control.is_control() => control.escape_default().to_string(),
            plain => plain.to_string(),
        })
        .collect()
}

fn on_a_terminal() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

fn shown(result: std::io::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("harbour: {err}");
            ExitCode::FAILURE
        }
    }
}
