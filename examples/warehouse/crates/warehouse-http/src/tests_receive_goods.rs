use warehouse::capabilities::stock_overview::{
    StockLevel, StockLevels, StockOverview, process_stock_overview,
};

use crate::test_support::TestRouter;

#[tokio::test]
async fn valid_receipt_returns_201_and_stores_five() {
    let router = TestRouter::new();
    let (status, body) = router
        .post_json(
            "/goods-receipts",
            r#"{"sku":"A-1","quantity":5,"reference":"PO-1"}"#,
        )
        .await;
    assert_eq!(status, 201);
    assert_eq!(body, r#"{"result":"received"}"#);
    assert_eq!(
        process_stock_overview(StockOverview, &router.warehouse).unwrap(),
        StockLevels {
            items: vec![StockLevel {
                sku: "A-1".to_owned(),
                on_hand: 5,
                reserved: 0,
                available: 5,
            }]
        },
    );
}

#[tokio::test]
async fn zero_quantity_returns_422_and_stores_nothing() {
    let router = TestRouter::new();
    let (status, _) = router
        .post_json(
            "/goods-receipts",
            r#"{"sku":"A-1","quantity":0,"reference":"PO-1"}"#,
        )
        .await;
    assert_eq!(status, 422);
    assert_eq!(
        process_stock_overview(StockOverview, &router.warehouse).unwrap(),
        StockLevels { items: vec![] },
    );
}

#[tokio::test]
async fn missing_reference_returns_422_and_stores_nothing() {
    let router = TestRouter::new();
    let (status, _) = router
        .post_json("/goods-receipts", r#"{"sku":"A-1","quantity":5}"#)
        .await;
    assert_eq!(status, 422);
    assert_eq!(
        process_stock_overview(StockOverview, &router.warehouse).unwrap(),
        StockLevels { items: vec![] },
    );
}

#[tokio::test]
async fn malformed_json_returns_400_and_stores_nothing() {
    let router = TestRouter::new();
    let (status, _) = router.post_json("/goods-receipts", "not json").await;
    assert_eq!(status, 400);
    assert_eq!(
        process_stock_overview(StockOverview, &router.warehouse).unwrap(),
        StockLevels { items: vec![] },
    );
}
