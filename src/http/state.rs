use std::sync::Arc;

use crate::application::bengkel_service::BengkelService;


#[derive(Clone)]
pub struct AppState {
    pub bengkel: Arc<BengkelService>,
}