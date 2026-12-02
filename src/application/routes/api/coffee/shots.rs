//! JSON API for espresso shots, gated by `BREWLOG_ESPRESSO`.
//! There is no web UI for shots yet.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use tracing::info;

use crate::application::auth::AuthenticatedUser;
use crate::application::errors::{ApiError, AppError};
use crate::application::state::AppState;
use crate::domain::ids::ShotId;
use crate::domain::shots::{NewShot, Shot, UpdateShot};

pub(crate) const ESPRESSO_DISABLED: &str =
    "Espresso shots are disabled. Set BREWLOG_ESPRESSO=true to enable them.";

pub(crate) fn ensure_espresso_enabled(state: &AppState) -> Result<(), ApiError> {
    if state.espresso_enabled {
        Ok(())
    } else {
        Err(AppError::validation(ESPRESSO_DISABLED).into())
    }
}

#[tracing::instrument(skip(state, _auth_user))]
pub(crate) async fn create_shot(
    State(state): State<AppState>,
    _auth_user: AuthenticatedUser,
    Json(new_shot): Json<NewShot>,
) -> Result<Response, ApiError> {
    ensure_espresso_enabled(&state)?;
    new_shot.validate().map_err(AppError::validation)?;

    let shot = state
        .shot_repo
        .insert(new_shot)
        .await
        .map_err(AppError::from)?;

    info!(shot_id = %shot.id, "shot created");
    state.stats_invalidator.invalidate();
    Ok((StatusCode::CREATED, Json(shot)).into_response())
}

#[tracing::instrument(skip(state))]
pub(crate) async fn list_shots(State(state): State<AppState>) -> Result<Json<Vec<Shot>>, ApiError> {
    ensure_espresso_enabled(&state)?;
    let shots = state.shot_repo.list().await.map_err(AppError::from)?;
    Ok(Json(shots))
}

#[tracing::instrument(skip(state))]
pub(crate) async fn get_shot(
    State(state): State<AppState>,
    Path(id): Path<ShotId>,
) -> Result<Json<Shot>, ApiError> {
    ensure_espresso_enabled(&state)?;
    let shot = state.shot_repo.get(id).await.map_err(AppError::from)?;
    Ok(Json(shot))
}

#[tracing::instrument(skip(state, _auth_user))]
pub(crate) async fn update_shot(
    State(state): State<AppState>,
    _auth_user: AuthenticatedUser,
    Path(id): Path<ShotId>,
    Json(update): Json<UpdateShot>,
) -> Result<Json<Shot>, ApiError> {
    ensure_espresso_enabled(&state)?;
    update.validate().map_err(AppError::validation)?;

    let shot = state
        .shot_repo
        .update(id, update)
        .await
        .map_err(AppError::from)?;

    info!(%id, "shot updated");
    state.stats_invalidator.invalidate();
    Ok(Json(shot))
}

#[tracing::instrument(skip(state, _auth_user))]
pub(crate) async fn delete_shot(
    State(state): State<AppState>,
    _auth_user: AuthenticatedUser,
    Path(id): Path<ShotId>,
) -> Result<StatusCode, ApiError> {
    ensure_espresso_enabled(&state)?;
    state.shot_repo.delete(id).await.map_err(AppError::from)?;

    info!(%id, "shot deleted");
    state.stats_invalidator.invalidate();
    Ok(StatusCode::NO_CONTENT)
}
