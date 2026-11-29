use std::sync::PoisonError;

use actadb::{Commit, Event};

use crate::Warehouse;

use super::context::query;
use super::events::GOODS_ISSUED;
use super::issue_goods::issue_goods;
use super::{GoodsIssue, IssueGoods, IssueGoodsError};

/// Issues an open reservation with conditional append and bounded retry; does not issue partially.
///
/// Kept context: the capability keeps what it built from the events between requests, reads
/// only the events after its checkpoint, and holds its lock from the read to the append.
pub fn process_issue_goods(
    command: IssueGoods,
    warehouse: &Warehouse,
) -> Result<GoodsIssue, IssueGoodsError> {
    let mut kept = warehouse
        .issue_goods
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    for _attempt in 1..=warehouse.retry_attempts {
        let selection = match &kept.checkpoint {
            None => warehouse.store.query(&query()),
            Some(checkpoint) => warehouse.store.query_after(checkpoint),
        }
        .map_err(IssueGoodsError::Store)?;
        kept.add(&selection.records)?;
        kept.checkpoint = Some(selection.checkpoint);
        let context = kept.context(&command.reservation_id);
        let occurred_at = warehouse.clock.now_ms();
        let (result, events) = issue_goods(&command, &context, occurred_at);
        if events.is_empty() {
            return Ok(result);
        }
        let events = events
            .iter()
            .map(|event| {
                let payload = rmp_serde::to_vec_named(event)
                    .map_err(|error| IssueGoodsError::Payload(error.to_string()))?;
                Ok(Event {
                    event_type: GOODS_ISSUED.to_owned(),
                    payload,
                })
            })
            .collect::<Result<Vec<_>, IssueGoodsError>>()?;
        match warehouse
            .store
            .append(events, Some(selection.token))
            .map_err(IssueGoodsError::Store)?
        {
            Commit::Appended { .. } => return Ok(result),
            Commit::Conflict => continue,
        }
    }
    Ok(GoodsIssue::NotProcessed)
}
