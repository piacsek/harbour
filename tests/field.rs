use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use harbour::field::Field;

#[test]
fn a_new_field_holds_its_text_with_the_cursor_at_the_end() {
    let field = Field::new("acme login", 512);

    assert_eq!(field.text(), "acme login");
    assert_eq!(field.cursor(), 10);
}

#[test]
fn the_cursor_counts_graphemes_not_bytes() {
    let field = Field::new("東京e\u{301}", 512);

    assert_eq!(field.cursor(), 3);
}

#[test]
fn a_new_field_keeps_its_text_to_the_longest() {
    let field = Field::new("acme login", 4);

    assert_eq!(field.text(), "acme");
    assert_eq!(field.cursor(), 4);
}

#[test]
fn left_moves_the_cursor_one_grapheme_back() {
    let mut field = Field::new("東京", 512);

    press(&mut field, KeyCode::Left);

    assert_eq!(field.cursor(), 1);
}

#[test]
fn left_stops_at_the_start() {
    let mut field = Field::new("a", 512);

    press(&mut field, KeyCode::Left);
    press(&mut field, KeyCode::Left);

    assert_eq!(field.cursor(), 0);
}

#[test]
fn right_moves_the_cursor_one_grapheme_on_and_stops_at_the_end() {
    let mut field = Field::new("ab", 512);
    press(&mut field, KeyCode::Home);

    press(&mut field, KeyCode::Right);
    press(&mut field, KeyCode::Right);
    press(&mut field, KeyCode::Right);

    assert_eq!(field.cursor(), 2);
}

#[test]
fn home_and_end_move_to_either_end() {
    let mut field = Field::new("acme", 512);

    press(&mut field, KeyCode::Home);
    assert_eq!(field.cursor(), 0);

    press(&mut field, KeyCode::End);
    assert_eq!(field.cursor(), 4);
}

#[test]
fn ctrl_a_and_ctrl_e_move_to_either_end() {
    let mut field = Field::new("acme", 512);

    ctrl(&mut field, 'a');
    assert_eq!(field.cursor(), 0);

    ctrl(&mut field, 'e');
    assert_eq!(field.cursor(), 4);
}

#[test]
fn a_typed_character_goes_in_at_the_cursor() {
    let mut field = Field::new("acme login", 512);
    press(&mut field, KeyCode::Home);

    press(&mut field, KeyCode::Char('x'));

    assert_eq!(field.text(), "xacme login");
    assert_eq!(field.cursor(), 1);
}

#[test]
fn shift_with_a_letter_types_its_capital() {
    let mut field = Field::new("acme", 512);

    field.key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::SHIFT));

    assert_eq!(field.text(), "acmeA");
}

#[test]
fn a_key_with_ctrl_types_nothing() {
    let mut field = Field::new("acme", 512);

    ctrl(&mut field, 'z');

    assert_eq!(field.text(), "acme");
}

#[test]
fn inserted_text_goes_in_at_the_cursor_and_the_cursor_after_it() {
    let mut field = Field::new("acme fix", 512);
    for _ in 0..4 {
        press(&mut field, KeyCode::Left);
    }

    field.insert(" login");

    assert_eq!(field.text(), "acme login fix");
    assert_eq!(field.cursor(), 10);
}

#[test]
fn inserted_text_is_cut_to_the_room_left_under_the_longest() {
    let mut field = Field::new("acme", 6);
    press(&mut field, KeyCode::Home);

    field.insert("xyz");

    assert_eq!(field.text(), "xyacme");
    assert_eq!(field.cursor(), 2);
}

#[test]
fn a_full_field_takes_no_typed_character() {
    let mut field = Field::new("acme", 4);

    press(&mut field, KeyCode::Char('b'));

    assert_eq!(field.text(), "acme");
}

#[test]
fn backspace_takes_the_grapheme_before_the_cursor() {
    let mut field = Field::new("ae\u{301}b", 512);
    press(&mut field, KeyCode::Left);

    press(&mut field, KeyCode::Backspace);

    assert_eq!(field.text(), "ab");
    assert_eq!(field.cursor(), 1);
}

