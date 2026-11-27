use std::sync::Arc;

use crate::common::config::AppConfig;
use crate::domains::projects::ProjectStore;
use crate::domains::studio::{AuthStore, StudioStore};
use crate::domains::users::UserStore;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub projects: ProjectStore,
    pub users: UserStore,
    pub studio: StudioStore,
    pub auth: AuthStore,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config: Arc::new(config),
            projects: ProjectStore::new(),
            users: UserStore::new(),
            studio: StudioStore::new(),
            auth: AuthStore::new(),
        }
    }
}

