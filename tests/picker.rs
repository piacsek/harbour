use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use harbour::picker::{TYPED, is_listing, listing, offer_typed, places};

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
fn a_typed_script_that_cannot_be_written_leaves_nothing_at_its_path() {
    let scratch = tempfile::tempdir().unwrap();
    let typed = scratch.path().join("typed");
    std::os::unix::fs::symlink(scratch.path(), &typed).unwrap();

    offer_typed(scratch.path());

    assert!(std::fs::symlink_metadata(&typed).is_err());
}

#[test]
fn an_absolute_query_is_taken_as_a_path() {
    assert_eq!(typed("/acme/web"), "accept-or-print-query\n");
}

#[test]
fn a_query_from_the_home_directory_is_taken_as_a_path() {
    assert_eq!(typed("~/acme"), "accept-or-print-query\n");
}

#[test]
fn a_query_from_here_is_taken_as_a_path() {
    assert_eq!(typed("./acme"), "accept-or-print-query\n");
}

#[test]
fn a_query_from_the_parent_is_taken_as_a_path() {
    assert_eq!(typed("../acme"), "accept-or-print-query\n");
}

#[test]
fn a_bare_word_waits_for_a_match() {
    assert_eq!(typed("acme"), "accept\n");
}

#[test]
fn a_query_holding_a_slash_inside_waits_for_a_match() {
    assert_eq!(typed("harbour/src"), "accept\n");
}

#[test]
fn a_bare_tilde_waits_for_a_match() {
    assert_eq!(typed("~acme"), "accept\n");
}

#[test]
fn a_query_with_a_space_is_an_fzf_search() {
    assert_eq!(typed("/acme/ api"), "accept\n");
}

#[test]
fn a_query_starting_with_a_quote_is_an_exact_fzf_search() {
    assert_eq!(typed("'/src"), "accept\n");
}

#[test]
fn an_absolute_query_naming_a_directory_opens_it() {
    let scratch = tempfile::tempdir().unwrap();
    let web = folder(scratch.path(), "acme-web");

    let answer = typed_in(scratch.path(), scratch.path(), &web.display().to_string());

    assert_eq!(answer, "print-query\n");
}

#[test]
fn a_query_from_the_home_directory_naming_a_directory_opens_it() {
    let scratch = tempfile::tempdir().unwrap();
    let home = folder(scratch.path(), "acme-home");
    folder(&home, "acme-web");

    let answer = typed_in(scratch.path(), &home, "~/acme-web");

    assert_eq!(answer, "print-query\n");
}

#[test]
fn a_query_from_here_naming_a_directory_opens_it() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-here");
    folder(&here, "acme-web");

    let answer = typed_in(&here, scratch.path(), "./acme-web");

    assert_eq!(answer, "print-query\n");
}

#[test]
fn a_query_from_the_parent_naming_a_directory_opens_it() {
    let scratch = tempfile::tempdir().unwrap();
    let here = folder(scratch.path(), "acme-here");
    folder(scratch.path(), "acme-web");

    let answer = typed_in(&here, scratch.path(), "../acme-web");

    assert_eq!(answer, "print-query\n");
}

#[test]
fn a_query_naming_a_file_still_takes_a_match_first() {
    let scratch = tempfile::tempdir().unwrap();
    let file = scratch.path().join("acme.txt");
    std::fs::write(&file, "acme").unwrap();

    let answer = typed_in(scratch.path(), scratch.path(), &file.display().to_string());

    assert_eq!(answer, "accept-or-print-query\n");
}

#[test]
fn a_query_from_the_home_directory_without_a_home_takes_a_match_first() {
    let scratch = tempfile::tempdir().unwrap();
    let output = Command::new("/bin/sh")
        .args(["-c", TYPED, "harbour-typed", "~/"])
        .current_dir(scratch.path())
        .env_remove("HOME")
        .output()
        .unwrap();

    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "accept-or-print-query\n"
    );
}

#[test]
fn a_query_with_a_space_naming_a_directory_is_still_an_fzf_search() {
    let scratch = tempfile::tempdir().unwrap();
    folder(scratch.path(), "acme web");

    let answer = typed_in(scratch.path(), scratch.path(), "./acme web");

    assert_eq!(answer, "accept\n");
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

fn typed(query: &str) -> String {
    let output = Command::new("/bin/sh")
        .args(["-c", TYPED, "harbour-typed", query])
        .output()
        .unwrap();
    String::from_utf8(output.stdout).unwrap()
}

fn typed_in(here: &Path, home: &Path, query: &str) -> String {
    let output = Command::new("/bin/sh")
        .args(["-c", TYPED, "harbour-typed", query])
        .current_dir(here)
        .env("HOME", home)
        .output()
        .unwrap();
    String::from_utf8(output.stdout).unwrap()
}
