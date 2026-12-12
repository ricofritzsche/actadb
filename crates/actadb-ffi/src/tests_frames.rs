use actadb::{Event, EventRecord};

use crate::events_frame::read_events;
use crate::failure::Failure;
use crate::names_frame::read_names;
use crate::records_frame::write_records;

fn reason(failure: Failure) -> &'static str {
    match failure {
        Failure::InvalidInput(reason) => reason,
        Failure::Store(error) => panic!("unexpected store error: {error}"),
    }
}

#[test]
fn a_names_frame_holds_one_text_field_per_name() {
    let frame = [1, 0, 0, 0, b'A', 2, 0, 0, 0, b'B', b'C'];

    assert_eq!(read_names(&frame).unwrap(), ["A", "BC"]);
}

#[test]
fn an_empty_names_frame_holds_no_name() {
    assert_eq!(read_names(&[]).unwrap(), Vec::<String>::new());
}

#[test]
fn an_events_frame_holds_a_type_field_and_a_payload_field_per_event() {
    let frame = [
        1, 0, 0, 0, b'A', 2, 0, 0, 0, 7, 8, 1, 0, 0, 0, b'B', 0, 0, 0, 0,
    ];

    let expected = [
        Event {
            event_type: "A".to_string(),
            payload: vec![7, 8],
        },
        Event {
            event_type: "B".to_string(),
            payload: vec![],
        },
    ];
    assert_eq!(read_events(&frame).unwrap(), expected);
}

#[test]
fn a_frame_that_ends_inside_a_length_is_invalid_input() {
    assert_eq!(
        reason(read_names(&[1, 0]).unwrap_err()),
        "a frame ends inside a length"
    );
}

#[test]
fn a_frame_that_ends_inside_a_field_is_invalid_input() {
    let frame = [2, 0, 0, 0, b'A'];

    assert_eq!(
        reason(read_names(&frame).unwrap_err()),
        "a frame ends inside a field"
    );
}

#[test]
fn a_name_that_is_not_utf8_is_invalid_input() {
    let frame = [1, 0, 0, 0, 0xFF];

    assert_eq!(
        reason(read_names(&frame).unwrap_err()),
        "a text is not UTF-8"
    );
}

#[test]
fn an_event_without_its_payload_field_is_invalid_input() {
    let frame = [1, 0, 0, 0, b'A'];

    assert_eq!(
        reason(read_events(&frame).unwrap_err()),
        "a frame ends inside a length"
    );
}

#[test]
fn a_records_frame_matches_the_26_literal_bytes() {
    let record = EventRecord {
        position: 1,
        recorded_at: 2,
        event_type: "A".to_string(),
        payload: vec![0xFF],
    };

    let expected = [
        1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, b'A', 1, 0, 0, 0, 0xFF,
    ];
    assert_eq!(write_records(&[record]).unwrap(), expected);
}

#[test]
fn a_records_frame_without_records_is_empty() {
    assert_eq!(write_records(&[]).unwrap(), Vec::<u8>::new());
}
