use std::collections::BTreeMap;

use actadb::{EventRecord, Query};

use super::events::{
    GOODS_ISSUED, GOODS_RECEIVED, GoodsIssued, GoodsReceived, RESERVATION_RELEASED,
    ReservationReleased, STOCK_ADJUSTED, STOCK_RESERVED, StockAdjusted, StockReserved,
};
use super::{IssueGoodsError, ReservationId};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum IssueGoodsContext {
    NotFound,
    Open {
        sku: String,
        quantity: u32,
        on_hand: i64,
    },
    Issued,
    Released,
}

/// Names the events read by the fold; does not query the store.
pub(super) fn query() -> Query {
    Query::event_types([
        STOCK_RESERVED,
        GOODS_ISSUED,
        RESERVATION_RELEASED,
        GOODS_RECEIVED,
        STOCK_ADJUSTED,
    ])
}

/// Computes the state of one reservation from records; performs no I/O.
pub(super) fn fold(
    records: &[EventRecord],
    reservation_id: &ReservationId,
) -> Result<IssueGoodsContext, IssueGoodsError> {
    let mut on_hand = BTreeMap::<String, i64>::new();
    let mut reservation = None;
    let mut terminal = None;
    for record in records {
        let decode_error = |error: rmp_serde::decode::Error| IssueGoodsError::StoredPayload {
            position: record.position,
            message: error.to_string(),
        };
        match record.event_type.as_str() {
            STOCK_RESERVED => {
                let event: StockReserved =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                if event.reservation_id == reservation_id.0 {
                    reservation = Some((event.sku, event.quantity));
                }
            }
            GOODS_ISSUED => {
                let event: GoodsIssued =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                *on_hand.entry(event.sku).or_default() -= i64::from(event.quantity);
                if event.reservation_id == reservation_id.0 {
                    terminal = Some(IssueGoodsContext::Issued);
                }
            }
            RESERVATION_RELEASED => {
                let event: ReservationReleased =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                if event.reservation_id == reservation_id.0 {
                    terminal = Some(IssueGoodsContext::Released);
                }
            }
            GOODS_RECEIVED => {
                let event: GoodsReceived =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                *on_hand.entry(event.sku).or_default() += i64::from(event.quantity);
            }
            STOCK_ADJUSTED => {
                let event: StockAdjusted =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                *on_hand.entry(event.sku).or_default() += event.difference;
            }
            _ => {
                return Err(IssueGoodsError::UnexpectedEventType {
                    position: record.position,
                    event_type: record.event_type.clone(),
                });
            }
        }
    }
    Ok(match reservation {
        None => IssueGoodsContext::NotFound,
        Some((sku, quantity)) => {
            let on_hand = on_hand.get(&sku).copied().unwrap_or(0);
            terminal.unwrap_or(IssueGoodsContext::Open {
                sku,
                quantity,
                on_hand,
            })
        }
    })
}
