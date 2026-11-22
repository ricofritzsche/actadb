use super::encoding::{decode_record, encode_record};
use crate::{EventRecord, StoreError};

#[test]
fn encoding_matches_the_six_literal_bytes() -> Result<(), StoreError> {
    let record = EventRecord {
        position: 1,
        recorded_at: 2,
        event_type: "A".into(),
        payload: vec![0xFF],
    };
    assert_eq!(
        encode_record(&record)?,
        [0x01, 0x04, 0x01, 0x41, 0x01, 0xFF]
    );
    Ok(())
}

#[test]
fn decoding_the_six_literal_bytes_returns_the_record() -> Result<(), StoreError> {
    assert_eq!(
        decode_record(&[0x01, 0x04, 0x01, 0x41, 0x01, 0xFF])?,
        EventRecord {
            position: 1,
            recorded_at: 2,
            event_type: "A".into(),
            payload: vec![0xFF],
        }
    );
    Ok(())
}

#[test]
fn empty_and_300_byte_payloads_survive_encoding_and_decoding() -> Result<(), StoreError> {
    for payload in [vec![], vec![0xAB; 300]] {
        let record = EventRecord {
            position: 1,
            recorded_at: 2,
            event_type: "A".into(),
            payload,
        };
        assert_eq!(decode_record(&encode_record(&record)?)?, record);
    }
    Ok(())
}

#[test]
fn decoding_a_truncated_record_returns_an_encoding_error() {
    assert!(matches!(
        decode_record(&[0x01]),
        Err(StoreError::Encoding(_))
    ));
}
