use axum::{
    body::{Body, to_bytes},
    http::Request,
    response::IntoResponse,
};
use warehouse::capabilities::release_reservation::ReservationRelease;

use crate::{
    release_reservation::response::reservation_release_response, test_support::TestRouter,
};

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
async fn release_returns_201_and_restores_five_available() {
    let router = TestRouter::new();
    receive_and_reserve(&router).await;
    let (status, body) = router
        .post_json("/reservation-releases", r#"{"reservation_id":"id-1"}"#)
        .await;
    assert_eq!(status, 201);
    assert_eq!(body, r#"{"result":"released"}"#);
    let request = Request::builder()
        .uri("/stock-levels")
        .body(Body::empty())
        .unwrap();
    let (status, body) = router.request(request).await;
    assert_eq!(status, 200);
    assert_eq!(
        body,
        r#"{"items":[{"sku":"A-1","on_hand":5,"reserved":0,"available":5}]}"#
    );
}

#[tokio::test]
async fn repeated_release_and_subsequent_issue_return_409_already_released() {
    let router = TestRouter::new();
    receive_and_reserve(&router).await;
    let (status, body) = router
        .post_json("/reservation-releases", r#"{"reservation_id":"id-1"}"#)
        .await;
    assert_eq!(status, 201);
    assert_eq!(body, r#"{"result":"released"}"#);
    let (status, body) = router
        .post_json("/reservation-releases", r#"{"reservation_id":"id-1"}"#)
        .await;
    assert_eq!(status, 409);
    assert_eq!(body, r#"{"result":"rejected","reason":"already_released"}"#);
    let (status, body) = router
        .post_json("/goods-issues", r#"{"reservation_id":"id-1"}"#)
        .await;
    assert_eq!(status, 409);
    assert_eq!(body, r#"{"result":"rejected","reason":"already_released"}"#);
}

#[tokio::test]
async fn issued_reservation_returns_409_already_issued() {
    let router = TestRouter::new();
    receive_and_reserve(&router).await;
    let (status, body) = router
        .post_json("/goods-issues", r#"{"reservation_id":"id-1"}"#)
        .await;
    assert_eq!(status, 201);
    assert_eq!(body, r#"{"result":"issued"}"#);
    let (status, body) = router
        .post_json("/reservation-releases", r#"{"reservation_id":"id-1"}"#)
        .await;
    assert_eq!(status, 409);
    assert_eq!(body, r#"{"result":"rejected","reason":"already_issued"}"#);
}

#[tokio::test]
async fn unknown_reservation_returns_409_reservation_not_found() {
    let router = TestRouter::new();
    receive_and_reserve(&router).await;
    let (status, body) = router
        .post_json("/reservation-releases", r#"{"reservation_id":"id-9"}"#)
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
    let response = reservation_release_response(ReservationRelease::NotProcessed).into_response();
    assert_eq!(response.status(), 503);
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(bytes.as_ref(), br#"{"result":"not_processed"}"#);
}
