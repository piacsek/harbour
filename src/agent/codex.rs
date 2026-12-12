use std::path::Path;

pub mod hook;

const IMAGES: [&str; 2] = ["-i", "--image"];

const TAKES_A_VALUE: [&str; 18] = [
    "-c",
    "--config",
    "--enable",
    "--disable",
    "--remote",
    "--remote-auth-token-env",
    "-m",
    "--model",
    "--local-provider",
    "-p",
    "--profile",
    "-s",
    "--sandbox",
    "-C",
    "--cd",
    "--add-dir",
    "-a",
    "--ask-for-approval",
];

pub fn resume(command: &[String], session_id: &str) -> Vec<String> {
    let program = program(command);
    let mut resumed = match program {
        None => command.to_vec(),
        Some(at) => {
            let mut kept = command[..=at].to_vec();
            kept.extend(options(&command[at + 1..]));
            kept
        }
    };
    resumed.extend(["resume".to_string(), session_id.to_string()]);
    resumed
}

pub(crate) fn program(command: &[String]) -> Option<usize> {
    command.iter().position(|word| {
        !word.contains('=') && Path::new(word).file_name() == Some("codex".as_ref())
    })
}

fn options(words: &[String]) -> Vec<String> {
    let mut kept = Vec::new();
    let mut words = words.iter().peekable();
    while let Some(word) = words.next() {
        if !word.starts_with('-') || word == "--" {
            break;
        }
        let flag = word.split_once('=').map_or(word.as_str(), |(flag, _)| flag);
        if IMAGES.contains(&flag) {
            if flag == word {
                while words.next_if(|value| !value.starts_with('-')).is_some() {}
            }
            continue;
        }
        kept.push(word.clone());
        if TAKES_A_VALUE.contains(&word.as_str())
            && let Some(value) = words.next()
        {
            kept.push(value.clone());
        }
    }
    kept
}
