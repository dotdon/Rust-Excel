use calamine::Data as CalData;
use umya_spreadsheet::Cell;

use crate::types::CellValue;

/// Extract a `CellValue` from an umya Cell.
pub fn read_cell_value(cell: &Cell) -> CellValue {
    // Check for formula first — get_formula() returns &str, empty if none
    let formula = cell.get_formula();
    if !formula.is_empty() {
        return CellValue::Formula(formula.to_string());
    }

    let raw = cell.get_value();
    if raw.is_empty() {
        return CellValue::Empty;
    }

    let data_type = cell.get_data_type();
    match data_type {
        "b" => {
            let b = raw.as_ref() == "1" || raw.eq_ignore_ascii_case("true");
            CellValue::Boolean(b)
        }
        "n" => match raw.parse::<f64>() {
            Ok(n) => CellValue::Number(n),
            Err(_) => CellValue::String(raw.to_string()),
        },
        "s" | "str" | "inlineStr" => CellValue::String(raw.to_string()),
        _ => {
            // Try to parse as number, fall back to string
            if let Ok(n) = raw.parse::<f64>() {
                CellValue::Number(n)
            } else {
                CellValue::String(raw.to_string())
            }
        }
    }
}

/// Convert a calamine `Data` value into our `CellValue`.
pub fn from_calamine_data(data: &CalData) -> CellValue {
    match data {
        CalData::Int(i) => CellValue::Number(*i as f64),
        CalData::Float(f) => CellValue::Number(*f),
        CalData::String(s) => CellValue::String(s.clone()),
        CalData::Bool(b) => CellValue::Boolean(*b),
        CalData::Empty => CellValue::Empty,
        CalData::DateTime(dt) => CellValue::Number(dt.as_f64()),
        CalData::DateTimeIso(s) => CellValue::String(s.clone()),
        CalData::DurationIso(s) => CellValue::String(s.clone()),
        CalData::Error(e) => CellValue::String(format!("{:?}", e)),
    }
}

/// Write a `CellValue` to an umya Cell.
pub fn write_cell_value(cell: &mut Cell, value: &CellValue) {
    match value {
        CellValue::String(s) => {
            cell.set_value_string(s);
        }
        CellValue::Number(n) => {
            cell.set_value_number(*n);
        }
        CellValue::Boolean(b) => {
            cell.set_value_bool(*b);
        }
        CellValue::Formula(f) => {
            cell.set_formula(f);
        }
        CellValue::Empty => {
            cell.set_value("");
        }
    }
}
