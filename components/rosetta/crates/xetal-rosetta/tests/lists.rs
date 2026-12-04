//! The page's menus come from data.xtln's four lists, read by the
//! `.xtln` reader.

#[test]
fn the_lists_pair_keys_with_names() {
    let (idioms, languages) = xetal_rosetta::lists();
    assert!(idioms.len() > 20, "{idioms:?}");
    assert_eq!(idioms[0], ("iota".to_string(), "1 to n".to_string()));
    assert_eq!(languages.len(), 6);
    assert!(languages.contains(&("xetal".to_string(), "X_eTaL".to_string())));
}
