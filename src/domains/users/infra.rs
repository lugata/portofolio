use super::domain::User;
use std::sync::{Arc, RwLock};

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

    pub fn find_all(&self) -> Vec<User> {
        self.data.read().unwrap().clone()
    }

    pub fn find_by_id(&self, id: u64) -> Option<User> {
        self.data.read().unwrap().iter().find(|u| u.id == id).cloned()
    }
}

