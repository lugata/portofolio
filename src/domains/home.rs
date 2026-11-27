// Private internal layers enforce Domain-First Clean Architecture encapsulation.
mod api;
mod views;

pub use api::home_handler;
pub use views::{
    render_home_page, render_home_page_full, render_home_page_with_copy,
    render_home_page_with_profile, scroll_connector,
};

