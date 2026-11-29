use super::adjust_stock::adjust_stock;
use super::context::AdjustStockContext;
use super::{AdjustStock, AdjustmentReason, StockAdjustment};

fn command(counted_quantity: u32, reason: AdjustmentReason) -> AdjustStock {
    AdjustStock {
        sku: "A-1".to_owned(),
        counted_quantity,
        reason,
    }
}

#[test]
fn count_two_from_five_stores_one_complete_damage_event() {
    let (result, events) = adjust_stock(
        &command(2, AdjustmentReason::Damage),
        &AdjustStockContext { on_hand: 5 },
        1000,
    );
    assert_eq!(result, StockAdjustment::Adjusted);
    assert_eq!(events.len(), 1);
    let event = &events[0];
    assert_eq!(event.sku, "A-1");
    assert_eq!(event.counted_quantity, 2);
    assert_eq!(event.difference, -3);
    assert_eq!(event.reason, "damage");
    assert_eq!(event.occurred_at, 1000);
}

#[test]
fn equal_count_still_stores_one_event_with_zero_difference() {
    let (result, events) = adjust_stock(
        &command(2, AdjustmentReason::Damage),
        &AdjustStockContext { on_hand: 2 },
        1000,
    );
    assert_eq!(result, StockAdjustment::Adjusted);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].difference, 0);
}

#[test]
fn count_four_from_zero_stores_positive_count_error() {
    let (_, events) = adjust_stock(
        &command(4, AdjustmentReason::CountError),
        &AdjustStockContext { on_hand: 0 },
        1000,
    );
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].difference, 4);
    assert_eq!(events[0].reason, "count_error");
}

#[test]
fn theft_reason_is_stored_as_theft() {
    let (_, events) = adjust_stock(
        &command(2, AdjustmentReason::Theft),
        &AdjustStockContext { on_hand: 5 },
        1000,
    );
    assert_eq!(events[0].reason, "theft");
}
