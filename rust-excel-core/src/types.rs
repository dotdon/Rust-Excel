use serde::{Deserialize, Serialize};

/// Represents a cell's value.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", content = "value")]
pub enum CellValue {
    String(String),
    Number(f64),
    Boolean(bool),
    Formula(String),
    Empty,
}

/// Full information about a single cell.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellInfo {
    pub row: u32,
    pub col: u32,
    pub value: CellValue,
    pub formula: Option<String>,
}

/// Summary information about a sheet.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheetInfo {
    pub name: String,
    pub index: usize,
}

/// Summary information about a workbook.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkbookInfo {
    pub sheet_count: usize,
    pub sheets: Vec<SheetInfo>,
}

/// A rectangular range of cell values.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RangeData {
    pub start_row: u32,
    pub start_col: u32,
    pub end_row: u32,
    pub end_col: u32,
    pub rows: Vec<Vec<CellValue>>,
}

/// A rectangular merge range.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeRange {
    pub start_row: u32,
    pub start_col: u32,
    pub end_row: u32,
    pub end_col: u32,
}

/// Border style for a single edge.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BorderEdge {
    pub style: Option<String>,
    pub color: Option<String>,
}

/// Cell style DTO with all-optional fields for PATCH semantics.
/// Only non-None fields will be applied when setting styles.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CellStyleDto {
    // Font
    pub font_name: Option<String>,
    pub font_size: Option<f64>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strikethrough: Option<bool>,
    pub font_color: Option<String>,

    // Fill
    pub bg_color: Option<String>,

    // Borders
    pub border_top: Option<BorderEdge>,
    pub border_bottom: Option<BorderEdge>,
    pub border_left: Option<BorderEdge>,
    pub border_right: Option<BorderEdge>,

    // Alignment
    pub horizontal_align: Option<String>,
    pub vertical_align: Option<String>,
    pub wrap_text: Option<bool>,

    // Number format
    pub number_format: Option<String>,
}
