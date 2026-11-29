use actadb::EventRecord;

use super::context::IssueGoodsContext;
use super::kept_context::KeptContext;
use super::{IssueGoodsError, ReservationId};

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
pub(super) const ISSUE: &[u8] = &[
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
) -> Result<IssueGoodsContext, IssueGoodsError> {
    let mut kept = KeptContext::default();
    kept.add(records)?;
    Ok(kept.context(reservation_id))
}

#[test]
fn no_records_give_not_found() {
    assert_eq!(
        fold(&[], &ReservationId("id-1".to_owned())).unwrap(),
        IssueGoodsContext::NotFound
    );
}

#[test]
fn reservation_gives_open_for_id_one_and_not_found_for_id_two() {
    let records = [record(1, "StockReserved", RESERVATION)];
    assert_eq!(
        fold(&records, &ReservationId("id-1".to_owned())).unwrap(),
        IssueGoodsContext::Open {
            sku: "A-1".to_owned(),
            quantity: 3,
            on_hand: 0,
        }
    );
    assert_eq!(
        fold(&records, &ReservationId("id-2".to_owned())).unwrap(),
        IssueGoodsContext::NotFound
    );
}

#[test]
fn reservation_then_issue_gives_issued_for_id_one_and_ignores_it_for_id_two() {
    let records = [
        record(1, "StockReserved", RESERVATION),
        record(2, "GoodsIssued", ISSUE),
    ];
    assert_eq!(
        fold(&records, &ReservationId("id-1".to_owned())).unwrap(),
        IssueGoodsContext::Issued
    );
    assert_eq!(
        fold(&records, &ReservationId("id-2".to_owned())).unwrap(),
        IssueGoodsContext::NotFound
    );
}

#[test]
fn nil_reservation_payload_reports_stored_position() {
    assert!(matches!(
        fold(
            &[record(7, "StockReserved", &[0xC0])],
            &ReservationId("id-1".to_owned())
        ),
        Err(IssueGoodsError::StoredPayload { position: 7, .. })
    ));
}

#[test]
fn unexpected_event_reports_position_and_type() {
    assert!(matches!(
        fold(&[record(9, "X", &[0xC0])], &ReservationId("id-1".to_owned())),
        Err(IssueGoodsError::UnexpectedEventType { position: 9, event_type }) if event_type == "X"
    ));
}

#[test]
fn reservation_then_release_gives_released() {
    let records = [
        record(1, "StockReserved", RESERVATION),
        record(2, "ReservationReleased", ISSUE),
    ];
    assert_eq!(
        fold(&records, &ReservationId("id-1".to_owned())).unwrap(),
        IssueGoodsContext::Released
    );
}

pub(super) const ADJUSTMENT: &[u8] = &[
    0x85, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xB0, 0x63, 0x6F, 0x75, 0x6E, 0x74, 0x65,
    0x64, 0x5F, 0x71, 0x75, 0x61, 0x6E, 0x74, 0x69, 0x74, 0x79, 0x02, 0xAA, 0x64, 0x69, 0x66, 0x66,
    0x65, 0x72, 0x65, 0x6E, 0x63, 0x65, 0xFD, 0xA6, 0x72, 0x65, 0x61, 0x73, 0x6F, 0x6E, 0xA6, 0x64,
    0x61, 0x6D, 0x61, 0x67, 0x65, 0xAB, 0x6F, 0x63, 0x63, 0x75, 0x72, 0x72, 0x65, 0x64, 0x5F, 0x61,
    0x74, 0xCD, 0x03, 0xE8,
];

#[test]
fn receipt_and_reservation_give_five_on_hand() {
    let records = [
        record(1, "GoodsReceived", RECEIPT),
        record(2, "StockReserved", RESERVATION),
    ];
    let context = fold(&records, &ReservationId("id-1".to_owned())).unwrap();
    assert_eq!(
        context,
        IssueGoodsContext::Open {
            sku: "A-1".to_owned(),
            quantity: 3,
            on_hand: 5
        }
    );
}

#[test]
fn receipt_reservation_and_adjustment_give_two_on_hand() {
    let records = [
        record(1, "GoodsReceived", RECEIPT),
        record(2, "StockReserved", RESERVATION),
        record(3, "StockAdjusted", ADJUSTMENT),
    ];
    let context = fold(&records, &ReservationId("id-1".to_owned())).unwrap();
    assert_eq!(
        context,
        IssueGoodsContext::Open {
            sku: "A-1".to_owned(),
            quantity: 3,
            on_hand: 2
        }
    );
}

#[test]
fn issue_for_another_reservation_reduces_on_hand_to_two() {
    let issue = super::events::GoodsIssued {
        reservation_id: "id-2".to_owned(),
        sku: "A-1".to_owned(),
        quantity: 3,
        occurred_at: 1000,
    };
    let payload = rmp_serde::to_vec_named(&issue).unwrap();
    let records = [
        record(1, "GoodsReceived", RECEIPT),
        record(2, "StockReserved", RESERVATION),
        record(3, "GoodsIssued", &payload),
    ];
    let context = fold(&records, &ReservationId("id-1".to_owned())).unwrap();
    assert_eq!(
        context,
        IssueGoodsContext::Open {
            sku: "A-1".to_owned(),
            quantity: 3,
            on_hand: 2
        }
    );
}
