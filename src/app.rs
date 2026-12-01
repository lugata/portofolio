use std::sync::Arc;

use crate::config::Config;
use crate::db::DbPool;
use crate::endpoints::auth::AuthStore;
use crate::models::{ProjectStore, StudioStore, UserStore};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db: DbPool,
    pub projects: ProjectStore,
    pub users: UserStore,
    pub studio: StudioStore,
    pub auth: AuthStore,
}

impl Default for AppState {
    fn default() -> Self {
        Self::in_memory(Config::load())
    }
}

impl AppState {
    /// Connects to PostgreSQL via `sqlx::PgPool`, applies SQL migrations,
    /// and hydrates all portfolio stores (gracefully falling back to in-memory if unreachable).
    pub async fn connect(config: Config) -> Self {
        let db = DbPool::connect_and_migrate(config.pg_config()).await;
        let projects = ProjectStore::with_db(db.clone()).await;
        let users = UserStore::from_db(&db).await;
        let studio = StudioStore::with_db(db.clone()).await;
        Self {
            config: Arc::new(config),
            db,
            projects,
            users,
            studio,
            auth: AuthStore::new(),
        }
    }

    /// Pure in-memory state (used by deterministic integration & unit tests).
    pub fn in_memory(config: Config) -> Self {
        let db = DbPool::disabled();
        Self {
            config: Arc::new(config),
            db,
            projects: ProjectStore::new(),
            users: UserStore::new(),
            studio: StudioStore::new(),
            auth: AuthStore::new(),
        }
    }
}
