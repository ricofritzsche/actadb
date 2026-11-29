use super::GoodsIssueRejection;

#[derive(Debug, PartialEq, Eq)]
pub enum GoodsIssue {
    Issued,
    Rejected(GoodsIssueRejection),
    NotProcessed,
}
