use std::sync::Mutex;

use dashmap::DashMap;
use rust_excel_core::Workbook;

/// Shared application state holding all in-memory workbooks.
#[derive(Clone)]
pub struct AppState {
    pub workbooks: std::sync::Arc<DashMap<String, Mutex<Workbook>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            workbooks: std::sync::Arc::new(DashMap::new()),
        }
    }
}
