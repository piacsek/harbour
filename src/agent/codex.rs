const TAKES_A_VALUE: [&str; 20] = [
    "-c",
    "--config",
    "--enable",
    "--disable",
    "--remote",
    "--remote-auth-token-env",
    "-i",
    "--image",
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
    let mut resumed: Vec<String> = command.iter().take(1).cloned().collect();
    let mut words = command.iter().skip(1);
    while let Some(word) = words.next() {
        if !word.starts_with('-') {
            break;
        }
        resumed.push(word.clone());
        if TAKES_A_VALUE.contains(&word.as_str())
            && let Some(value) = words.next()
        {
            resumed.push(value.clone());
        }
    }
    resumed.extend(["resume".to_string(), session_id.to_string()]);
    resumed
}
