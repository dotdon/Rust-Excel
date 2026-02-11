use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;

use crate::error::ApiError;
use crate::state::AppState;
use rust_excel_core::sheet;
use rust_excel_core::types::{CellValue, RangeData};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/workbooks/{id}/sheets/{name}/cells/{row}/{col}",
            get(read_cell).put(write_cell),
        )
        .route("/workbooks/{id}/sheets/{name}/data", get(read_sheet_data))
        .route(
            "/workbooks/{id}/sheets/{name}/range",
            get(read_range).put(write_range),
        )
        .route(
            "/workbooks/{id}/sheets/{name}/rows/{at}",
            axum::routing::post(insert_rows).delete(delete_rows),
        )
        .route(
            "/workbooks/{id}/sheets/{name}/rows/{at}/height",
            axum::routing::patch(set_row_height),
        )
        .route(
            "/workbooks/{id}/sheets/{name}/columns/{at}",
            axum::routing::post(insert_columns).delete(delete_columns),
        )
        .route(
            "/workbooks/{id}/sheets/{name}/columns/{at}/width",
            axum::routing::patch(set_column_width),
        )
}

async fn read_cell(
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
    let info = sheet::get_cell_info(ws, row, col);
    Ok(Json(serde_json::to_value(info).unwrap()))
}

#[derive(Deserialize)]
struct WriteCellRequest {
    value: CellValue,
}

async fn write_cell(
    State(state): State<AppState>,
    Path((id, name, row, col)): Path<(String, String, u32, u32)>,
    Json(body): Json<WriteCellRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet_mut(&name)?;
    sheet::set_cell_value(ws, row, col, &body.value);
    wb.mark_dirty();
    Ok(Json(json!({ "status": "ok" })))
}

#[derive(Deserialize)]
struct RangeQuery {
    r1: u32,
    c1: u32,
    r2: u32,
    c2: u32,
}

async fn read_sheet_data(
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
    let data = wb.read_sheet_data(&name)?;
    Ok(Json(serde_json::to_value(data).unwrap()))
}

async fn read_range(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
    Query(q): Query<RangeQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet(&name)?;
    let data = sheet::read_range(ws, q.r1, q.c1, q.r2, q.c2);
    Ok(Json(serde_json::to_value(data).unwrap()))
}

async fn write_range(
    State(state): State<AppState>,
    Path((id, name)): Path<(String, String)>,
    Json(data): Json<RangeData>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet_mut(&name)?;
    sheet::write_range(ws, &data);
    wb.mark_dirty();
    Ok(Json(json!({ "status": "ok" })))
}

#[derive(Deserialize)]
struct RowColCount {
    count: Option<u32>,
}

async fn insert_rows(
    State(state): State<AppState>,
    Path((id, name, at)): Path<(String, String, u32)>,
    Json(body): Json<RowColCount>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet_mut(&name)?;
    sheet::insert_rows(ws, at, body.count.unwrap_or(1));
    wb.mark_dirty();
    Ok(Json(json!({ "status": "ok" })))
}

async fn delete_rows(
    State(state): State<AppState>,
    Path((id, name, at)): Path<(String, String, u32)>,
    Json(body): Json<RowColCount>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet_mut(&name)?;
    sheet::delete_rows(ws, at, body.count.unwrap_or(1));
    wb.mark_dirty();
    Ok(Json(json!({ "status": "ok" })))
}

#[derive(Deserialize)]
struct HeightRequest {
    height: f64,
}

async fn set_row_height(
    State(state): State<AppState>,
    Path((id, name, at)): Path<(String, String, u32)>,
    Json(body): Json<HeightRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet_mut(&name)?;
    sheet::set_row_height(ws, at, body.height);
    wb.mark_dirty();
    Ok(Json(json!({ "status": "ok" })))
}

async fn insert_columns(
    State(state): State<AppState>,
    Path((id, name, at)): Path<(String, String, u32)>,
    Json(body): Json<RowColCount>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet_mut(&name)?;
    sheet::insert_columns(ws, at, body.count.unwrap_or(1));
    wb.mark_dirty();
    Ok(Json(json!({ "status": "ok" })))
}

async fn delete_columns(
    State(state): State<AppState>,
    Path((id, name, at)): Path<(String, String, u32)>,
    Json(body): Json<RowColCount>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet_mut(&name)?;
    sheet::delete_columns(ws, at, body.count.unwrap_or(1));
    wb.mark_dirty();
    Ok(Json(json!({ "status": "ok" })))
}

#[derive(Deserialize)]
struct WidthRequest {
    width: f64,
}

async fn set_column_width(
    State(state): State<AppState>,
    Path((id, name, at)): Path<(String, String, u32)>,
    Json(body): Json<WidthRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let entry = state
        .workbooks
        .get(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Workbook not found: {id}")))?;
    let mut wb = entry
        .lock()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let ws = wb.get_sheet_mut(&name)?;
    sheet::set_column_width(ws, at, body.width);
    wb.mark_dirty();
    Ok(Json(json!({ "status": "ok" })))
}
