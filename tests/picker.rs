use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use harbour::picker::{is_listing, listing, places};

#[test]
fn a_failed_list_names_the_list_and_the_error() {
    let error = listing(io::Error::other("acme disk full"));

    assert_eq!(
        error.to_string(),
        "Could not list the sessions: acme disk full"
    );
}

#[test]
fn a_failed_list_is_told_apart_from_a_failed_start() {
    let error = listing(io::Error::other("acme disk full"));

    assert!(is_listing(&error));
}

#[test]
fn a_failed_start_is_not_a_failed_list() {
    let error = io::Error::from(io::ErrorKind::NotFound);

    assert!(!is_listing(&error));
}

#[test]
fn places_lists_the_subdirectories_of_the_directory_harbour_was_opened_in() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    folder(&here, "acme-api");
    folder(&here, "acme-web");
    std::fs::write(here.join("acme-notes.txt"), "").unwrap();

    let listed = places_in(&here, NO_ZOXIDE, None, "");

    let here = here.canonicalize().unwrap();
    assert_eq!(
        listed,
        format!(
            "{}\n{}\n",
            here.join("acme-api").display(),
            here.join("acme-web").display()
        )
    );
}

#[test]
fn places_leaves_hidden_subdirectories_out() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    folder(&here, ".acme-cache");

    let listed = places_in(&here, NO_ZOXIDE, None, "");

    assert_eq!(listed, "");
}

#[test]
fn places_lists_zoxide_first_when_it_is_installed() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    folder(&here, "acme-api");

    let listed = places_in(&here, ZOXIDE, None, "/acme/web\n/acme/infra\n");

    let api = here.canonicalize().unwrap().join("acme-api");
    assert_eq!(
        listed,
        format!("/acme/web\n/acme/infra\n{}\n", api.display())
    );
}

#[test]
fn places_lists_where_claude_code_ran_newest_first_before_the_subdirectories() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    folder(&here, "acme-docs");
    let web = folder(scratch.path(), "acme-web");
    let api = folder(scratch.path(), "acme-api");
    let projects = folder(scratch.path(), "projects");
    transcript(&projects, "-acme-api", "api", &cwd_line(&api), 7200);
    transcript(&projects, "-acme-web", "web", &cwd_line(&web), 60);

    let listed = places_in(&here, ZOXIDE, Some(&projects), "/acme/infra\n");

    let docs = here.canonicalize().unwrap().join("acme-docs");
    assert_eq!(
        listed,
        format!(
            "/acme/infra\n{}\n{}\n{}\n",
            web.display(),
            api.display(),
            docs.display()
        )
    );
}

#[test]
fn places_orders_the_projects_folders_by_their_newest_transcript_not_their_own_age() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let web = folder(scratch.path(), "acme-web");
    let api = folder(scratch.path(), "acme-api");
    let projects = folder(scratch.path(), "projects");
    transcript(&projects, "-acme-api", "api", &cwd_line(&api), 7200);
    transcript(&projects, "-acme-web", "web", &cwd_line(&web), 60);
    std::fs::File::open(projects.join("-acme-web"))
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(86400))
        .unwrap();
    std::fs::File::open(projects.join("-acme-api"))
        .unwrap()
        .set_modified(SystemTime::now())
        .unwrap();

    let listed = places_in(&here, NO_ZOXIDE, Some(&projects), "");

    assert_eq!(listed, format!("{}\n{}\n", web.display(), api.display()));
}

#[test]
fn places_lists_more_transcripts_than_one_command_line_holds() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let web = folder(scratch.path(), "acme-web");
    let api = folder(scratch.path(), "acme-api");
    let projects = folder(scratch.path(), "projects");
    for (project, older) in [("-acme-web", 7200), ("-acme-api", 3600)] {
        let folder = folder(&projects, project);
        let then = SystemTime::now() - Duration::from_secs(older);
        for n in 0..6000 {
            std::fs::File::create(folder.join(format!("{n:0>240}.jsonl")))
                .unwrap()
                .set_modified(then)
                .unwrap();
        }
        std::fs::File::open(&folder)
            .unwrap()
            .set_modified(then)
            .unwrap();
    }
    transcript(&projects, "-acme-web", "web", &cwd_line(&web), 60);
    transcript(&projects, "-acme-api", "api", &cwd_line(&api), 120);

    let listed = places_in(&here, NO_ZOXIDE, Some(&projects), "");

    assert_eq!(listed, format!("{}\n{}\n", web.display(), api.display()));
}

#[test]
fn places_reads_a_projects_folder_reached_through_a_symlink() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let web = folder(scratch.path(), "acme-web");
    let projects = folder(scratch.path(), "acme-projects");
    transcript(&projects, "-acme-web", "web", &cwd_line(&web), 60);
    let linked = scratch.path().join("acme-linked");
    std::os::unix::fs::symlink(&projects, &linked).unwrap();

    let listed = places_in(&here, NO_ZOXIDE, Some(&linked), "");

    assert_eq!(listed, format!("{}\n", web.display()));
}

#[test]
fn places_reads_past_a_newer_file_whose_name_ends_with_a_colon() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let web = folder(scratch.path(), "acme-web");
    let projects = folder(scratch.path(), "projects");
    transcript(&projects, "-acme-web", "web", &cwd_line(&web), 60);
    std::fs::write(projects.join("-acme-web/acme:"), "").unwrap();

    let listed = places_in(&here, NO_ZOXIDE, Some(&projects), "");

    assert_eq!(listed, format!("{}\n", web.display()));
}

