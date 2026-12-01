#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use crate::db::{repo, DbPool};
use crate::models::analytics::now_utc_timestamp;
use crate::models::escape_json;

const MAX_IN_MEMORY_MESSAGES: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactMessage {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub message: String,
    pub is_read: bool,
    pub created_at: String,
}

impl ContactMessage {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"id":{},"name":"{}","email":"{}","message":"{}","is_read":{},"created_at":"{}"}}"#,
            self.id,
            escape_json(&self.name),
            escape_json(&self.email),
            escape_json(&self.message),
            self.is_read,
            escape_json(&self.created_at),
        )
    }
}

pub fn contact_list_to_json(messages: &[ContactMessage]) -> String {
    let unread_count = messages.iter().filter(|m| !m.is_read).count();
    let items: Vec<String> = messages.iter().map(ContactMessage::to_json).collect();
    format!(
        r#"{{"unread_count":{},"total":{},"messages":[{}]}}"#,
        unread_count,
        messages.len(),
        items.join(",")
    )
}

pub fn sanitize_contact_email(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if !(3..=160).contains(&trimmed.len())
        || trimmed.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return None;
    }
    let (local, domain) = trimmed.split_once('@')?;
    if local.is_empty()
        || domain.contains('@')
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
    {
        return None;
    }
    Some(trimmed.to_string())
}

pub fn sanitize_contact_text(raw: &str, max_chars: usize) -> String {
    raw.trim()
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'))
        .take(max_chars)
        .collect::<String>()
        .trim()
        .to_string()
}

#[derive(Clone)]
pub struct ContactStore {
    inner: Arc<RwLock<Vec<ContactMessage>>>,
    next_id: Arc<AtomicU64>,
    db: DbPool,
}

impl Default for ContactStore {
    fn default() -> Self {
        Self::new()
    }
}

impl ContactStore {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(Vec::new())),
            next_id: Arc::new(AtomicU64::new(1)),
            db: DbPool::disabled(),
        }
    }

    pub async fn with_db(db: DbPool) -> Self {
        if let Some(pool) = db.pg() {
            match repo::load_contact_messages(pool).await {
                Ok(rows) => {
                    let max_id = rows.iter().map(|m| m.id).max().unwrap_or(0);
                    return Self {
                        inner: Arc::new(RwLock::new(rows)),
                        next_id: Arc::new(AtomicU64::new(max_id + 1)),
                        db,
                    };
                }
                Err(err) => {
                    tracing::warn!(error = %err, "failed to load contact_messages from PostgreSQL");
                }
            }
        }
        Self {
            inner: Arc::new(RwLock::new(Vec::new())),
            next_id: Arc::new(AtomicU64::new(1)),
            db,
        }
    }

    pub async fn add(&self, name: &str, email: &str, message: &str) -> ContactMessage {
        let created_at = now_utc_timestamp();
        let saved = if let Some(pool) = self.db.pg() {
            match repo::insert_contact_message(pool, name, email, message, &created_at).await {
                Ok(row) => row,
                Err(err) => {
                    tracing::warn!(error = %err, "failed to insert contact_message in PostgreSQL");
                    self.local_message(name, email, message, &created_at)
                }
            }
        } else {
            self.local_message(name, email, message, &created_at)
        };

        let mut guard = self.inner.write().unwrap();
        guard.insert(0, saved.clone());
        if guard.len() > MAX_IN_MEMORY_MESSAGES {
            guard.truncate(MAX_IN_MEMORY_MESSAGES);
        }
        let next = saved.id.saturating_add(1);
        self.next_id.fetch_max(next, Ordering::Relaxed);
        saved
    }

    fn local_message(
        &self,
        name: &str,
        email: &str,
        message: &str,
        created_at: &str,
    ) -> ContactMessage {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        ContactMessage {
            id,
            name: name.to_string(),
            email: email.to_string(),
            message: message.to_string(),
            is_read: false,
            created_at: created_at.to_string(),
        }
    }

    pub fn list(&self) -> Vec<ContactMessage> {
        self.inner.read().unwrap().clone()
    }

    pub fn unread_count(&self) -> usize {
        self.inner
            .read()
            .unwrap()
            .iter()
            .filter(|m| !m.is_read)
            .count()
    }

    pub async fn set_read(&self, id: u64, is_read: bool) -> Option<ContactMessage> {
        if let Some(pool) = self.db.pg() {
            match repo::set_contact_message_read(pool, id, is_read).await {
                Ok(false) => return None,
                Err(err) => {
                    tracing::warn!(error = %err, "failed to update contact_message read state in PostgreSQL");
                }
                Ok(true) => {}
            }
        }

        let mut guard = self.inner.write().unwrap();
        let item = guard.iter_mut().find(|m| m.id == id)?;
        item.is_read = is_read;
        Some(item.clone())
    }

    pub async fn mark_all_read(&self) {
        if let Some(pool) = self.db.pg() {
            if let Err(err) = repo::mark_all_contact_messages_read(pool).await {
                tracing::warn!(error = %err, "failed to mark all contact_messages read in PostgreSQL");
            }
        }

        let mut guard = self.inner.write().unwrap();
        for item in guard.iter_mut() {
            item.is_read = true;
        }
    }

    pub async fn delete(&self, id: u64) -> bool {
        if let Some(pool) = self.db.pg() {
            match repo::delete_contact_message(pool, id).await {
                Ok(false) => return false,
                Err(err) => {
                    tracing::warn!(error = %err, "failed to delete contact_message in PostgreSQL");
                }
                Ok(true) => {}
            }
        }

        let mut guard = self.inner.write().unwrap();
        let before = guard.len();
        guard.retain(|m| m.id != id);
        guard.len() < before
    }
}
