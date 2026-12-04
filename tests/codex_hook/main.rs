use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use harbour::agent::codex::hook;

mod statuses;

const CODEX_SH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/codex-sh/codex");
#[path = "../support/timing.rs"]
mod timing;

#[test]
fn a_missing_file_gets_harbours_hook_for_a_permission_request() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");

    hook::install(&config).unwrap();

    let table = parsed(&config);
    let entry = &table["hooks"]["PermissionRequest"][0]["hooks"][0];
    assert_eq!(entry["type"].as_str(), Some("command"));
    assert_eq!(
        entry["command"].as_str(),
        Some("harbour codex-hook >/dev/null 2>&1 || cat >/dev/null")
    );
}

#[test]
fn every_event_harbour_reads_gets_the_hook() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");

    hook::install(&config).unwrap();

    let table = parsed(&config);
    assert_eq!(command_of(&table, "PermissionRequest"), Some(hook::COMMAND));
    assert_eq!(command_of(&table, "PostToolUse"), Some(hook::COMMAND));
    assert_eq!(command_of(&table, "Stop"), Some(hook::COMMAND));
    assert_eq!(command_of(&table, "Interrupt"), Some(hook::COMMAND));
}

#[test]
fn a_missing_codex_home_is_made() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("acme-codex/config.toml");

    hook::install(&config).unwrap();

    assert_eq!(command_of(&parsed(&config), "Stop"), Some(hook::COMMAND));
}

#[test]
fn the_users_comments_and_order_stay_as_they_were() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    let original = "# acme settings\nmodel = \"acme-1\" # the fast one\n\n[profiles.acme]\nsandbox = \"read-only\"\n";
    fs::write(&config, original).unwrap();

    hook::install(&config).unwrap();

    let written = fs::read_to_string(&config).unwrap();
    assert!(written.starts_with(original), "{written}");
    assert!(written.contains(hook::COMMAND), "{written}");
}

#[test]
fn the_users_own_hooks_stay_beside_harbours() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    fs::write(
        &config,
        "[[hooks.Stop]]\n[[hooks.Stop.hooks]]\ntype = \"command\"\ncommand = \"acme-notify\"\n",
    )
    .unwrap();

    hook::install(&config).unwrap();

    let table = parsed(&config);
    let groups = table["hooks"]["Stop"].as_array().unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(
        groups[0]["hooks"][0]["command"].as_str(),
        Some("acme-notify")
    );
    assert_eq!(
        groups[1]["hooks"][0]["command"].as_str(),
        Some(hook::COMMAND)
    );
}

#[test]
fn hooks_written_inline_get_harbours_inline_too() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    fs::write(
        &config,
        "hooks = { Stop = [{ hooks = [{ type = \"command\", command = \"acme-notify\" }] }] }\n",
    )
    .unwrap();

    hook::install(&config).unwrap();

    let table = parsed(&config);
    assert_eq!(
        table["hooks"]["Stop"][0]["hooks"][0]["command"].as_str(),
        Some("acme-notify")
    );
    assert_eq!(command_of(&table, "Stop"), Some(hook::COMMAND));
    assert_eq!(command_of(&table, "PermissionRequest"), Some(hook::COMMAND));
}

#[test]
fn an_installed_hook_leaves_the_file_untouched() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    hook::install(&config).unwrap();
    let before = fs::metadata(&config).unwrap();
    let text = fs::read_to_string(&config).unwrap();

    hook::install(&config).unwrap();

    assert_eq!(fs::metadata(&config).unwrap().ino(), before.ino());
    assert_eq!(fs::read_to_string(&config).unwrap(), text);
}

#[test]
fn a_removed_hook_is_installed_again() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    hook::install(&config).unwrap();
    fs::write(&config, "model = \"acme-1\"\n").unwrap();

    hook::install(&config).unwrap();

    let table = parsed(&config);
    assert_eq!(table["model"].as_str(), Some("acme-1"));
    assert_eq!(command_of(&table, "PermissionRequest"), Some(hook::COMMAND));
}

#[test]
fn the_files_permissions_are_kept() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    fs::write(&config, "model = \"acme-1\"\n").unwrap();
    fs::set_permissions(&config, fs::Permissions::from_mode(0o640)).unwrap();

    hook::install(&config).unwrap();

    assert_eq!(mode(&config), 0o640);
}

#[test]
fn a_new_file_is_readable_by_its_owner_only() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");

    hook::install(&config).unwrap();

    assert_eq!(mode(&config), 0o600);
}

