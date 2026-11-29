use actadb::{Commit, Event};

use crate::Warehouse;

use super::context::{fold, query};
use super::events::GOODS_ISSUED;
use super::issue_goods::issue_goods;
use super::{GoodsIssue, IssueGoods, IssueGoodsError};

/// Issues an open reservation with conditional append and bounded retry; does not issue partially.
pub fn process_issue_goods(
    command: IssueGoods,
    warehouse: &Warehouse,
) -> Result<GoodsIssue, IssueGoodsError> {
    for _attempt in 1..=warehouse.retry_attempts {
        let selection = warehouse
            .store
            .query(&query())
            .map_err(IssueGoodsError::Store)?;
        let context = fold(&selection.records, &command.reservation_id)?;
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
            Commit::Appended { .. } => {
                return Ok(result);
            }
            Commit::Conflict => continue,
        }
    }
    Ok(GoodsIssue::NotProcessed)
}