#[test]
fn backspace_at_the_start_does_nothing() {
    let mut field = Field::new("ab", 512);
    press(&mut field, KeyCode::Home);

    press(&mut field, KeyCode::Backspace);

    assert_eq!(field.text(), "ab");
    assert_eq!(field.cursor(), 0);
}

#[test]
fn delete_takes_the_grapheme_after_the_cursor() {
    let mut field = Field::new("a東b", 512);
    press(&mut field, KeyCode::Home);
    press(&mut field, KeyCode::Right);

    press(&mut field, KeyCode::Delete);

    assert_eq!(field.text(), "ab");
    assert_eq!(field.cursor(), 1);
}

#[test]
fn delete_at_the_end_does_nothing() {
    let mut field = Field::new("ab", 512);

    press(&mut field, KeyCode::Delete);

    assert_eq!(field.text(), "ab");
}

#[test]
fn ctrl_u_takes_everything_before_the_cursor() {
    let mut field = Field::new("acme login fix", 512);
    for _ in 0..3 {
        press(&mut field, KeyCode::Left);
    }

    ctrl(&mut field, 'u');

    assert_eq!(field.text(), "fix");
    assert_eq!(field.cursor(), 0);
}

#[test]
fn ctrl_k_takes_everything_after_the_cursor() {
    let mut field = Field::new("acme login fix", 512);
    for _ in 0..4 {
        press(&mut field, KeyCode::Left);
    }

    ctrl(&mut field, 'k');

    assert_eq!(field.text(), "acme login");
    assert_eq!(field.cursor(), 10);
}

#[test]
fn alt_backspace_takes_the_word_before_the_cursor() {
    let mut field = Field::new("acme login-fix ", 512);

    field.key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::ALT));

    assert_eq!(field.text(), "acme login-");
    assert_eq!(field.cursor(), 11);
}

#[test]
fn ctrl_w_takes_back_to_the_whitespace_before_the_cursor() {
    let mut field = Field::new("acme login-fix ", 512);

    ctrl(&mut field, 'w');

    assert_eq!(field.text(), "acme ");
    assert_eq!(field.cursor(), 5);
}

#[test]
fn a_word_delete_keeps_what_follows_the_cursor() {
    let mut field = Field::new("acme login fix", 512);
    for _ in 0..3 {
        press(&mut field, KeyCode::Left);
    }

    ctrl(&mut field, 'w');

    assert_eq!(field.text(), "acme fix");
    assert_eq!(field.cursor(), 5);
}

#[test]
fn alt_b_moves_to_the_start_of_the_word_before_the_cursor() {
    let mut field = Field::new("acme login-fix", 512);

    alt(&mut field, 'b');
    assert_eq!(field.cursor(), 11);

    alt(&mut field, 'b');
    assert_eq!(field.cursor(), 5);
}

#[test]
fn alt_f_moves_to_the_end_of_the_word_after_the_cursor() {
    let mut field = Field::new("acme login-fix", 512);
    press(&mut field, KeyCode::Home);

    alt(&mut field, 'f');
    assert_eq!(field.cursor(), 4);

    alt(&mut field, 'f');
    assert_eq!(field.cursor(), 10);
}

#[test]
fn alt_left_and_alt_right_move_by_word() {
    let mut field = Field::new("acme login", 512);

    field.key(KeyEvent::new(KeyCode::Left, KeyModifiers::ALT));
    assert_eq!(field.cursor(), 5);

    field.key(KeyEvent::new(KeyCode::Right, KeyModifiers::ALT));
    assert_eq!(field.cursor(), 10);
}

#[test]
fn ctrl_left_and_ctrl_right_move_by_word() {
    let mut field = Field::new("acme login", 512);

    field.key(KeyEvent::new(KeyCode::Left, KeyModifiers::CONTROL));
    assert_eq!(field.cursor(), 5);

    field.key(KeyEvent::new(KeyCode::Right, KeyModifiers::CONTROL));
    assert_eq!(field.cursor(), 10);
}

#[test]
fn a_word_counts_cjk_letters() {
    let mut field = Field::new("acme 東京", 512);

    alt(&mut field, 'b');

    assert_eq!(field.cursor(), 5);
}

