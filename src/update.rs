pub fn newer(running: &str, latest: &str) -> Option<String> {
    let running = parsed(running)?;
    let latest = parsed(latest)?;
    (latest > running).then(|| format!("{}.{}.{}", latest[0], latest[1], latest[2]))
}

fn parsed(version: &str) -> Option<[u64; 3]> {
    let version = version.strip_prefix('v').unwrap_or(version);
    let parts: Vec<u64> = version
        .split('.')
        .map(|part| {
            part.bytes()
                .all(|byte| byte.is_ascii_digit())
                .then(|| part.parse().ok())
                .flatten()
        })
        .collect::<Option<_>>()?;
    parts.try_into().ok()
}
