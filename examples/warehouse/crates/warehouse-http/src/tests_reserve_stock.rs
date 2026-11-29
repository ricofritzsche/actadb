use axum::{
    body::{Body, to_bytes},
    http::Request,
    response::IntoResponse,
};
use warehouse::capabilities::reserve_stock::StockReservation;

use crate::{reserve_stock::response::stock_reservation_response, test_support::TestRouter};

async fn receive_reserve_and_read(router: &TestRouter) {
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
    let request = Request::builder()
        .uri("/stock-levels")
        .body(Body::empty())
        .unwrap();
    let (status, body) = router.request(request).await;
    assert_eq!(status, 200);
    assert_eq!(
        body,
        r#"{"items":[{"sku":"A-1","on_hand":5,"reserved":3,"available":2}]}"#
    );
}

#[tokio::test]
async fn receipt_then_reservation_returns_201_with_id_and_updates_stock_levels() {
    let router = TestRouter::new();
    receive_reserve_and_read(&router).await;
}

#[tokio::test]
async fn second_reservation_returns_409_and_leaves_stock_levels_unchanged() {
    let router = TestRouter::new();
    receive_reserve_and_read(&router).await;
    let (status, body) = router
        .post_json(
            "/stock-reservations",
            r#"{"sku":"A-1","quantity":3,"order_ref":"SO-1"}"#,
        )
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
        r#"{"items":[{"sku":"A-1","on_hand":5,"reserved":3,"available":2}]}"#
    );
}

#[tokio::test]
async fn zero_reservation_quantity_returns_422() {
    let router = TestRouter::new();
    let (status, _) = router
        .post_json(
            "/stock-reservations",
            r#"{"sku":"A-1","quantity":0,"order_ref":"SO-1"}"#,
        )
        .await;
    assert_eq!(status, 422);
}

#[tokio::test]
async fn not_processed_maps_to_503_with_exact_body() {
    let response = stock_reservation_response(StockReservation::NotProcessed).into_response();
    assert_eq!(response.status(), 503);
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(bytes.as_ref(), br#"{"result":"not_processed"}"#);
}
