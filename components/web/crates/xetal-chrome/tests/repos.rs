//! The footer's Repositories dialog lists every X_eTaL repository
//! from repos.tsv: each row whole, each name once, the language first.

use xetal_chrome::repositories;

#[test]
fn every_row_has_an_owner_a_name_a_group_and_a_description() {
    let rows = repositories();
    assert!(rows.len() >= 19, "{} rows", rows.len());
    for [owner, name, group, what] in &rows {
        assert!(
            ["softwarewrighter", "hardwarewrighter"].contains(owner),
            "{owner}"
        );
        assert!(name.starts_with("X_eTaL"), "{name}");
        assert!(!group.is_empty() && !what.is_empty(), "{name}");
    }
}

#[test]
fn each_repository_is_listed_once_and_the_language_first() {
    let rows = repositories();
    let mut names: Vec<&str> = rows.iter().map(|r| r[1]).collect();
    assert_eq!(names[0], "X_eTaL");
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), rows.len());
}
