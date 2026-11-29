use actadb::EventRecord;

use crate::record_line::record_line;

#[test]
fn map_keeps_stored_field_order() {
    let record = EventRecord {
        position: 1,
        recorded_at: 2000,
        event_type: "A".into(),
        payload: vec![0x82, 0xA1, 0x62, 0x01, 0xA1, 0x61, 0x02],
    };
    assert_eq!(record_line(&record), "1\t2000\tA\t{\"b\":1,\"a\":2}");
}

#[test]
fn negative_number_keeps_its_sign() {
    let record = EventRecord {
        position: 7,
        recorded_at: 2000,
        event_type: "B".into(),
        payload: vec![0x81, 0xA1, 0x6E, 0xFD],
    };
    assert_eq!(record_line(&record), "7\t2000\tB\t{\"n\":-3}");
}

#[test]
fn invalid_messagepack_becomes_lower_case_hex() {
    let record = EventRecord {
        position: 2,
        recorded_at: 2000,
        event_type: "X".into(),
        payload: vec![0xC1],
    };
    assert_eq!(record_line(&record), "2\t2000\tX\thex:c1");
}

#[test]
fn text_becomes_text() {
    let record = EventRecord {
        position: 3,
        recorded_at: 2000,
        event_type: "T".into(),
        payload: b"drill".to_vec(),
    };
    assert_eq!(record_line(&record), "3\t2000\tT\ttext:drill");
}

#[test]
fn json_written_as_text_becomes_text() {
    let record = EventRecord {
        position: 4,
        recorded_at: 2000,
        event_type: "J".into(),
        payload: br#"{"tool":"drill"}"#.to_vec(),
    };
    assert_eq!(
        record_line(&record),
        "4\t2000\tJ\ttext:{\"tool\":\"drill\"}"
    );
}

#[test]
fn text_with_a_tab_becomes_hex() {
    let record = EventRecord {
        position: 5,
        recorded_at: 2000,
        event_type: "C".into(),
        payload: b"a\tb".to_vec(),
    };
    assert_eq!(record_line(&record), "5\t2000\tC\thex:610962");
}

#[test]
fn empty_payload_becomes_hex() {
    let record = EventRecord {
        position: 6,
        recorded_at: 2000,
        event_type: "E".into(),
        payload: Vec::new(),
    };
    assert_eq!(record_line(&record), "6\t2000\tE\thex:");
}
