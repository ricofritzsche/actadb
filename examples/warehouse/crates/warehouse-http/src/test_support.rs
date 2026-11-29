use std::sync::Arc;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use providers::{FixedClock, SequenceSource};
use tempfile::TempDir;
use tower::ServiceExt;
use warehouse::Warehouse;

use crate::router::router;

pub(crate) struct TestRouter {
    router: Router,
    pub(crate) warehouse: Arc<Warehouse>,
    _directory: TempDir,
}

impl TestRouter {
    /// Opens a temporary warehouse and router; does not seed events.
    pub(crate) fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let warehouse = Arc::new(
            Warehouse::open(
                &directory.path().join("events.redb"),
                FixedClock(1000),
                SequenceSource::new(),
            )
            .unwrap(),
        );
        Self {
            router: router(Arc::clone(&warehouse)),
            warehouse,
            _directory: directory,
        }
    }

    /// Sends a JSON POST through the router; does not encode or alter the supplied body.
    pub(crate) async fn post_json(&self, path: &str, body: &str) -> (StatusCode, String) {
        let request = Request::builder()
            .method("POST")
            .uri(path)
            .header("content-type", "application/json")
            .body(Body::from(body.to_owned()))
            .unwrap();
        self.request(request).await
    }

    /// Sends one request through the router; does not use a network listener.
    pub(crate) async fn request(&self, request: Request<Body>) -> (StatusCode, String) {
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }
}
