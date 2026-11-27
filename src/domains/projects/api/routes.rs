use axum::{routing::get, Router};

use super::handlers::{
    create_project_handler, delete_project_handler, get_project_handler, list_projects_handler,
    update_project_handler,
};
pub use super::handlers::view_projects_html_handler;
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_projects_handler).post(create_project_handler))
        .route(
            "/{id}",
            get(get_project_handler)
                .put(update_project_handler)
                .delete(delete_project_handler),
        )
        .route("/view", get(view_projects_html_handler))
}

