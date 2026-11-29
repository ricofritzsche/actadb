use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct IssueGoodsRequest {
    pub reservation_id: String,
}
