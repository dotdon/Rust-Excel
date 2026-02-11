use axum::extract::{Path, Query, State};
use axum::routing::{get, patch};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;

use crate::error::ApiError;
use crate::state::AppState;
use rust_excel_core::style;
use rust_excel_core::types::{CellStyleDto, MergeRange};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/workbooks/{id}/sheets/{name}/cells/{row}/{col}/style",
            get(get_style).patch(apply_style),
        )
        .route(
            "/workbooks/{id}/sheets/{name}/range/style",
            patch(apply_range_style),
        )
}

async fn get_style(
    State(state): State<AppState>,
    Path((id, name, row, col)): Path<(String, String, u32, u32)>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet(&name)?;
    let dto = style::get_cell_style(ws, row, col);
    Ok(Json(serde_json::to_value(dto).unwrap()))
}

async fn apply_style(
    State(state): State<AppState>,
    Path((id, name, row, col)): Path<(String, String, u32, u32)>,
    Json(dto): Json<CellStyleDto>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet_mut(&name)?;
    style::apply_cell_style(ws, row, col, &dto);
    wb.mark_dirty();
    Ok(Json(json!({ "status": "ok" })))
}

#[derive(Deserialize)]
struct RangeStyleQuery {
    r1: u32,
    c1: u32,
    r2: u32,
    c2: u32,
}

async fn apply_range_style(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
    Query(q): Query<RangeStyleQuery>,
    Json(dto): Json<CellStyleDto>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet_mut(&name)?;
    let range = MergeRange {
        start_row: q.r1,
        start_col: q.c1,
        end_row: q.r2,
        end_col: q.c2,
    };
    style::apply_range_style(ws, &range, &dto);
    wb.mark_dirty();
    Ok(Json(json!({ "status": "ok" })))
}
