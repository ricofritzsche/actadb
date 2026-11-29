use crate::{adjust_stock::response::stock_adjustment_response, test_support::TestRouter};
use axum::{
    body::{Body, to_bytes},
    http::Request,
    response::IntoResponse,
};
use warehouse::capabilities::adjust_stock::StockAdjustment;

async fn receive(router: &TestRouter) {
    let (status, _) = router
        .post_json(
            "/goods-receipts",
            r#"{"sku":"A-1","quantity":5,"reference":"PO-1"}"#,
        )
        .await;
    assert_eq!(status, 201);
}

async fn adjust(router: &TestRouter) {
    let (status, body) = router
        .post_json(
            "/stock-adjustments",
            r#"{"sku":"A-1","counted_quantity":2,"reason":"damage"}"#,
        )
        .await;
    assert_eq!(status, 201);
    assert_eq!(body, r#"{"result":"adjusted"}"#);
}

#[tokio::test]
async fn adjustment_returns_201_with_exact_body_and_updates_stock_levels() {
    let router = TestRouter::new();
    receive(&router).await;
    adjust(&router).await;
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
async fn unknown_adjustment_reason_returns_422() {
    let router = TestRouter::new();
    let (status, _) = router
        .post_json(
            "/stock-adjustments",
            r#"{"sku":"A-1","counted_quantity":2,"reason":"lost"}"#,
        )
        .await;
    assert_eq!(status, 422);
}

#[tokio::test]
async fn missing_counted_quantity_returns_422() {
    let router = TestRouter::new();
    let (status, _) = router
        .post_json("/stock-adjustments", r#"{"sku":"A-1","reason":"damage"}"#)
        .await;
    assert_eq!(status, 422);
}

#[tokio::test]
async fn adjustment_below_reservation_rejects_issue_with_409_and_keeps_reservation() {
    let router = TestRouter::new();
    receive(&router).await;
    let (status, body) = router
        .post_json(
            "/stock-reservations",
            r#"{"sku":"A-1","quantity":3,"order_ref":"SO-1"}"#,
        )
        .await;
    assert_eq!(status, 201);
    assert_eq!(body, r#"{"result":"reserved","reservation_id":"id-1"}"#);
    adjust(&router).await;
    let (status, body) = router
        .post_json("/goods-issues", r#"{"reservation_id":"id-1"}"#)
        .await;
    assert_eq!(status, 409);
    assert_eq!(
        body,
        r#"{"result":"rejected","reason":"insufficient_stock"}"#
    );
    let request = Request::builder()
        .uri("/stock-levels")
        .body(Body::empty())
        .unwrap();
    let (status, body) = router.request(request).await;
    assert_eq!(status, 200);
    assert_eq!(
        body,
        r#"{"items":[{"sku":"A-1","on_hand":2,"reserved":3,"available":0}]}"#
    );
}

#[tokio::test]
async fn not_processed_maps_to_503_with_exact_body() {
    let _router = TestRouter::new();
    let response = stock_adjustment_response(StockAdjustment::NotProcessed).into_response();
    assert_eq!(response.status(), 503);
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(bytes.as_ref(), br#"{"result":"not_processed"}"#);
}