#[test]
fn places_reads_the_newest_transcript_of_a_projects_folder() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let old = folder(scratch.path(), "acme-old");
    let new = folder(scratch.path(), "acme-new");
    let projects = folder(scratch.path(), "projects");
    transcript(&projects, "-acme", "aa-older", &cwd_line(&old), 7200);
    transcript(&projects, "-acme", "zz-newer", &cwd_line(&new), 60);

    let listed = places_in(&here, NO_ZOXIDE, Some(&projects), "");

    assert_eq!(listed, format!("{}\n", new.display()));
}

#[test]
fn places_finds_the_cwd_after_lines_without_one() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let web = folder(scratch.path(), "acme-web");
    let projects = folder(scratch.path(), "projects");
    let lines = format!("{{\"type\":\"summary\"}}\n{}", cwd_line(&web));
    transcript(&projects, "-acme-web", "web", &lines, 60);

    let listed = places_in(&here, NO_ZOXIDE, Some(&projects), "");

    assert_eq!(listed, format!("{}\n", web.display()));
}

#[test]
fn places_leaves_out_a_directory_claude_code_ran_in_that_is_gone() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let projects = folder(scratch.path(), "projects");
    let gone = scratch.path().join("acme-gone");
    transcript(&projects, "-acme-gone", "gone", &cwd_line(&gone), 60);

    let listed = places_in(&here, NO_ZOXIDE, Some(&projects), "");

    assert_eq!(listed, "");
}

#[test]
fn places_leaves_out_a_transcript_without_a_cwd() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let projects = folder(scratch.path(), "projects");
    transcript(&projects, "-acme", "bare", "{\"type\":\"summary\"}\n", 60);

    let listed = places_in(&here, NO_ZOXIDE, Some(&projects), "");

    assert_eq!(listed, "");
}

#[test]
fn places_leaves_out_a_cwd_written_with_an_escape() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let projects = folder(scratch.path(), "projects");
    let line = format!("{{\"cwd\":\"{}/acme\\\"web\"}}\n", scratch.path().display());
    transcript(&projects, "-acme", "quoted", &line, 60);

    let listed = places_in(&here, NO_ZOXIDE, Some(&projects), "");

    assert_eq!(listed, "");
}

#[test]
fn places_reads_only_the_start_of_a_transcript() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let web = folder(scratch.path(), "acme-web");
    let projects = folder(scratch.path(), "projects");
    let lines = format!("{}\n{}", "x".repeat(70 * 1024), cwd_line(&web));
    transcript(&projects, "-acme-web", "web", &lines, 60);

    let listed = places_in(&here, NO_ZOXIDE, Some(&projects), "");

    assert_eq!(listed, "");
}

#[test]
fn places_without_a_projects_folder_lists_no_claude_code_directory() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let missing = scratch.path().join("projects");

    let listed = places_in(&here, NO_ZOXIDE, Some(&missing), "");

    assert_eq!(listed, "");
}

#[test]
fn places_with_an_empty_projects_folder_lists_no_claude_code_directory() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let projects = folder(scratch.path(), "projects");

    let listed = places_in(&here, NO_ZOXIDE, Some(&projects), "");

    assert_eq!(listed, "");
}

#[test]
fn places_with_an_unreadable_projects_folder_lists_no_claude_code_directory() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let web = folder(scratch.path(), "acme-web");
    let projects = folder(scratch.path(), "projects");
    transcript(&projects, "-acme-web", "web", &cwd_line(&web), 60);
    std::fs::set_permissions(&projects, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read_dir(&projects).is_ok() {
        std::fs::set_permissions(&projects, std::fs::Permissions::from_mode(0o700)).unwrap();
        eprintln!("skipped: this user reads a folder with no permissions, as root does");
        return;
    }

    let listed = places_in(&here, NO_ZOXIDE, Some(&projects), "");

    std::fs::set_permissions(&projects, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(listed, "");
}

#[test]
fn places_reads_a_projects_folder_whose_path_holds_a_space_whatever_the_quoting_style() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-home");
    let web = folder(scratch.path(), "acme web");
    let projects = folder(scratch.path(), "acme projects");
    transcript(&projects, "-acme-web", "web", &cwd_line(&web), 60);
    let command = places(NO_ZOXIDE, Some(&projects));

    let output = Command::new(&command[0])
        .args(&command[1..])
        .current_dir(&here)
        .env("QUOTING_STYLE", "shell-escape")
        .output()
        .unwrap();

    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("{}\n", web.display())
    );
}

const NO_ZOXIDE: &str = "acme-nozoxide";
const ZOXIDE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/zoxide.sh");

fn places_in(here: &Path, zoxide: &str, projects: Option<&Path>, zoxided: &str) -> String {
    let command = places(zoxide, projects);
    let output = Command::new(&command[0])
        .args(&command[1..])
        .current_dir(here)
        .env("ACME_ZOXIDE", zoxided)
        .output()
        .unwrap();
    String::from_utf8(output.stdout).unwrap()
}

fn folder(parent: &Path, name: &str) -> PathBuf {
    let folder = parent.join(name);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn cwd_line(directory: &Path) -> String {
    format!(
        "{{\"type\":\"user\",\"cwd\":\"{}\",\"sessionId\":\"acme\"}}\n",
        directory.display()
    )
}

fn transcript(projects: &Path, project: &str, name: &str, lines: &str, age: u64) {
    let folder = folder(projects, project);
    let path = folder.join(format!("{name}.jsonl"));
    std::fs::write(&path, lines).unwrap();
    let then = SystemTime::now() - Duration::from_secs(age);
    std::fs::File::open(&path)
        .unwrap()
        .set_modified(then)
        .unwrap();
    std::fs::File::open(&folder)
        .unwrap()
        .set_modified(then)
        .unwrap();
}
