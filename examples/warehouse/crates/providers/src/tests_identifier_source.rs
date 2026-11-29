use super::{IdentifierSource, SequenceSource, UuidSource};

#[test]
fn sequence_returns_id_one_two_and_three() {
    let source = SequenceSource::new();
    assert_eq!(source.new_identifier(), "id-1");
    assert_eq!(source.new_identifier(), "id-2");
    assert_eq!(source.new_identifier(), "id-3");
}

#[test]
fn uuid_returns_distinct_hyphenated_lowercase_version_four_identifiers() {
    let first = UuidSource.new_identifier();
    let second = UuidSource.new_identifier();
    assert_ne!(first, second);
    for identifier in [first, second] {
        assert_eq!(identifier.chars().count(), 36);
        for position in [8, 13, 18, 23] {
            assert_eq!(identifier.chars().nth(position), Some('-'));
        }
        assert_eq!(identifier.chars().nth(14), Some('4'));
        assert!(
            identifier
                .chars()
                .all(|c| c == '-' || c.is_ascii_digit() || ('a'..='f').contains(&c))
        );
    }
}
