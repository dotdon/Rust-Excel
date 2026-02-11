use std::sync::Mutex;

use axum::extract::{Multipart, Path, State};
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde_json::json;

use crate::error::ApiError;
use crate::state::AppState;
use rust_excel_core::Workbook;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/workbooks", post(create_workbook))
        .route("/workbooks/upload", post(upload_workbook))
        .route("/workbooks/{id}", get(get_workbook_info))
        .route("/workbooks/{id}", delete(delete_workbook))
        .route("/workbooks/{id}/download", get(download_workbook))
}

async fn create_workbook(State(state): State<AppState>) -> impl IntoResponse {
    let id = uuid::Uuid::new_v4().to_string();
    let wb = Workbook::new();
    state.workbooks.insert(id.clone(), Mutex::new(wb));
    (StatusCode::CREATED, Json(json!({ "id": id }))).into_response()
}

async fn upload_workbook(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, ApiError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| ApiError::BadRequest(e.to_string()))?
    {
        if field.name() == Some("file") {
            let bytes = field
                .bytes()
                .await
                .map_err(|e| ApiError::BadRequest(e.to_string()))?;

            let wb = Workbook::open_from_bytes_cached(bytes.to_vec())?;
            let id = uuid::Uuid::new_v4().to_string();
            state.workbooks.insert(id.clone(), Mutex::new(wb));
            return Ok((StatusCode::CREATED, Json(json!({ "id": id }))).into_response());
        }
    }

    Err(ApiError::BadRequest(
        "No file field found in multipart upload".to_string(),
    ))
}

async fn get_workbook_info(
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
    let info = wb.info();
    Ok(Json(serde_json::to_value(info).unwrap()))
}

async fn delete_workbook(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    state
        .workbooks
        .remove(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn download_workbook(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let bytes = wb.save_to_bytes_fast()?;

    Ok((
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            ),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"workbook.xlsx\"",
            ),
        ],
        bytes,
    ))
}
