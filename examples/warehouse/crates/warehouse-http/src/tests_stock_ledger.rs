use axum::{body::Body, http::Request};

use crate::test_support::TestRouter;

async fn seed_movements(router: &TestRouter) {
    let requests = [
        (
            "/goods-receipts",
            r#"{"sku":"A-1","quantity":5,"reference":"PO-1"}"#,
        ),
        (
            "/stock-reservations",
            r#"{"sku":"A-1","quantity":3,"order_ref":"SO-1"}"#,
        ),
        ("/goods-issues", r#"{"reservation_id":"id-1"}"#),
        (
            "/stock-adjustments",
            r#"{"sku":"A-1","counted_quantity":4,"reason":"count_error"}"#,
        ),
    ];
    for (path, body) in requests {
        let (status, _) = router.post_json(path, body).await;
        assert_eq!(status, 201);
    }
}

#[tokio::test]
async fn ledger_returns_200_with_receipt_issue_and_adjustment_in_order() {
    let router = TestRouter::new();
    seed_movements(&router).await;
    let request = Request::builder()
        .uri("/stock-ledger?sku=A-1")
        .body(Body::empty())
        .unwrap();
    let (status, body) = router.request(request).await;
    assert_eq!(status, 200);
    assert_eq!(
        body,
        r#"{"sku":"A-1","movements":[{"occurred_at":1000,"kind":"receipt","change":5,"balance":5},{"occurred_at":1000,"kind":"issue","change":-3,"balance":2},{"occurred_at":1000,"kind":"adjustment","change":2,"balance":4}]}"#
    );
}

#[tokio::test]
async fn ledger_returns_200_with_no_movements_for_unknown_item() {
    let router = TestRouter::new();
    seed_movements(&router).await;
    let request = Request::builder()
        .uri("/stock-ledger?sku=B-2")
        .body(Body::empty())
        .unwrap();
    let (status, body) = router.request(request).await;
    assert_eq!(status, 200);
    assert_eq!(body, r#"{"sku":"B-2","movements":[]}"#);
}

#[tokio::test]
async fn missing_sku_returns_extractor_status_400() {
    let router = TestRouter::new();
    let request = Request::builder()
        .uri("/stock-ledger")
        .body(Body::empty())
        .unwrap();
    let (status, _) = router.request(request).await;
    assert_eq!(status, 400);
}
