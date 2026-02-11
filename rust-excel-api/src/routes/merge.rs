use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;

use crate::error::ApiError;
use crate::state::AppState;
use rust_excel_core::sheet;
use rust_excel_core::types::MergeRange;

pub fn routes() -> Router<AppState> {
    Router::new().route(
        "/workbooks/{id}/sheets/{name}/merges",
        get(list_merges).post(merge_cells).delete(unmerge_cells),
    )
}

async fn list_merges(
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
    let ws = wb.get_sheet(&name)?;
    let merges = sheet::get_merged_cells(ws);
    Ok(Json(serde_json::to_value(merges).unwrap()))
}

async fn merge_cells(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
    Json(range): Json<MergeRange>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet_mut(&name)?;
    sheet::merge_cells(ws, &range);
    wb.mark_dirty();
    Ok(Json(json!({ "status": "ok" })))
}

async fn unmerge_cells(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
    Json(range): Json<MergeRange>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet_mut(&name)?;
    sheet::unmerge_cells(ws, &range);
    wb.mark_dirty();
    Ok(Json(json!({ "status": "ok" })))
}