#[test]
fn a_symlinked_file_stays_a_symlink_and_its_target_gets_the_hook() {
    let home = tempfile::tempdir().unwrap();
    let dotfiles = home.path().join("dotfiles");
    fs::create_dir(&dotfiles).unwrap();
    let target = dotfiles.join("codex.toml");
    fs::write(&target, "model = \"acme-1\"\n").unwrap();
    let config = home.path().join("config.toml");
    symlink(&target, &config).unwrap();

    hook::install(&config).unwrap();

    assert!(fs::symlink_metadata(&config).unwrap().is_symlink());
    assert_eq!(command_of(&parsed(&target), "Stop"), Some(hook::COMMAND));
}

#[test]
fn a_file_that_does_not_parse_is_refused_and_left_alone() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    fs::write(&config, "model = \n").unwrap();

    let failure = hook::install(&config).unwrap_err();

    assert!(
        failure.starts_with(&format!("{}: ", config.display())),
        "{failure}"
    );
    assert!(!failure.contains('\n'), "{failure}");
    assert_eq!(fs::read_to_string(&config).unwrap(), "model = \n");
}

#[test]
fn a_file_that_cannot_be_read_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    fs::create_dir(&config).unwrap();

    let failure = hook::install(&config).unwrap_err();

    assert!(
        failure.starts_with(&format!("{}: ", config.display())),
        "{failure}"
    );
}

#[test]
fn hooks_that_are_not_a_table_are_refused() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    fs::write(&config, "hooks = 1\n").unwrap();

    let failure = hook::install(&config).unwrap_err();

    assert_eq!(
        failure,
        format!("{}: hooks is not a table", config.display())
    );
}

#[test]
fn an_event_that_is_not_a_list_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    fs::write(&config, "[hooks]\nStop = \"acme\"\n").unwrap();

    let failure = hook::install(&config).unwrap_err();

    assert_eq!(
        failure,
        format!("{}: hooks.Stop is not a list", config.display())
    );
}

#[test]
fn a_folder_it_cannot_write_is_refused_and_the_file_left_whole() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("codex");
    fs::create_dir(&folder).unwrap();
    let config = folder.join("config.toml");
    fs::write(&config, "model = \"acme-1\"\n").unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();

    let failure = hook::install(&config);

    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        failure,
        Err(format!(
            "{}: Permission denied (os error 13)",
            config.display()
        ))
    );
    assert_eq!(fs::read_to_string(&config).unwrap(), "model = \"acme-1\"\n");
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
}

#[test]
fn the_hook_runs_through_a_shell_and_says_nothing_without_harbour() {
    let empty = tempfile::tempdir().unwrap();

    let output = hook_command_on(empty.path());

    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

#[test]
fn the_hook_says_nothing_with_a_harbour_that_does_not_know_it() {
    let old = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/old-harbour");

    let output = hook_command_on(&old);

    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

#[test]
fn a_file_changed_while_harbour_writes_is_read_again_and_kept() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    fs::write(&config, "model = \"acme-1\"\n").unwrap();
    let mut changes = 0;

    hook::install_with(&config, |target| {
        if changes == 0 {
            fs::write(target, "model = \"acme-2\"\n").unwrap();
        }
        changes += 1;
    })
    .unwrap();

    let table = parsed(&config);
    assert_eq!(table["model"].as_str(), Some("acme-2"));
    assert_eq!(command_of(&table, "Stop"), Some(hook::COMMAND));
}

#[test]
fn a_file_that_keeps_changing_while_harbour_writes_is_left_to_its_writer() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    fs::write(&config, "model = \"acme-1\"\n").unwrap();
    let mut changes = 0;

    let failure = hook::install_with(&config, |target| {
        changes += 1;
        fs::write(target, format!("model = \"acme-{}\"\n", changes + 1)).unwrap();
    })
    .unwrap_err();

    assert_eq!(
        failure,
        format!("{}: changed while harbour wrote it", config.display())
    );
    assert_eq!(fs::read_to_string(&config).unwrap(), "model = \"acme-3\"\n");
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 1);
}

#[test]
fn a_dangling_symlink_stays_a_symlink_and_its_target_is_made() {
    let home = tempfile::tempdir().unwrap();
    let dotfiles = home.path().join("dotfiles");
    fs::create_dir(&dotfiles).unwrap();
    let target = dotfiles.join("codex.toml");
    let config = home.path().join("config.toml");
    symlink("dotfiles/codex.toml", &config).unwrap();

    hook::install(&config).unwrap();

    assert!(fs::symlink_metadata(&config).unwrap().is_symlink());
    assert_eq!(command_of(&parsed(&target), "Stop"), Some(hook::COMMAND));
}

#[test]
fn a_check_refuses_a_missing_folder_it_could_not_make() {
    let home = tempfile::tempdir().unwrap();
    let locked = home.path().join("locked");
    fs::create_dir(&locked).unwrap();
    let config = locked.join("codex/config.toml");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();

    let checked = hook::check(&config);
    let installed = hook::install(&config);

    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        checked,
        Err(format!(
            "{}: Permission denied (os error 13)",
            config.display()
        ))
    );
    assert_eq!(checked, installed);
}

