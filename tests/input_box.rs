use harbour::mission::input_box;

#[test]
fn claude_codes_rounded_input_box_starts_at_its_top_border() {
    let screen = rows(&[
        "> fix the acme retry",
        "",
        "The retry now waits on its clock.",
        "",
        "╭──────────────────────────╮",
        "│ > Try \"acme\"             │",
        "╰──────────────────────────╯",
        "  ? for shortcuts",
    ]);

    assert_eq!(input_box(&screen), Some(4));
}

#[test]
fn claude_codes_ruled_input_box_starts_at_the_rule_above_its_prompt() {
    let screen = rows(&[
        "The retry now waits on its clock.",
        "────────────────────────────",
        "❯ acme",
        "────────────────────────────",
        "  ⏵⏵ accept edits on",
        "",
    ]);

    assert_eq!(input_box(&screen), Some(1));
}

#[test]
fn a_prompt_typed_over_several_rows_still_starts_at_the_top_border() {
    let screen = rows(&[
        "The retry now waits on its clock.",
        "╭──────────────────╮",
        "│ > first acme row │",
        "│   second row     │",
        "╰──────────────────╯",
    ]);

    assert_eq!(input_box(&screen), Some(1));
}

#[test]
fn the_lowest_box_is_the_input_box() {
    let screen = rows(&[
        "────────────",
        "> quoted acme",
        "The retry now waits on its clock.",
        "────────────",
        "> ",
        "────────────",
    ]);

    assert_eq!(input_box(&screen), Some(3));
}

#[test]
fn a_screen_with_no_input_box_has_none() {
    let screen = rows(&[
        "> publish the new acme-api crate",
        "",
        "Do you want to proceed?",
        "> 1. Yes",
        "  2. No",
    ]);

    assert_eq!(input_box(&screen), None);
}

#[test]
fn a_rule_with_no_prompt_under_it_is_no_input_box() {
    let screen = rows(&["acme report", "────────────", "acme total 3"]);

    assert_eq!(input_box(&screen), None);
}

#[test]
fn an_input_box_cut_by_the_screens_top_is_not_found() {
    let screen = rows(&[
        "│ > a long acme prompt │",
        "│   cut by the top     │",
        "╰──────────────────────╯",
        "  ? for shortcuts",
    ]);

    assert_eq!(input_box(&screen), None);
}

#[test]
fn a_ruled_input_box_cut_by_the_screens_top_is_not_found() {
    let screen = rows(&["❯ acme", "────────────", "  ? for shortcuts"]);

    assert_eq!(input_box(&screen), None);
}

#[test]
fn an_empty_screen_has_no_input_box() {
    assert_eq!(input_box(&[]), None);
}

fn rows(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|line| (*line).to_string()).collect()
}
