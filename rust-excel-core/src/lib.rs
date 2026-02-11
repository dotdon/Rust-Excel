pub mod cell;
pub mod error;
pub mod sheet;
pub mod style;
pub mod types;
pub mod workbook;

pub use error::{ExcelError, ExcelResult};
pub use types::*;
pub use workbook::Workbook;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workbook_round_trip_bytes() {
        let mut wb = Workbook::new();
        let ws = wb.get_sheet_mut("Sheet1").unwrap();
        sheet::set_cell_value(ws, 1, 1, &CellValue::String("hello".into()));
        sheet::set_cell_value(ws, 1, 2, &CellValue::Number(42.0));

        let bytes = wb.save_to_bytes().unwrap();
        assert!(!bytes.is_empty());

        let wb2 = Workbook::open_from_bytes(&bytes).unwrap();
        let ws2 = wb2.get_sheet("Sheet1").unwrap();
        assert_eq!(
            sheet::get_cell_value(ws2, 1, 1),
            CellValue::String("hello".into())
        );
        assert_eq!(sheet::get_cell_value(ws2, 1, 2), CellValue::Number(42.0));
    }

    #[test]
    fn cell_value_types() {
        let mut wb = Workbook::new();
        let ws = wb.get_sheet_mut("Sheet1").unwrap();

        sheet::set_cell_value(ws, 1, 1, &CellValue::String("text".into()));
        sheet::set_cell_value(ws, 2, 1, &CellValue::Number(3.14));
        sheet::set_cell_value(ws, 3, 1, &CellValue::Boolean(true));
        sheet::set_cell_value(ws, 4, 1, &CellValue::Formula("=1+1".into()));
        sheet::set_cell_value(ws, 5, 1, &CellValue::Empty);

        assert_eq!(
            sheet::get_cell_value(ws, 1, 1),
            CellValue::String("text".into())
        );
        assert_eq!(sheet::get_cell_value(ws, 2, 1), CellValue::Number(3.14));
        assert_eq!(sheet::get_cell_value(ws, 3, 1), CellValue::Boolean(true));
        assert_eq!(
            sheet::get_cell_value(ws, 4, 1),
            CellValue::Formula("=1+1".into())
        );
        assert_eq!(sheet::get_cell_value(ws, 5, 1), CellValue::Empty);
    }

    #[test]
    fn sheet_management() {
        let mut wb = Workbook::new();
        assert_eq!(wb.sheet_names(), vec!["Sheet1"]);

        wb.add_sheet("Data").unwrap();
        assert_eq!(wb.sheet_names().len(), 2);
        assert!(wb.sheet_names().contains(&"Data".to_string()));

        wb.rename_sheet("Data", "MyData").unwrap();
        assert!(wb.sheet_names().contains(&"MyData".to_string()));
        assert!(!wb.sheet_names().contains(&"Data".to_string()));

        wb.remove_sheet("MyData").unwrap();
        assert_eq!(wb.sheet_names(), vec!["Sheet1"]);
    }

    #[test]
    fn sheet_already_exists_error() {
        let mut wb = Workbook::new();
        let result = wb.add_sheet("Sheet1");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ExcelError::SheetAlreadyExists(_)
        ));
    }

    #[test]
    fn sheet_not_found_error() {
        let wb = Workbook::new();
        let result = wb.get_sheet("Nonexistent");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ExcelError::SheetNotFound(_)));
    }

    #[test]
    fn range_read_write() {
        let mut wb = Workbook::new();
        let ws = wb.get_sheet_mut("Sheet1").unwrap();

        let data = RangeData {
            start_row: 1,
            start_col: 1,
            end_row: 3,
            end_col: 3,
            rows: vec![
                vec![
                    CellValue::Number(1.0),
                    CellValue::Number(2.0),
                    CellValue::Number(3.0),
                ],
                vec![
                    CellValue::Number(4.0),
                    CellValue::Number(5.0),
                    CellValue::Number(6.0),
                ],
                vec![
                    CellValue::Number(7.0),
                    CellValue::Number(8.0),
                    CellValue::Number(9.0),
                ],
            ],
        };

        sheet::write_range(ws, &data);
        let result = sheet::read_range(ws, 1, 1, 3, 3);

        assert_eq!(result.rows.len(), 3);
        assert_eq!(result.rows[0].len(), 3);
        assert_eq!(result.rows[0][0], CellValue::Number(1.0));
        assert_eq!(result.rows[1][1], CellValue::Number(5.0));
        assert_eq!(result.rows[2][2], CellValue::Number(9.0));
    }

    #[test]
    fn row_height_and_column_width() {
        let mut wb = Workbook::new();
        let ws = wb.get_sheet_mut("Sheet1").unwrap();

        sheet::set_row_height(ws, 1, 30.0);
        sheet::set_column_width(ws, 1, 20.0);

        assert_eq!(sheet::get_row_height(ws, 1), 30.0);
        assert_eq!(sheet::get_column_width(ws, 1), 20.0);
    }

    #[test]
    fn merge_and_unmerge_cells() {
        let mut wb = Workbook::new();
        let ws = wb.get_sheet_mut("Sheet1").unwrap();

        let range = MergeRange {
            start_row: 1,
            start_col: 1,
            end_row: 3,
            end_col: 3,
        };
        sheet::merge_cells(ws, &range);

        let merges = sheet::get_merged_cells(ws);
        assert_eq!(merges.len(), 1);
        assert_eq!(merges[0].start_row, 1);
        assert_eq!(merges[0].end_col, 3);

        sheet::unmerge_cells(ws, &range);
        let merges = sheet::get_merged_cells(ws);
        assert_eq!(merges.len(), 0);
    }

    #[test]
    fn style_round_trip() {
        let mut wb = Workbook::new();
        let ws = wb.get_sheet_mut("Sheet1").unwrap();

        // Write a value first so the cell exists
        sheet::set_cell_value(ws, 1, 1, &CellValue::String("styled".into()));

        let dto = CellStyleDto {
            bold: Some(true),
            font_size: Some(16.0),
            font_name: Some("Arial".into()),
            bg_color: Some("FFFF0000".into()),
            ..Default::default()
        };
        style::apply_cell_style(ws, 1, 1, &dto);

        let result = style::get_cell_style(ws, 1, 1);
        assert_eq!(result.bold, Some(true));
        assert_eq!(result.font_size, Some(16.0));
        assert_eq!(result.font_name, Some("Arial".into()));
        assert_eq!(result.bg_color, Some("FFFF0000".into()));
    }

    #[test]
    fn cell_info_with_formula() {
        let mut wb = Workbook::new();
        let ws = wb.get_sheet_mut("Sheet1").unwrap();

        sheet::set_cell_value(ws, 1, 1, &CellValue::Formula("=SUM(A2:A10)".into()));
        let info = sheet::get_cell_info(ws, 1, 1);
        assert_eq!(info.row, 1);
        assert_eq!(info.col, 1);
        assert_eq!(info.formula, Some("=SUM(A2:A10)".into()));
    }

    #[test]
    fn workbook_info() {
        let mut wb = Workbook::new();
        wb.add_sheet("Second").unwrap();

        let info = wb.info();
        assert_eq!(info.sheet_count, 2);
        assert_eq!(info.sheets[0].name, "Sheet1");
        assert_eq!(info.sheets[1].name, "Second");
        assert_eq!(info.sheets[0].index, 0);
        assert_eq!(info.sheets[1].index, 1);
    }

    #[test]
    fn cell_value_serialization() {
        let val = CellValue::Number(42.0);
        let json = serde_json::to_string(&val).unwrap();
        let back: CellValue = serde_json::from_str(&json).unwrap();
        assert_eq!(back, CellValue::Number(42.0));

        let val = CellValue::String("hello".into());
        let json = serde_json::to_string(&val).unwrap();
        let back: CellValue = serde_json::from_str(&json).unwrap();
        assert_eq!(back, CellValue::String("hello".into()));
    }

    // ── calamine + rust_xlsxwriter fast-path tests ──

    #[test]
    fn create_from_data_produces_valid_xlsx() {
        let data = RangeData {
            start_row: 1,
            start_col: 1,
            end_row: 2,
            end_col: 3,
            rows: vec![
                vec![
                    CellValue::String("Name".into()),
                    CellValue::String("Age".into()),
                    CellValue::String("Active".into()),
                ],
                vec![
                    CellValue::String("Alice".into()),
                    CellValue::Number(30.0),
                    CellValue::Boolean(true),
                ],
            ],
        };

        let bytes = Workbook::create_from_data(vec![("People".into(), data)]).unwrap();
        assert!(!bytes.is_empty());

        // Verify by opening with umya
        let wb = Workbook::open_from_bytes(&bytes).unwrap();
        assert!(wb.sheet_names().contains(&"People".to_string()));
    }

    #[test]
    fn create_from_data_round_trip_via_calamine() {
        let data = RangeData {
            start_row: 1,
            start_col: 1,
            end_row: 2,
            end_col: 2,
            rows: vec![
                vec![CellValue::Number(1.0), CellValue::Number(2.0)],
                vec![CellValue::Number(3.0), CellValue::Number(4.0)],
            ],
        };

        // Write with rust_xlsxwriter
        let bytes = Workbook::create_from_data(vec![("Data".into(), data)]).unwrap();

        // Read back with calamine (via open_from_bytes + read_sheet_data)
        let wb = Workbook::open_from_bytes(&bytes).unwrap();
        let result = wb.read_sheet_data("Data").unwrap();

        assert_eq!(result.rows.len(), 2);
        assert_eq!(result.rows[0][0], CellValue::Number(1.0));
        assert_eq!(result.rows[0][1], CellValue::Number(2.0));
        assert_eq!(result.rows[1][0], CellValue::Number(3.0));
        assert_eq!(result.rows[1][1], CellValue::Number(4.0));
    }

    #[test]
    fn read_sheet_data_fast() {
        let mut wb = Workbook::new();
        let ws = wb.get_sheet_mut("Sheet1").unwrap();
        sheet::set_cell_value(ws, 1, 1, &CellValue::String("hello".into()));
        sheet::set_cell_value(ws, 1, 2, &CellValue::Number(42.0));
        sheet::set_cell_value(ws, 2, 1, &CellValue::Boolean(true));

        let data = wb.read_sheet_data("Sheet1").unwrap();
        assert!(!data.rows.is_empty());

        // Find our values in the returned data
        // calamine returns 0-based ranges, we convert to 1-based
        assert_eq!(data.rows[0][0], CellValue::String("hello".into()));
        assert_eq!(data.rows[0][1], CellValue::Number(42.0));
        assert_eq!(data.rows[1][0], CellValue::Boolean(true));
    }

    #[test]
    fn read_data_from_bytes_direct() {
        let mut wb = Workbook::new();
        let ws = wb.get_sheet_mut("Sheet1").unwrap();
        sheet::set_cell_value(ws, 1, 1, &CellValue::String("fast".into()));
        sheet::set_cell_value(ws, 1, 2, &CellValue::Number(99.0));
        sheet::set_cell_value(ws, 2, 1, &CellValue::Boolean(false));

        let bytes = wb.save_to_bytes().unwrap();

        // Read directly from bytes with calamine — no umya open
        let data = Workbook::read_data_from_bytes(&bytes, "Sheet1").unwrap();
        assert_eq!(data.rows[0][0], CellValue::String("fast".into()));
        assert_eq!(data.rows[0][1], CellValue::Number(99.0));
        assert_eq!(data.rows[1][0], CellValue::Boolean(false));
    }

    #[test]
    fn read_data_from_bytes_sheet_not_found() {
        let wb = Workbook::new();
        let bytes = wb.save_to_bytes().unwrap();
        let result = Workbook::read_data_from_bytes(&bytes, "NoSuchSheet");
        assert!(result.is_err());
    }

    #[test]
    fn read_sheet_data_not_found() {
        let wb = Workbook::new();
        let result = wb.read_sheet_data("NoSuchSheet");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ExcelError::SheetNotFound(_)));
    }

    #[test]
    fn create_from_data_multiple_sheets() {
        let sheet1 = RangeData {
            start_row: 1,
            start_col: 1,
            end_row: 1,
            end_col: 1,
            rows: vec![vec![CellValue::String("Sheet1 Data".into())]],
        };
        let sheet2 = RangeData {
            start_row: 1,
            start_col: 1,
            end_row: 1,
            end_col: 1,
            rows: vec![vec![CellValue::String("Sheet2 Data".into())]],
        };

        let bytes =
            Workbook::create_from_data(vec![("First".into(), sheet1), ("Second".into(), sheet2)])
                .unwrap();

        let wb = Workbook::open_from_bytes(&bytes).unwrap();
        let names = wb.sheet_names();
        assert!(names.contains(&"First".to_string()));
        assert!(names.contains(&"Second".to_string()));
    }

    // ── cached bytes + fast path tests ──

    #[test]
    fn open_from_bytes_cached_enables_fast_read() {
        let mut wb = Workbook::new();
        let ws = wb.get_sheet_mut("Sheet1").unwrap();
        sheet::set_cell_value(ws, 1, 1, &CellValue::String("cached".into()));
        sheet::set_cell_value(ws, 1, 2, &CellValue::Number(7.0));
        let bytes = wb.save_to_bytes().unwrap();

        // Open with cache
        let wb2 = Workbook::open_from_bytes_cached(bytes).unwrap();
        assert!(wb2.has_cache());

        // read_sheet_data uses fast path (calamine on cached bytes)
        let data = wb2.read_sheet_data("Sheet1").unwrap();
        assert_eq!(data.rows[0][0], CellValue::String("cached".into()));
        assert_eq!(data.rows[0][1], CellValue::Number(7.0));
    }

    #[test]
    fn mark_dirty_invalidates_cache() {
        let mut wb = Workbook::new();
        let ws = wb.get_sheet_mut("Sheet1").unwrap();
        sheet::set_cell_value(ws, 1, 1, &CellValue::String("before".into()));
        let bytes = wb.save_to_bytes().unwrap();

        let mut wb2 = Workbook::open_from_bytes_cached(bytes).unwrap();
        assert!(wb2.has_cache());

        wb2.mark_dirty();
        assert!(!wb2.has_cache());

        // read_sheet_data still works (falls back to serialize path)
        let data = wb2.read_sheet_data("Sheet1").unwrap();
        assert_eq!(data.rows[0][0], CellValue::String("before".into()));
    }

    #[test]
    fn save_to_bytes_fast_produces_valid_xlsx() {
        let mut wb = Workbook::new();
        let ws = wb.get_sheet_mut("Sheet1").unwrap();
        sheet::set_cell_value(ws, 1, 1, &CellValue::String("fast write".into()));
        sheet::set_cell_value(ws, 2, 1, &CellValue::Number(123.0));
        sheet::set_cell_value(ws, 3, 1, &CellValue::Boolean(true));

        let bytes = wb.save_to_bytes_fast().unwrap();
        assert!(!bytes.is_empty());

        // Verify by reading back with calamine
        let data = Workbook::read_data_from_bytes(&bytes, "Sheet1").unwrap();
        assert_eq!(data.rows[0][0], CellValue::String("fast write".into()));
        assert_eq!(data.rows[1][0], CellValue::Number(123.0));
        assert_eq!(data.rows[2][0], CellValue::Boolean(true));
    }

    #[test]
    fn save_to_bytes_fast_round_trip() {
        let mut wb = Workbook::new();
        wb.add_sheet("Data").unwrap();
        let ws = wb.get_sheet_mut("Data").unwrap();
        sheet::set_cell_value(ws, 1, 1, &CellValue::String("hello".into()));
        sheet::set_cell_value(ws, 1, 2, &CellValue::Number(42.0));

        // Fast write then open back
        let bytes = wb.save_to_bytes_fast().unwrap();
        let wb2 = Workbook::open_from_bytes(&bytes).unwrap();
        assert!(wb2.sheet_names().contains(&"Data".to_string()));

        let ws2 = wb2.get_sheet("Data").unwrap();
        assert_eq!(
            sheet::get_cell_value(ws2, 1, 1),
            CellValue::String("hello".into())
        );
        assert_eq!(sheet::get_cell_value(ws2, 1, 2), CellValue::Number(42.0));
    }
}