#[test]
fn the_message_line_names_the_file_the_reason_and_the_line_to_add_by_hand() {
    assert_eq!(
        hook::not_installed("/acme/config.toml: Permission denied (os error 13)"),
        "Codex hook not installed: /acme/config.toml: Permission denied (os error 13); \
         to add it by hand, run `harbour codex-hook >/dev/null 2>&1 || cat >/dev/null` \
         for PermissionRequest, PostToolUse, Stop and Interrupt"
    );
}

#[test]
fn the_codex_version_the_hook_was_checked_against_is_supported() {
    assert!(hook::supports("codex-cli 0.156.1"));
}

#[test]
fn a_newer_codex_is_supported() {
    assert!(hook::supports("codex-cli 0.157.0"));
    assert!(hook::supports("codex-cli 0.156.2\n"));
    assert!(hook::supports("codex-cli 1.0.0"));
}

#[test]
fn an_older_codex_is_not_supported() {
    assert!(!hook::supports("codex-cli 0.156.0"));
    assert!(!hook::supports("codex-cli 0.99.9"));
}

#[test]
fn a_version_that_does_not_parse_is_not_supported() {
    assert!(!hook::supports(""));
    assert!(!hook::supports("codex-cli"));
    assert!(!hook::supports("codex-cli 0.156"));
    assert!(!hook::supports("codex-cli acme"));
}

#[test]
fn the_version_is_asked_of_the_codex_the_card_runs() {
    let command = words(&[
        "env",
        "ACME=1",
        "/opt/acme/bin/codex",
        "--model",
        "acme-1",
        "fix it",
    ]);

    assert_eq!(
        hook::version_command(&command),
        Some(words(&[
            "env",
            "ACME=1",
            "/opt/acme/bin/codex",
            "--version"
        ]))
    );
}

#[test]
fn a_command_without_codex_has_no_version_to_ask() {
    assert_eq!(
        hook::version_command(&words(&["/bin/sh", "-c", "acme"])),
        None
    );
}

#[test]
fn a_supported_codex_is_found_by_running_it() {
    assert!(hook::supported(&words(&[CODEX_SH, "-c", "acme"])));
}

#[test]
fn a_codex_that_cannot_run_is_not_supported() {
    assert!(!hook::supported(&words(&["/acme/missing/codex"])));
}

#[test]
fn a_relative_codex_home_has_no_config_file() {
    assert_eq!(
        hook::config_for(Some("acme-codex".into()), Some("/acme".into())),
        None
    );
}

#[test]
fn an_absolute_codex_home_or_home_has_a_config_file() {
    assert_eq!(
        hook::config_for(Some("/acme/codex".into()), Some("/acme".into())),
        Some(PathBuf::from("/acme/codex/config.toml"))
    );
    assert_eq!(
        hook::config_for(None, Some("/acme".into())),
        Some(PathBuf::from("/acme/.codex/config.toml"))
    );
}

#[test]
fn a_check_passes_a_file_with_the_hook_or_without_a_file() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");

    assert_eq!(hook::check(&config), Ok(()));
    hook::install(&config).unwrap();
    assert_eq!(hook::check(&config), Ok(()));
}

#[test]
fn a_check_refuses_what_install_refuses_and_writes_nothing() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    fs::write(&config, "hooks = 1\n").unwrap();

    assert_eq!(hook::check(&config), hook::install(&config));
    assert_eq!(fs::read_to_string(&config).unwrap(), "hooks = 1\n");
}

#[test]
fn a_check_refuses_a_folder_it_could_not_write_the_hook_into() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("codex");
    fs::create_dir(&folder).unwrap();
    let config = folder.join("config.toml");
    fs::write(&config, "model = \"acme-1\"\n").unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();

    let checked = hook::check(&config);

    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        checked,
        Err(format!(
            "{}: Permission denied (os error 13)",
            config.display()
        ))
    );
}

#[test]
fn a_hook_line_the_user_pointed_at_another_harbour_counts_as_installed() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    let text = users_hooks("/opt/acme/bin/harbour codex-hook");
    fs::write(&config, &text).unwrap();

    hook::install(&config).unwrap();

    assert_eq!(fs::read_to_string(&config).unwrap(), text);
}

#[test]
fn a_hook_line_running_harbour_dev_counts_as_installed() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    let text = users_hooks("harbour-dev codex-hook >/dev/null 2>&1");
    fs::write(&config, &text).unwrap();

    hook::install(&config).unwrap();

    assert_eq!(fs::read_to_string(&config).unwrap(), text);
}

