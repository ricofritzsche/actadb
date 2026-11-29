use axum::{body::Body, http::Request};

use crate::test_support::TestRouter;

#[tokio::test]
async fn new_warehouse_returns_200_with_empty_items() {
    let router = TestRouter::new();
    let request = Request::builder()
        .uri("/stock-levels")
        .body(Body::empty())
        .unwrap();
    let (status, body) = router.request(request).await;
    assert_eq!(status, 200);
    assert_eq!(body, r#"{"items":[]}"#);
}

#[tokio::test]
async fn receipts_return_200_with_summed_items_in_capability_order() {
    let router = TestRouter::new();
    for body in [
        r#"{"sku":"B-2","quantity":3,"reference":"PO-1"}"#,
        r#"{"sku":"A-1","quantity":5,"reference":"PO-2"}"#,
        r#"{"sku":"A-1","quantity":2,"reference":"PO-3"}"#,
    ] {
        let (status, _) = router.post_json("/goods-receipts", body).await;
        assert_eq!(status, 201);
    }
    let request = Request::builder()
        .uri("/stock-levels")
        .body(Body::empty())
        .unwrap();
    let (status, body) = router.request(request).await;
    assert_eq!(status, 200);
    assert_eq!(
        body,
        r#"{"items":[{"sku":"A-1","on_hand":7,"reserved":0,"available":7},{"sku":"B-2","on_hand":3,"reserved":0,"available":3}]}"#
    );
}
