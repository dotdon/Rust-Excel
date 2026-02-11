use umya_spreadsheet::structs::PatternValues;
use umya_spreadsheet::Worksheet;

use crate::types::{BorderEdge, CellStyleDto, MergeRange};

/// Read the style of a cell and return it as a DTO.
pub fn get_cell_style(sheet: &Worksheet, row: u32, col: u32) -> CellStyleDto {
    let Some(cell) = sheet.get_cell((col, row)) else {
        return CellStyleDto::default();
    };

    let style = cell.get_style();

    let (font_name, font_size, bold, italic, underline, strikethrough, font_color) =
        if let Some(font) = style.get_font() {
            (
                Some(font.get_name().to_string()),
                Some(*font.get_size()),
                Some(*font.get_bold()),
                Some(*font.get_italic()),
                {
                    let u = font.get_underline();
                    Some(!u.is_empty() && u != "none")
                },
                Some(*font.get_strikethrough()),
                Some(font.get_color().get_argb().to_string()),
            )
        } else {
            (None, None, None, None, None, None, None)
        };

    let bg_color = style
        .get_fill()
        .and_then(|fill| fill.get_pattern_fill())
        .and_then(|pf| pf.get_foreground_color())
        .map(|c| c.get_argb().to_string());

    let (border_top, border_bottom, border_left, border_right) =
        if let Some(borders) = style.get_borders() {
            (
                Some(BorderEdge {
                    style: Some(borders.get_top().get_border_style().to_string()),
                    color: Some(borders.get_top().get_color().get_argb().to_string()),
                }),
                Some(BorderEdge {
                    style: Some(borders.get_bottom().get_border_style().to_string()),
                    color: Some(borders.get_bottom().get_color().get_argb().to_string()),
                }),
                Some(BorderEdge {
                    style: Some(borders.get_left().get_border_style().to_string()),
                    color: Some(borders.get_left().get_color().get_argb().to_string()),
                }),
                Some(BorderEdge {
                    style: Some(borders.get_right().get_border_style().to_string()),
                    color: Some(borders.get_right().get_color().get_argb().to_string()),
                }),
            )
        } else {
            (None, None, None, None)
        };

    let (horizontal_align, vertical_align, wrap_text) =
        if let Some(alignment) = style.get_alignment() {
            (
                Some(format!("{:?}", alignment.get_horizontal())),
                Some(format!("{:?}", alignment.get_vertical())),
                Some(*alignment.get_wrap_text()),
            )
        } else {
            (None, None, None)
        };

    let number_format = style
        .get_number_format()
        .map(|nf| nf.get_format_code().to_string());

    CellStyleDto {
        font_name,
        font_size,
        bold,
        italic,
        underline,
        strikethrough,
        font_color,
        bg_color,
        border_top,
        border_bottom,
        border_left,
        border_right,
        horizontal_align,
        vertical_align,
        wrap_text,
        number_format,
    }
}

/// Apply a partial style DTO to a single cell. Only non-None fields are applied.
pub fn apply_cell_style(sheet: &mut Worksheet, row: u32, col: u32, dto: &CellStyleDto) {
    let cell = sheet.get_cell_mut((col, row));
    let style = cell.get_style_mut();

    // Font
    if let Some(ref name) = dto.font_name {
        style.get_font_mut().set_name(name);
    }
    if let Some(size) = dto.font_size {
        style.get_font_mut().set_size(size);
    }
    if let Some(bold) = dto.bold {
        style.get_font_mut().set_bold(bold);
    }
    if let Some(italic) = dto.italic {
        style.get_font_mut().set_italic(italic);
    }
    if let Some(underline) = dto.underline {
        let val = if underline { "single" } else { "none" };
        style.get_font_mut().set_underline(val);
    }
    if let Some(strike) = dto.strikethrough {
        style.get_font_mut().set_strikethrough(strike);
    }
    if let Some(ref color) = dto.font_color {
        style.get_font_mut().get_color_mut().set_argb(color);
    }

    // Fill
    if let Some(ref bg) = dto.bg_color {
        style
            .get_fill_mut()
            .get_pattern_fill_mut()
            .get_foreground_color_mut()
            .set_argb(bg);
        style
            .get_fill_mut()
            .get_pattern_fill_mut()
            .set_pattern_type(PatternValues::Solid);
    }

    // Borders
    if let Some(ref edge) = dto.border_top {
        let border = style.get_borders_mut().get_top_mut();
        if let Some(ref s) = edge.style {
            border.set_border_style(s);
        }
        if let Some(ref c) = edge.color {
            border.get_color_mut().set_argb(c);
        }
    }
    if let Some(ref edge) = dto.border_bottom {
        let border = style.get_borders_mut().get_bottom_mut();
        if let Some(ref s) = edge.style {
            border.set_border_style(s);
        }
        if let Some(ref c) = edge.color {
            border.get_color_mut().set_argb(c);
        }
    }
    if let Some(ref edge) = dto.border_left {
        let border = style.get_borders_mut().get_left_mut();
        if let Some(ref s) = edge.style {
            border.set_border_style(s);
        }
        if let Some(ref c) = edge.color {
            border.get_color_mut().set_argb(c);
        }
    }
    if let Some(ref edge) = dto.border_right {
        let border = style.get_borders_mut().get_right_mut();
        if let Some(ref s) = edge.style {
            border.set_border_style(s);
        }
        if let Some(ref c) = edge.color {
            border.get_color_mut().set_argb(c);
        }
    }

    // Alignment — parse string back to enum
    if let Some(ref h) = dto.horizontal_align {
        if let Some(val) = parse_horizontal_align(h) {
            style.get_alignment_mut().set_horizontal(val);
        }
    }
    if let Some(ref v) = dto.vertical_align {
        if let Some(val) = parse_vertical_align(v) {
            style.get_alignment_mut().set_vertical(val);
        }
    }
    if let Some(wrap) = dto.wrap_text {
        style.get_alignment_mut().set_wrap_text(wrap);
    }

    // Number format
    if let Some(ref fmt) = dto.number_format {
        style.get_number_format_mut().set_format_code(fmt);
    }
}

/// Apply a partial style DTO to a range of cells.
pub fn apply_range_style(sheet: &mut Worksheet, range: &MergeRange, dto: &CellStyleDto) {
    for r in range.start_row..=range.end_row {
        for c in range.start_col..=range.end_col {
            apply_cell_style(sheet, r, c, dto);
        }
    }
}

fn parse_horizontal_align(s: &str) -> Option<umya_spreadsheet::structs::HorizontalAlignmentValues> {
    use umya_spreadsheet::structs::HorizontalAlignmentValues::*;
    match s.to_lowercase().as_str() {
        "center" => Some(Center),
        "centercontinuous" => Some(CenterContinuous),
        "distributed" => Some(Distributed),
        "fill" => Some(Fill),
        "general" => Some(General),
        "justify" => Some(Justify),
        "left" => Some(Left),
        "right" => Some(Right),
        _ => None,
    }
}

fn parse_vertical_align(s: &str) -> Option<umya_spreadsheet::structs::VerticalAlignmentValues> {
    use umya_spreadsheet::structs::VerticalAlignmentValues::*;
    match s.to_lowercase().as_str() {
        "bottom" => Some(Bottom),
        "center" => Some(Center),
        "distributed" => Some(Distributed),
        "justify" => Some(Justify),
        "top" => Some(Top),
        _ => None,
    }
}
