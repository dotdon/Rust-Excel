pub mod cell;
pub mod merge;
pub mod sheet;
pub mod style;
pub mod workbook;

use axum::Router;

use crate::state::AppState;

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .merge(workbook::routes())
        .merge(sheet::routes())
        .merge(cell::routes())
        .merge(style::routes())
        .merge(merge::routes())
        .with_state(state)
}
