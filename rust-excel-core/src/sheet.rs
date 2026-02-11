use umya_spreadsheet::Worksheet;

use crate::cell::{read_cell_value, write_cell_value};
use crate::types::{CellInfo, CellValue, MergeRange, RangeData};

/// Convert a 1-based column number to an Excel column letter (1=A, 2=B, 26=Z, 27=AA).
fn col_num_to_letter(mut col: u32) -> String {
    let mut result = String::new();
    while col > 0 {
        col -= 1;
        result.insert(0, (b'A' + (col % 26) as u8) as char);
        col /= 26;
    }
    result
}

/// Read a single cell's value.
pub fn get_cell_value(sheet: &Worksheet, row: u32, col: u32) -> CellValue {
    match sheet.get_cell((col, row)) {
        Some(cell) => read_cell_value(cell),
        None => CellValue::Empty,
    }
}

/// Write a single cell's value.
pub fn set_cell_value(sheet: &mut Worksheet, row: u32, col: u32, value: &CellValue) {
    let cell = sheet.get_cell_mut((col, row));
    write_cell_value(cell, value);
}

/// Get full cell info including formula.
pub fn get_cell_info(sheet: &Worksheet, row: u32, col: u32) -> CellInfo {
    let value = get_cell_value(sheet, row, col);
    let formula = sheet
        .get_cell((col, row))
        .map(|c| {
            let f = c.get_formula();
            if f.is_empty() {
                None
            } else {
                Some(f.to_string())
            }
        })
        .flatten();

    CellInfo {
        row,
        col,
        value,
        formula,
    }
}

/// Read a rectangular range of cells.
pub fn read_range(
    sheet: &Worksheet,
    start_row: u32,
    start_col: u32,
    end_row: u32,
    end_col: u32,
) -> RangeData {
    let mut rows = Vec::new();
    for r in start_row..=end_row {
        let mut row = Vec::new();
        for c in start_col..=end_col {
            row.push(get_cell_value(sheet, r, c));
        }
        rows.push(row);
    }
    RangeData {
        start_row,
        start_col,
        end_row,
        end_col,
        rows,
    }
}

/// Write a rectangular range of cells.
pub fn write_range(sheet: &mut Worksheet, data: &RangeData) {
    for (ri, row) in data.rows.iter().enumerate() {
        for (ci, val) in row.iter().enumerate() {
            let r = data.start_row + ri as u32;
            let c = data.start_col + ci as u32;
            set_cell_value(sheet, r, c, val);
        }
    }
}

/// Insert rows at the given position.
pub fn insert_rows(sheet: &mut Worksheet, at: u32, count: u32) {
    for _ in 0..count {
        sheet.insert_new_row(&at, &1);
    }
}

/// Delete rows at the given position.
pub fn delete_rows(sheet: &mut Worksheet, at: u32, count: u32) {
    for _ in 0..count {
        sheet.remove_row(&at, &1);
    }
}

/// Insert columns at the given position.
pub fn insert_columns(sheet: &mut Worksheet, at: u32, count: u32) {
    for _ in 0..count {
        sheet.insert_new_column_by_index(&at, &1);
    }
}

/// Delete columns at the given position.
pub fn delete_columns(sheet: &mut Worksheet, at: u32, count: u32) {
    for _ in 0..count {
        sheet.remove_column_by_index(&at, &1);
    }
}

/// Set the height of a row.
pub fn set_row_height(sheet: &mut Worksheet, row: u32, height: f64) {
    sheet.get_row_dimension_mut(&row).set_height(height);
}

/// Set the width of a column.
pub fn set_column_width(sheet: &mut Worksheet, col: u32, width: f64) {
    sheet
        .get_column_dimension_by_number_mut(&col)
        .set_width(width);
}

/// Get the height of a row.
pub fn get_row_height(sheet: &Worksheet, row: u32) -> f64 {
    sheet
        .get_row_dimension(&row)
        .map(|r| *r.get_height())
        .unwrap_or(15.0)
}

/// Get the width of a column.
pub fn get_column_width(sheet: &Worksheet, col: u32) -> f64 {
    sheet
        .get_column_dimension_by_number(&col)
        .map(|c| *c.get_width())
        .unwrap_or(8.43)
}

/// Merge a range of cells. Uses Excel notation like "A1:C5".
pub fn merge_cells(sheet: &mut Worksheet, range: &MergeRange) {
    let range_str = format!(
        "{}{}:{}{}",
        col_num_to_letter(range.start_col),
        range.start_row,
        col_num_to_letter(range.end_col),
        range.end_row,
    );
    sheet.add_merge_cells(&range_str);
}

/// Unmerge a range of cells.
pub fn unmerge_cells(sheet: &mut Worksheet, range: &MergeRange) {
    let range_str = format!(
        "{}{}:{}{}",
        col_num_to_letter(range.start_col),
        range.start_row,
        col_num_to_letter(range.end_col),
        range.end_row,
    );
    // Remove the matching merge range from the collection
    let merges = sheet.get_merge_cells_mut();
    merges.retain(|r| r.get_range() != range_str);
}

/// List all merged cell ranges.
pub fn get_merged_cells(sheet: &Worksheet) -> Vec<MergeRange> {
    sheet
        .get_merge_cells()
        .iter()
        .filter_map(|r| {
            let start_col = r.get_coordinate_start_col()?.get_num().clone();
            let start_row = r.get_coordinate_start_row()?.get_num().clone();
            let end_col = r.get_coordinate_end_col()?.get_num().clone();
            let end_row = r.get_coordinate_end_row()?.get_num().clone();
            Some(MergeRange {
                start_row,
                start_col,
                end_row,
                end_col,
            })
        })
        .collect()
}
