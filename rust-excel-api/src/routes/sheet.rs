use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;

use crate::error::ApiError;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/workbooks/{id}/sheets", get(list_sheets))
        .route("/workbooks/{id}/sheets", post(add_sheet))
        .route("/workbooks/{id}/sheets/{name}", get(get_sheet_info))
        .route("/workbooks/{id}/sheets/{name}", delete(remove_sheet))
        .route("/workbooks/{id}/sheets/{name}", patch(rename_sheet))
}

async fn list_sheets(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let names = wb.sheet_names();
    Ok(Json(json!({ "sheets": names })))
}

#[derive(Deserialize)]
struct AddSheetRequest {
    name: String,
}

async fn add_sheet(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<AddSheetRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    wb.add_sheet(&body.name)?;
    wb.mark_dirty();
    Ok((StatusCode::CREATED, Json(json!({ "name": body.name }))).into_response())
}

async fn get_sheet_info(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let _sheet = wb.get_sheet(&name)?;
    let info = wb.info();
    let sheet_info = info
        .sheets
        .iter()
        .find(|s| s.name == name)
        .ok_or_else(|| ApiError::NotFound(format!("Sheet not found: {name}")))?;
    Ok(Json(serde_json::to_value(sheet_info).unwrap()))
}

async fn remove_sheet(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    wb.remove_sheet(&name)?;
    wb.mark_dirty();
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct RenameSheetRequest {
    new_name: String,
}

async fn rename_sheet(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
    Json(body): Json<RenameSheetRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    wb.rename_sheet(&name, &body.new_name)?;
    wb.mark_dirty();
    Ok(Json(json!({ "name": body.new_name })))
}
