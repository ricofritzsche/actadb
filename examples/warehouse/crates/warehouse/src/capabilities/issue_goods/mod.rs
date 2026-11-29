mod command;
mod context;
mod events;
mod goods_issue;
mod goods_issue_rejection;
#[expect(
    clippy::module_inception,
    reason = "the main file of a folder carries the folder name"
)]
mod issue_goods;
mod issue_goods_error;
mod kept_context;
mod process;
mod reservation_id;

pub use command::IssueGoods;
pub use goods_issue::GoodsIssue;
pub use goods_issue_rejection::GoodsIssueRejection;
pub use issue_goods_error::IssueGoodsError;
pub(crate) use kept_context::KeptContext;
pub use process::process_issue_goods;
pub use reservation_id::ReservationId;

#[cfg(test)]
mod tests_calculation;
#[cfg(test)]
mod tests_conflict;
#[cfg(test)]
mod tests_context;
#[cfg(test)]
mod tests_kept_context;
#[cfg(test)]
mod tests_process;
#[cfg(test)]
mod tests_token;
