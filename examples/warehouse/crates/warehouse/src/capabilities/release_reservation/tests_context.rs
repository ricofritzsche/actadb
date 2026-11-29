use actadb::EventRecord;

use super::context::ReleaseReservationContext;
use super::kept_context::KeptContext;
use super::{ReleaseReservationError, ReservationId};

pub(super) const RECEIPT: &[u8] = &[
    0x84, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xA8, 0x71, 0x75, 0x61, 0x6E, 0x74, 0x69,
    0x74, 0x79, 0x05, 0xA9, 0x72, 0x65, 0x66, 0x65, 0x72, 0x65, 0x6E, 0x63, 0x65, 0xA4, 0x50, 0x4F,
    0x2D, 0x31, 0xAB, 0x6F, 0x63, 0x63, 0x75, 0x72, 0x72, 0x65, 0x64, 0x5F, 0x61, 0x74, 0xCD, 0x03,
    0xE8,
];
pub(super) const RESERVATION: &[u8] = &[
    0x85, 0xAE, 0x72, 0x65, 0x73, 0x65, 0x72, 0x76, 0x61, 0x74, 0x69, 0x6F, 0x6E, 0x5F, 0x69, 0x64,
    0xA4, 0x69, 0x64, 0x2D, 0x31, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xA8, 0x71, 0x75,
    0x61, 0x6E, 0x74, 0x69, 0x74, 0x79, 0x03, 0xA9, 0x6F, 0x72, 0x64, 0x65, 0x72, 0x5F, 0x72, 0x65,
    0x66, 0xA4, 0x53, 0x4F, 0x2D, 0x31, 0xAB, 0x6F, 0x63, 0x63, 0x75, 0x72, 0x72, 0x65, 0x64, 0x5F,
    0x61, 0x74, 0xCD, 0x03, 0xE8,
];
pub(super) const RELEASE: &[u8] = &[
    0x84, 0xAE, 0x72, 0x65, 0x73, 0x65, 0x72, 0x76, 0x61, 0x74, 0x69, 0x6F, 0x6E, 0x5F, 0x69, 0x64,
    0xA4, 0x69, 0x64, 0x2D, 0x31, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xA8, 0x71, 0x75,
    0x61, 0x6E, 0x74, 0x69, 0x74, 0x79, 0x03, 0xAB, 0x6F, 0x63, 0x63, 0x75, 0x72, 0x72, 0x65, 0x64,
    0x5F, 0x61, 0x74, 0xCD, 0x03, 0xE8,
];

pub(super) fn record(position: u64, event_type: &str, payload: &[u8]) -> EventRecord {
    EventRecord {
        position,
        recorded_at: 1000,
        event_type: event_type.to_owned(),
        payload: payload.to_vec(),
    }
}

/// The context of one reservation after one read of all records.
fn fold(
    records: &[EventRecord],
    reservation_id: &ReservationId,
) -> Result<ReleaseReservationContext, ReleaseReservationError> {
    let mut kept = KeptContext::default();
    kept.add(records)?;
    Ok(kept.context(reservation_id))
}

#[test]
fn no_records_give_not_found() {
    assert_eq!(
        fold(&[], &ReservationId("id-1".to_owned())).unwrap(),
        ReleaseReservationContext::NotFound
    );
}

#[test]
fn reservation_gives_open_for_id_one_and_not_found_for_id_two() {
    let records = [record(1, "StockReserved", RESERVATION)];
    assert_eq!(
        fold(&records, &ReservationId("id-1".to_owned())).unwrap(),
        ReleaseReservationContext::Open {
            sku: "A-1".to_owned(),
            quantity: 3,
        }
    );
    assert_eq!(
        fold(&records, &ReservationId("id-2".to_owned())).unwrap(),
        ReleaseReservationContext::NotFound
    );
}

#[test]
fn reservation_then_issue_gives_issued() {
    let records = [
        record(1, "StockReserved", RESERVATION),
        record(2, "GoodsIssued", RELEASE),
    ];
    assert_eq!(
        fold(&records, &ReservationId("id-1".to_owned())).unwrap(),
        ReleaseReservationContext::Issued
    );
}

#[test]
fn reservation_then_release_gives_released_and_ignores_other_reservations() {
    let records = [
        record(1, "StockReserved", RESERVATION),
        record(2, "ReservationReleased", RELEASE),
    ];
    assert_eq!(
        fold(&records, &ReservationId("id-1".to_owned())).unwrap(),
        ReleaseReservationContext::Released
    );
    assert_eq!(
        fold(&records, &ReservationId("id-2".to_owned())).unwrap(),
        ReleaseReservationContext::NotFound
    );
}

#[test]
fn nil_reservation_payload_reports_stored_position() {
    assert!(matches!(
        fold(
            &[record(7, "StockReserved", &[0xC0])],
            &ReservationId("id-1".to_owned())
        ),
        Err(ReleaseReservationError::StoredPayload { position: 7, .. })
    ));
}

#[test]
fn unexpected_event_reports_position_and_type() {
    assert!(matches!(
        fold(&[record(9, "X", &[0xC0])], &ReservationId("id-1".to_owned())),
        Err(ReleaseReservationError::UnexpectedEventType { position: 9, event_type }) if event_type == "X"
    ));
}
