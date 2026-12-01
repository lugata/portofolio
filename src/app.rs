use std::sync::Arc;
use std::time::Duration;

use crate::config::Config;
use crate::db::DbPool;
use crate::endpoints::auth::AuthStore;
use crate::models::copy::sanitize_ga_measurement_id;
use crate::models::{AnalyticsStore, ContactStore, ProjectStore, SiteCopy, StudioStore, UserStore};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db: DbPool,
    pub projects: ProjectStore,
    pub users: UserStore,
    pub studio: StudioStore,
    pub analytics: AnalyticsStore,
    pub contacts: ContactStore,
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
        let db = match config.database_url.as_deref() {
            Some(url) => DbPool::connect_url_and_migrate(url, Duration::from_secs(10)).await,
            None => DbPool::connect_and_migrate(config.pg_config()).await,
        };
        let projects = ProjectStore::with_db(db.clone()).await;
        let users = UserStore::from_db(&db).await;
        let studio = StudioStore::with_db(db.clone()).await;
        let analytics = AnalyticsStore::with_db(db.clone());
        let contacts = ContactStore::with_db(db.clone()).await;
        Self {
            config: Arc::new(config),
            db,
            projects,
            users,
            studio,
            analytics,
            contacts,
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
            analytics: AnalyticsStore::new(),
            contacts: ContactStore::new(),
            auth: AuthStore::new(),
        }
    }

    pub fn effective_ga_id(&self, copy: &SiteCopy) -> (Option<String>, &'static str) {
        if let Some(id) = copy.safe_ga_id() {
            return (Some(id), "manage-db");
        }
        if let Some(id) = sanitize_ga_measurement_id(&self.config.ga_measurement_id) {
            return (Some(id), "env");
        }
        (None, "unconfigured")
    }
}
