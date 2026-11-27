// Private internal layers enforce Domain-First Clean Architecture encapsulation.
mod api;
mod domain;
mod infra;

pub use api::router;
pub use domain::User;
pub use infra::UserStore;

