/// Errors that can occur during Excel operations.
#[derive(thiserror::Error, Debug)]
pub enum ExcelError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Sheet not found: {0}")]
    SheetNotFound(String),

    #[error("Invalid cell reference: row={0}, col={1}")]
    InvalidCell(u32, u32),

    #[error("Spreadsheet error: {0}")]
    Spreadsheet(String),

    #[error("Sheet already exists: {0}")]
    SheetAlreadyExists(String),
}

pub type ExcelResult<T> = Result<T, ExcelError>;
