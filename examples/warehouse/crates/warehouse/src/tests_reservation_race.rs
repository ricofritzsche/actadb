use std::thread;

use actadb::{Commit, Event, Query};
use providers::{BarrierClock, SequenceSource};

use crate::Warehouse;
use crate::capabilities::{issue_goods, release_reservation};

const RECEIPT: &[u8] = &[
    0x84, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xA8, 0x71, 0x75, 0x61, 0x6E, 0x74, 0x69,
    0x74, 0x79, 0x05, 0xA9, 0x72, 0x65, 0x66, 0x65, 0x72, 0x65, 0x6E, 0x63, 0x65, 0xA4, 0x50, 0x4F,
    0x2D, 0x31, 0xAB, 0x6F, 0x63, 0x63, 0x75, 0x72, 0x72, 0x65, 0x64, 0x5F, 0x61, 0x74, 0xCD, 0x03,
    0xE8,
];
const RESERVATION: &[u8] = &[
    0x85, 0xAE, 0x72, 0x65, 0x73, 0x65, 0x72, 0x76, 0x61, 0x74, 0x69, 0x6F, 0x6E, 0x5F, 0x69, 0x64,
    0xA4, 0x69, 0x64, 0x2D, 0x31, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xA8, 0x71, 0x75,
    0x61, 0x6E, 0x74, 0x69, 0x74, 0x79, 0x03, 0xA9, 0x6F, 0x72, 0x64, 0x65, 0x72, 0x5F, 0x72, 0x65,
    0x66, 0xA4, 0x53, 0x4F, 0x2D, 0x31, 0xAB, 0x6F, 0x63, 0x63, 0x75, 0x72, 0x72, 0x65, 0x64, 0x5F,
    0x61, 0x74, 0xCD, 0x03, 0xE8,
];

#[test]
fn issue_and_release_of_one_reservation_store_exactly_one_terminal_event() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("events.redb");
    let warehouse =
        Warehouse::open(&path, BarrierClock::new(2, 1000), SequenceSource::new()).unwrap();
    assert_eq!(
        warehouse
            .store
            .append(
                vec![
                    Event {
                        event_type: "GoodsReceived".to_owned(),
                        payload: RECEIPT.to_vec()
                    },
                    Event {
                        event_type: "StockReserved".to_owned(),
                        payload: RESERVATION.to_vec()
                    },
                ],
                None
            )
            .unwrap(),
        Commit::Appended {
            first_position: 1,
            last_position: 2
        }
    );
    let (issue, release) = thread::scope(|scope| {
        let issue = scope.spawn(|| {
            issue_goods::process_issue_goods(
                issue_goods::IssueGoods {
                    reservation_id: issue_goods::ReservationId("id-1".to_owned()),
                },
                &warehouse,
            )
            .unwrap()
        });
        let release = scope.spawn(|| {
            release_reservation::process_release_reservation(
                release_reservation::ReleaseReservation {
                    reservation_id: release_reservation::ReservationId("id-1".to_owned()),
                },
                &warehouse,
            )
            .unwrap()
        });
        (issue.join().unwrap(), release.join().unwrap())
    });
    let issues = warehouse
        .store
        .query(&Query::event_types(["GoodsIssued"]))
        .unwrap();
    let releases = warehouse
        .store
        .query(&Query::event_types(["ReservationReleased"]))
        .unwrap();
    match (issue, release) {
        (
            issue_goods::GoodsIssue::Issued,
            release_reservation::ReservationRelease::Rejected(
                release_reservation::ReservationReleaseRejection::AlreadyIssued,
            ),
        ) => {
            assert_eq!(issues.records.len(), 1);
            assert_eq!(releases.records.len(), 0);
        }
        (
            issue_goods::GoodsIssue::Rejected(issue_goods::GoodsIssueRejection::AlreadyReleased),
            release_reservation::ReservationRelease::Released,
        ) => {
            assert_eq!(issues.records.len(), 0);
            assert_eq!(releases.records.len(), 1);
        }
        results => panic!("unexpected issue/release results: {results:?}"),
    }
}
