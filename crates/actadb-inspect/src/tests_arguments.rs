use std::ffi::OsString;
use std::path::PathBuf;

use crate::arguments::Arguments;

fn parse(values: &[&str]) -> Option<Arguments> {
    Arguments::parse(values.iter().map(OsString::from).collect())
}

#[test]
fn a_path_alone_lists_the_file() {
    assert_eq!(
        parse(&["events.redb"]),
        Some(Arguments {
            path: PathBuf::from("events.redb"),
            follow: false,
        })
    );
}

#[test]
fn a_path_with_follow_waits_for_new_records() {
    assert_eq!(
        parse(&["events.redb", "--follow"]),
        Some(Arguments {
            path: PathBuf::from("events.redb"),
            follow: true,
        })
    );
}

#[test]
fn follow_before_the_path_is_the_same() {
    assert_eq!(
        parse(&["--follow", "events.redb"]),
        parse(&["events.redb", "--follow"])
    );
}

#[test]
fn no_path_is_refused() {
    assert_eq!(parse(&[]), None);
    assert_eq!(parse(&["--follow"]), None);
}

#[test]
fn two_paths_are_refused() {
    assert_eq!(parse(&["a.redb", "b.redb"]), None);
}

#[test]
fn another_option_is_refused() {
    assert_eq!(parse(&["--other"]), None);
    assert_eq!(parse(&["events.redb", "--other"]), None);
}
