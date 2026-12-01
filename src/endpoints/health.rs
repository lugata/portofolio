use axum::{extract::State, Json};
use serde::Serialize;

use crate::app::AppState;

#[derive(Serialize)]
pub struct StatusBody {
    status: &'static str,
    database: &'static str,
}

pub async fn live(State(state): State<AppState>) -> Json<StatusBody> {
    Json(StatusBody {
        status: "ok",
        database: state.db.mode_label(),
    })
}

pub async fn ready(State(state): State<AppState>) -> Json<StatusBody> {
    Json(StatusBody {
        status: "ready",
        database: state.db.mode_label(),
    })
}
