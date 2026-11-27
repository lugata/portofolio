// Slim Axum HTTP handlers for the Management Studio domain.

pub(super) mod animations;
pub(super) mod auth;
pub(super) mod dashboard;
pub(super) mod media;
pub(super) mod texts;

pub(super) const JSON_HEADER: [(&str, &str); 1] = [("content-type", "application/json")];

