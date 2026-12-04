use harbour::update::newer;

#[test]
fn a_greater_patch_is_newer() {
    assert_eq!(newer("0.41.2", "v0.41.3"), Some("0.41.3".to_string()));
}

#[test]
fn a_greater_minor_is_newer() {
    assert_eq!(newer("0.41.2", "v0.42.0"), Some("0.42.0".to_string()));
}

#[test]
fn a_greater_major_is_newer() {
    assert_eq!(newer("0.41.2", "v1.0.0"), Some("1.0.0".to_string()));
}

#[test]
fn a_tag_without_a_v_is_read_too() {
    assert_eq!(newer("0.41.2", "0.42.0"), Some("0.42.0".to_string()));
}

#[test]
fn versions_compare_by_number_not_text() {
    assert_eq!(newer("0.9.0", "v0.10.0"), Some("0.10.0".to_string()));
}

#[test]
fn the_same_version_is_not_newer() {
    assert_eq!(newer("0.41.2", "v0.41.2"), None);
}

#[test]
fn an_older_version_is_not_newer() {
    assert_eq!(newer("0.41.2", "v0.40.9"), None);
}

#[test]
fn a_pre_release_is_not_a_version() {
    assert_eq!(newer("0.41.2", "v0.42.0-rc.1"), None);
}

#[test]
fn a_tag_of_two_parts_is_not_a_version() {
    assert_eq!(newer("0.41.2", "v0.42"), None);
}

#[test]
fn a_tag_of_four_parts_is_not_a_version() {
    assert_eq!(newer("0.41.2", "v0.42.0.1"), None);
}

#[test]
fn a_tag_with_an_empty_part_is_not_a_version() {
    assert_eq!(newer("0.41.2", "v0..1"), None);
}

#[test]
fn a_tag_with_a_sign_is_not_a_version() {
    assert_eq!(newer("0.41.2", "v0.+42.0"), None);
}

#[test]
fn a_word_is_not_a_version() {
    assert_eq!(newer("0.41.2", "latest"), None);
}

#[test]
fn a_running_version_that_does_not_parse_sees_nothing_newer() {
    assert_eq!(newer("dev", "v0.42.0"), None);
}
