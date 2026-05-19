use axum::Router;
use common::HttpPresenter;
use std::sync::Arc;

pub struct HouseHttpPresenter;

impl HouseHttpPresenter {
    pub fn new() -> Self {
        Self
    }
}

impl HttpPresenter for HouseHttpPresenter {
    fn router(self: Arc<Self>) -> Router {
        Router::new().with_state(self)
    }
}
