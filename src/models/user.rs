#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: u64,
    pub username: String,
    pub email: String,
    pub role: String,
}

use std::sync::{Arc, RwLock};

use crate::db::repo;
use crate::db::DbPool;

#[derive(Clone)]
pub struct UserStore {
    data: Arc<RwLock<Vec<User>>>,
}

impl Default for UserStore {
    fn default() -> Self {
        Self::new()
    }
}

impl UserStore {
    pub fn new() -> Self {
        let initial = vec![
            User {
                id: 1,
                username: "admin".to_string(),
                email: "admin@portfolio.local".to_string(),
                role: "admin".to_string(),
            },
            User {
                id: 2,
                username: "developer".to_string(),
                email: "dev@portfolio.local".to_string(),
                role: "member".to_string(),
            },
        ];
        Self {
            data: Arc::new(RwLock::new(initial)),
        }
    }

    pub async fn from_db(db: &DbPool) -> Self {
        let store = Self::new();
        if let Some(pool) = db.pg() {
            match repo::load_users(pool).await {
                Ok(rows) if !rows.is_empty() => {
                    *store.data.write().unwrap() = rows;
                }
                Ok(_) => {}
                Err(err) => {
                    tracing::warn!(error = %err, "failed to load users from PostgreSQL; keeping defaults");
                }
            }
        }
        store
    }

    pub fn find_all(&self) -> Vec<User> {
        self.data.read().unwrap().clone()
    }

    pub fn find_by_id(&self, id: u64) -> Option<User> {
        self.data
            .read()
            .unwrap()
            .iter()
            .find(|u| u.id == id)
            .cloned()
    }
}
