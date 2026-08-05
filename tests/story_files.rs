//! Checks the version reported for real story files, one per
//! Z-Machine version, drawn from the `entharion` submodule.
//!
//! If these fail with a missing-file error, the submodule is
//! probably not checked out:
//! `git submodule update --init --recursive`

use std::path::PathBuf;

/// Every version from 1 to 8, paired with a story file known to use it.
const STORY_FILES: [(u8, &str); 8] = [
    (1, "zcode-inform/simple-test-r0-s260727.z1"),
    (2, "zcode-inform/simple-test-r0-s260727.z2"),
    (3, "zcode-inform/simple-test-r0-s260727.z3"),
    (4, "zcode-inform/simple-test-r0-s260727.z4"),
    (5, "zcode-inform/simple-test-r0-s260727.z5"),
    (6, "zcode-inform/simple-test-r0-s260727.z6"),
    (7, "zcode-inform/simple-test-r0-s260727.z7"),
    (8, "zcode-inform/simple-test-r0-s260727.z8"),
];

fn story_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("entharion")
        .join(relative)
}

#[test]
fn reports_the_version_of_every_story_file_format() {
    for (expected, relative) in STORY_FILES {
        let path = story_path(relative);
        let story = std::fs::read(&path).unwrap_or_else(|error| {
            panic!("could not read {}: {error}", path.display());
        });

        assert_eq!(
            quendor::version(&story),
            Ok(expected),
            "wrong version for {relative}"
        )
    }
}
