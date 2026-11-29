use actadb::{Commit, Event};

use crate::Warehouse;

use super::events::{GOODS_RECEIVED, GoodsReceived};
use super::{GoodsReceipt, ReceiveGoods, ReceiveGoodsError};

/// Stores one goods receipt using the clock; does not read stock or validate caller text.
pub fn process_receive_goods(
    command: ReceiveGoods,
    warehouse: &Warehouse,
) -> Result<GoodsReceipt, ReceiveGoodsError> {
    let occurred_at = warehouse.clock.now_ms();
    let event = GoodsReceived {
        sku: command.sku,
        quantity: command.quantity.get(),
        reference: command.reference,
        occurred_at,
    };
    let payload = rmp_serde::to_vec_named(&event)
        .map_err(|error| ReceiveGoodsError::Payload(error.to_string()))?;
    let commit = warehouse
        .store
        .append(
            vec![Event {
                event_type: GOODS_RECEIVED.to_owned(),
                payload,
            }],
            None,
        )
        .map_err(ReceiveGoodsError::Store)?;
    match commit {
        Commit::Appended { .. } => Ok(GoodsReceipt::Received),
        Commit::Conflict => Err(ReceiveGoodsError::ConflictWithoutToken),
    }
}
