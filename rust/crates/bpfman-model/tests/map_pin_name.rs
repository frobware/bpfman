//! Contract for names that can reach bpffs map pin operations.

use bpfman_model::MapPinName;

#[test]
fn parses_only_single_bpffs_pin_components() {
    assert_eq!(
        "stats_map_7"
            .parse::<MapPinName>()
            .map(|name| name.to_string()),
        Ok("stats_map_7".to_owned())
    );
    for name in [
        "",
        ".",
        "..",
        "maps/stats",
        "/stats",
        "a\\b",
        "a\0b",
        "a-b",
        "a.b",
    ] {
        assert!(name.parse::<MapPinName>().is_err(), "{name:?}");
    }
}
