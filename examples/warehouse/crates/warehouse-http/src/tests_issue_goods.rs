use axum::{
    body::{Body, to_bytes},
    http::Request,
    response::IntoResponse,
};
use warehouse::capabilities::issue_goods::{GoodsIssue, GoodsIssueRejection};

use crate::{issue_goods::response::goods_issue_response, test_support::TestRouter};

async fn receive_and_reserve(router: &TestRouter) {
    let (status, _) = router
        .post_json(
            "/goods-receipts",
            r#"{"sku":"A-1","quantity":5,"reference":"PO-1"}"#,
        )
        .await;
    assert_eq!(status, 201);
    let (status, body) = router
        .post_json(
            "/stock-reservations",
            r#"{"sku":"A-1","quantity":3,"order_ref":"SO-1"}"#,
        )
        .await;
    assert_eq!(status, 201);
    assert_eq!(body, r#"{"result":"reserved","reservation_id":"id-1"}"#);
}

#[tokio::test]
async fn issue_returns_201_with_exact_body_and_updates_stock_levels() {
    let router = TestRouter::new();
    receive_and_reserve(&router).await;
    let (status, body) = router
        .post_json("/goods-issues", r#"{"reservation_id":"id-1"}"#)
        .await;
    assert_eq!(status, 201);
    assert_eq!(body, r#"{"result":"issued"}"#);
    let request = Request::builder()
        .uri("/stock-levels")
        .body(Body::empty())
        .unwrap();
    let (status, body) = router.request(request).await;
    assert_eq!(status, 200);
    assert_eq!(
        body,
        r#"{"items":[{"sku":"A-1","on_hand":2,"reserved":0,"available":2}]}"#
    );
}

#[tokio::test]
async fn repeated_issue_returns_409_with_already_issued_reason() {
    let router = TestRouter::new();
    receive_and_reserve(&router).await;
    let (status, body) = router
        .post_json("/goods-issues", r#"{"reservation_id":"id-1"}"#)
        .await;
    assert_eq!(status, 201);
    assert_eq!(body, r#"{"result":"issued"}"#);
    let (status, body) = router
        .post_json("/goods-issues", r#"{"reservation_id":"id-1"}"#)
        .await;
    assert_eq!(status, 409);
    assert_eq!(body, r#"{"result":"rejected","reason":"already_issued"}"#);
}

#[tokio::test]
async fn unknown_reservation_returns_409_with_reservation_not_found_reason() {
    let router = TestRouter::new();
    receive_and_reserve(&router).await;
    let (status, body) = router
        .post_json("/goods-issues", r#"{"reservation_id":"id-9"}"#)
        .await;
    assert_eq!(status, 409);
    assert_eq!(
        body,
        r#"{"result":"rejected","reason":"reservation_not_found"}"#
    );
}

#[tokio::test]
async fn not_processed_maps_to_503_with_exact_body() {
    let router = TestRouter::new();
    receive_and_reserve(&router).await;
    let response = goods_issue_response(GoodsIssue::NotProcessed).into_response();
    assert_eq!(response.status(), 503);
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(bytes.as_ref(), br#"{"result":"not_processed"}"#);
}

#[tokio::test]
async fn already_released_maps_to_409_with_exact_body() {
    let response = goods_issue_response(GoodsIssue::Rejected(GoodsIssueRejection::AlreadyReleased))
        .into_response();
    assert_eq!(response.status(), 409);
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(
        bytes.as_ref(),
        br#"{"result":"rejected","reason":"already_released"}"#
    );
}

#[tokio::test]
async fn insufficient_stock_maps_to_409_with_exact_body() {
    let response =
        goods_issue_response(GoodsIssue::Rejected(GoodsIssueRejection::InsufficientStock))
            .into_response();
    assert_eq!(response.status(), 409);
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(
        bytes.as_ref(),
        br#"{"result":"rejected","reason":"insufficient_stock"}"#
    );
}