#[test]
fn a_hook_line_running_another_program_named_like_harbour_does_not_count() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    fs::write(&config, users_hooks("acme-harbour codex-hook")).unwrap();

    hook::install(&config).unwrap();

    assert_eq!(command_of(&parsed(&config), "Stop"), Some(hook::COMMAND));
}

#[test]
fn a_hook_line_naming_harbour_in_double_quotes_counts_as_installed() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    let text = users_hooks(r#"\"/opt/acme/bin/harbour\" codex-hook"#);
    fs::write(&config, &text).unwrap();

    hook::install(&config).unwrap();

    assert_eq!(fs::read_to_string(&config).unwrap(), text);
}

#[test]
fn a_hook_line_naming_harbour_in_single_quotes_counts_as_installed() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    let text = users_hooks("'/opt/acme/bin/harbour' 'codex-hook'");
    fs::write(&config, &text).unwrap();

    hook::install(&config).unwrap();

    assert_eq!(fs::read_to_string(&config).unwrap(), text);
}

#[test]
fn a_hook_line_for_some_tools_only_does_not_count() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    fs::write(&config, matched_hooks("Bash")).unwrap();

    hook::install(&config).unwrap();

    assert_eq!(
        command_of(&parsed(&config), "PermissionRequest"),
        Some(hook::COMMAND)
    );
}

#[test]
fn a_hook_line_matching_every_tool_counts_as_installed() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    let text = matched_hooks("*");
    fs::write(&config, &text).unwrap();

    hook::install(&config).unwrap();

    assert_eq!(fs::read_to_string(&config).unwrap(), text);
}

#[test]
fn a_read_only_file_is_refused_and_left_whole() {
    let home = tempfile::tempdir().unwrap();
    let config = home.path().join("config.toml");
    fs::write(&config, "model = \"acme-1\"\n").unwrap();
    fs::set_permissions(&config, fs::Permissions::from_mode(0o444)).unwrap();

    let installed = hook::install(&config);

    let refused = Err(format!(
        "{}: Permission denied (os error 13)",
        config.display()
    ));
    assert_eq!(installed, refused);
    assert_eq!(hook::check(&config), refused);
    assert_eq!(fs::read_to_string(&config).unwrap(), "model = \"acme-1\"\n");
    assert_eq!(mode(&config), 0o444);
}

#[test]
fn a_chain_of_dangling_symlinks_is_followed_to_its_end() {
    let home = tempfile::tempdir().unwrap();
    let dotfiles = home.path().join("dotfiles");
    fs::create_dir(&dotfiles).unwrap();
    let config = home.path().join("config.toml");
    symlink("dotfiles/link.toml", &config).unwrap();
    symlink("codex.toml", dotfiles.join("link.toml")).unwrap();

    hook::install(&config).unwrap();

    assert!(fs::symlink_metadata(&config).unwrap().is_symlink());
    assert!(
        fs::symlink_metadata(dotfiles.join("link.toml"))
            .unwrap()
            .is_symlink()
    );
    assert_eq!(
        command_of(&parsed(&dotfiles.join("codex.toml")), "Stop"),
        Some(hook::COMMAND)
    );
}

#[test]
fn a_missing_codex_home_is_made_private() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");

    hook::install(&codex.join("config.toml")).unwrap();

    assert_eq!(mode(&codex), 0o700);
}

#[test]
fn the_config_file_lives_in_codex_home() {
    assert_eq!(
        hook::config_file(Path::new("/acme/.codex")),
        PathBuf::from("/acme/.codex/config.toml")
    );
}

fn parsed(config: &Path) -> toml::Table {
    fs::read_to_string(config).unwrap().parse().unwrap()
}

fn command_of<'a>(table: &'a toml::Table, event: &str) -> Option<&'a str> {
    table["hooks"][event]
        .as_array()?
        .iter()
        .filter_map(|group| group["hooks"].as_array())
        .flatten()
        .filter_map(|entry| entry["command"].as_str())
        .find(|command| *command == hook::COMMAND)
}

fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

fn matched_hooks(matcher: &str) -> String {
    users_hooks("harbour codex-hook").replace(
        "]]\n[[hooks.",
        &format!("]]\nmatcher = \"{matcher}\"\n[[hooks."),
    )
}

fn users_hooks(command: &str) -> String {
    ["PermissionRequest", "PostToolUse", "Stop", "Interrupt"]
        .iter()
        .map(|event| {
            format!("[[hooks.{event}]]\n[[hooks.{event}.hooks]]\ntype = \"command\"\ncommand = \"{command}\"\n")
        })
        .collect()
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn hook_command_on(path: &Path) -> std::process::Output {
    let mut child = std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(hook::COMMAND)
        .env("PATH", format!("{}:/usr/bin:/bin", path.display()))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let input = br#"{"session_id":"7c9e2f41","hook_event_name":"Stop"}"#;
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), input).unwrap();
    child.wait_with_output().unwrap()
}
