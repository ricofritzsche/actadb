use axum::{body::Body, http::Request};

use crate::test_support::TestRouter;

#[tokio::test]
async fn unknown_root_returns_404() {
    let router = TestRouter::new();
    let request = Request::builder().uri("/").body(Body::empty()).unwrap();
    let (status, _) = router.request(request).await;
    assert_eq!(status, 404);
}