#[test]
fn word_moves_stop_at_either_end() {
    let mut field = Field::new("  acme  ", 512);

    alt(&mut field, 'f');
    assert_eq!(field.cursor(), 8);

    alt(&mut field, 'b');
    alt(&mut field, 'b');
    assert_eq!(field.cursor(), 0);
}

#[test]
fn another_alt_key_types_nothing() {
    let mut field = Field::new("acme", 512);

    alt(&mut field, 'x');

    assert_eq!(field.text(), "acme");
}

#[test]
fn ctrl_h_takes_the_grapheme_before_the_cursor() {
    let mut field = Field::new("acme", 512);

    ctrl(&mut field, 'h');

    assert_eq!(field.text(), "acm");
    assert_eq!(field.cursor(), 3);
}

#[test]
fn inserted_text_is_cut_by_whole_graphemes() {
    let mut field = Field::new("acm", 4);

    field.insert("e\u{301}");

    assert_eq!(field.text(), "acm");
}

#[test]
fn an_insert_that_merges_with_a_cluster_leaves_the_cursor_after_it() {
    let mut field = Field::new("\u{1f1ef}\u{1f1f5}", 512);
    press(&mut field, KeyCode::Home);

    field.insert("\u{1f1fa}");

    assert_eq!(field.text(), "\u{1f1fa}\u{1f1ef}\u{1f1f5}");
    assert_eq!(field.cursor(), 1);
}

#[test]
fn a_ctrl_key_works_in_capitals() {
    let mut field = Field::new("acme login", 512);

    field.key(KeyEvent::new(KeyCode::Char('U'), KeyModifiers::CONTROL));

    assert_eq!(field.text(), "");
}

#[test]
fn an_alt_key_works_in_capitals() {
    let mut field = Field::new("acme login", 512);

    field.key(KeyEvent::new(KeyCode::Char('B'), KeyModifiers::ALT));

    assert_eq!(field.cursor(), 5);
}

#[test]
fn edit_takes_a_move_that_goes_nowhere() {
    let mut field = Field::new("", 512);

    let taken = field.edit(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));

    assert!(taken);
}

#[test]
fn edit_takes_a_letter_past_the_longest_without_adding_it() {
    let mut field = Field::new("acme", 4);

    let taken = field.edit(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));

    assert!(taken);
    assert_eq!(field.text(), "acme");
}

#[test]
fn edit_takes_a_word_delete() {
    let mut field = Field::new("acme login", 512);

    let taken = field.edit(KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL));

    assert!(taken);
    assert_eq!(field.text(), "acme ");
}

#[test]
fn edit_leaves_enter() {
    let mut field = Field::new("acme", 512);

    let taken = field.edit(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));

    assert!(!taken);
}

#[test]
fn edit_leaves_up() {
    let mut field = Field::new("acme", 512);

    let taken = field.edit(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));

    assert!(!taken);
}

#[test]
fn edit_leaves_esc() {
    let mut field = Field::new("acme", 512);

    let taken = field.edit(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));

    assert!(!taken);
}

#[test]
fn edit_leaves_a_ctrl_key_it_does_not_know() {
    let mut field = Field::new("acme", 512);

    let taken = field.edit(KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL));

    assert!(!taken);
    assert_eq!(field.text(), "acme");
}

#[test]
fn edit_leaves_a_meta_key() {
    let mut field = Field::new("acme", 512);

    let taken = field.edit(KeyEvent::new(KeyCode::Char('z'), KeyModifiers::META));

    assert!(!taken);
    assert_eq!(field.text(), "acme");
}

#[test]
fn clear_empties_the_field_and_puts_the_cursor_at_the_start() {
    let mut field = Field::new("acme login", 512);

    field.clear();

    assert_eq!(field.text(), "");
    assert_eq!(field.cursor(), 0);
}

#[test]
fn a_cleared_field_keeps_its_longest() {
    let mut field = Field::new("acme", 4);
    field.clear();

    field.insert("acme login");

    assert_eq!(field.text(), "acme");
}

fn press(field: &mut Field, code: KeyCode) {
    field.key(KeyEvent::new(code, KeyModifiers::NONE));
}

fn ctrl(field: &mut Field, c: char) {
    field.key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
}

fn alt(field: &mut Field, c: char) {
    field.key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}
