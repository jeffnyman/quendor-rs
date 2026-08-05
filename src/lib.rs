use core::fmt;

/// The length of the story file header, in bytes.
///
/// Standard 1.1 § 1.1.1.1 "By tradition, the first 64 bytes
/// are known as the header."
pub const HEADER_LENGTH: usize = 64;

/// A story file that could not be interpreted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoryError {
    /// The file is shorter than the 64-byte header, so it
    /// cannot be a story file at all. Carries the length
    /// that was actually found.
    TooShort(usize),
    /// Byte 0 of the header held a value outside the range
    /// 1 to 8. Carries the value that was found.
    UnknownVersion(u8),
}

impl fmt::Display for StoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort(length) => {
                write!(
                    f,
                    "file is {length} bytes, which is shorter than the {HEADER_LENGTH}-byte header"
                )
            }

            Self::UnknownVersion(version) => {
                write!(f, "header reports version {version}, but only 1 to 8 exist")
            }
        }
    }
}

impl std::error::Error for StoryError {}

/// Reports the Z-Machine version a story file runs under.
///
/// Standard 1.1 § 11.1 places the version number in byte 0
/// of the header, where it takes a value from 1 to 8.
///
/// # Errors
///
/// Returns [`StoryError::TooShort`] if `story` is not long
/// enough to hold a header, and [`StoryError::UnknownVersion`]
/// if byte 0 is not in range.
pub fn version(story: &[u8]) -> Result<u8, StoryError> {
    if story.len() < HEADER_LENGTH {
        return Err(StoryError::TooShort(story.len()));
    }

    match story[0] {
        version @ 1..=8 => Ok(version),
        version => Err(StoryError::UnknownVersion(version)),
    }
}

#[cfg(test)]
mod tests {
    use super::{HEADER_LENGTH, StoryError, version};

    fn story_with_version(version: u8) -> Vec<u8> {
        let mut story = vec![0; HEADER_LENGTH];
        story[0] = version;
        story
    }

    #[test]
    fn reads_the_version_from_byte_zero() {
        for expected in 1..=8 {
            assert_eq!(version(&story_with_version(expected)), Ok(expected));
        }
    }

    #[test]
    fn rejects_a_version_outside_the_defined_range() {
        assert_eq!(
            version(&story_with_version(0)),
            Err(StoryError::UnknownVersion(0))
        );
        assert_eq!(
            version(&story_with_version(9)),
            Err(StoryError::UnknownVersion(9))
        )
    }

    #[test]
    fn rejects_a_file_too_short_to_hold_a_header() {
        let truncated = vec![3; HEADER_LENGTH - 1];

        assert_eq!(
            version(&truncated),
            Err(StoryError::TooShort(HEADER_LENGTH - 1))
        );
        assert_eq!(version(&[]), Err(StoryError::TooShort(0)));
    }

    #[test]
    fn accepts_a_file_exactly_one_header_long() {
        assert_eq!(version(&story_with_version(5)), Ok(5))
    }
}
