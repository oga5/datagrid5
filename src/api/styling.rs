use crate::*;

#[wasm_bindgen]
impl Sheetflow {
    /// Helper: Get current cell style (for undo tracking)
    fn get_cell_style(&self, row: usize, col: usize) -> CellStyle {
        if let Some(cell) = self.grid.get_cell(row, col) {
            CellStyle {
                bg_color: cell.bg_color,
                fg_color: cell.fg_color,
                font_bold: cell.font_bold,
                font_italic: cell.font_italic,
            }
        } else {
            CellStyle {
                bg_color: None,
                fg_color: None,
                font_bold: false,
                font_italic: false,
            }
        }
    }

    /// Set background color for a cell (RGBA as u32: 0xRRGGBBAA)
    pub fn set_cell_bg_color(&mut self, row: usize, col: usize, color: u32) {
        let old_style = self.get_cell_style(row, col);

        if let Some(cell) = self.grid.get_cell_mut(row, col) {
            cell.bg_color = Some(color);
        } else {
            // Create cell if it doesn't exist
            let mut cell = Cell::empty();
            cell.bg_color = Some(color);
            self.grid.set_cell(row, col, cell);
        }

        let new_style = self.get_cell_style(row, col);
        let Some(row) = self.grid.row_id(row) else {
            return;
        };
        let action = EditAction::SetStyle {
            row,
            col,
            old_style,
            new_style,
        };
        self.undo_redo.record_action(action);
    }

    /// Set background color for a cell without recording to undo stack (useful for bulk styling)
    pub fn set_cell_bg_color_no_undo(&mut self, row: usize, col: usize, color: u32) {
        if let Some(cell) = self.grid.get_cell_mut(row, col) {
            cell.bg_color = Some(color);
        } else {
            // Create cell if it doesn't exist
            let mut cell = Cell::empty();
            cell.bg_color = Some(color);
            self.grid.set_cell(row, col, cell);
        }
        // Note: We do NOT record to undo stack
    }

    /// Set foreground (text) color for a cell (RGBA as u32: 0xRRGGBBAA)
    pub fn set_cell_fg_color(&mut self, row: usize, col: usize, color: u32) {
        let old_style = self.get_cell_style(row, col);

        if let Some(cell) = self.grid.get_cell_mut(row, col) {
            cell.fg_color = Some(color);
        } else {
            let mut cell = Cell::empty();
            cell.fg_color = Some(color);
            self.grid.set_cell(row, col, cell);
        }

        let new_style = self.get_cell_style(row, col);
        let Some(row) = self.grid.row_id(row) else {
            return;
        };
        let action = EditAction::SetStyle {
            row,
            col,
            old_style,
            new_style,
        };
        self.undo_redo.record_action(action);
    }

    /// Set font style for a cell
    pub fn set_cell_font_style(&mut self, row: usize, col: usize, bold: bool, italic: bool) {
        let old_style = self.get_cell_style(row, col);

        if let Some(cell) = self.grid.get_cell_mut(row, col) {
            cell.font_bold = bold;
            cell.font_italic = italic;
        } else {
            let mut cell = Cell::empty();
            cell.font_bold = bold;
            cell.font_italic = italic;
            self.grid.set_cell(row, col, cell);
        }

        let new_style = self.get_cell_style(row, col);
        let Some(row) = self.grid.row_id(row) else {
            return;
        };
        let action = EditAction::SetStyle {
            row,
            col,
            old_style,
            new_style,
        };
        self.undo_redo.record_action(action);
    }

    /// Clear background color for a cell
    pub fn clear_cell_bg_color(&mut self, row: usize, col: usize) {
        let old_style = self.get_cell_style(row, col);

        if let Some(cell) = self.grid.get_cell_mut(row, col) {
            cell.bg_color = None;
        }

        let new_style = self.get_cell_style(row, col);
        let Some(row) = self.grid.row_id(row) else {
            return;
        };
        let action = EditAction::SetStyle {
            row,
            col,
            old_style,
            new_style,
        };
        self.undo_redo.record_action(action);
    }

    /// Clear foreground color for a cell
    pub fn clear_cell_fg_color(&mut self, row: usize, col: usize) {
        let old_style = self.get_cell_style(row, col);

        if let Some(cell) = self.grid.get_cell_mut(row, col) {
            cell.fg_color = None;
        }

        let new_style = self.get_cell_style(row, col);
        let Some(row) = self.grid.row_id(row) else {
            return;
        };
        let action = EditAction::SetStyle {
            row,
            col,
            old_style,
            new_style,
        };
        self.undo_redo.record_action(action);
    }

    /// Set cell style (background, foreground, font) in one call
    pub fn set_cell_style(
        &mut self,
        row: usize,
        col: usize,
        bg_color: Option<u32>,
        fg_color: Option<u32>,
        bold: bool,
        italic: bool,
    ) {
        let old_style = self.get_cell_style(row, col);

        if let Some(cell) = self.grid.get_cell_mut(row, col) {
            cell.bg_color = bg_color;
            cell.fg_color = fg_color;
            cell.font_bold = bold;
            cell.font_italic = italic;
        } else {
            let mut cell = Cell::empty();
            cell.bg_color = bg_color;
            cell.fg_color = fg_color;
            cell.font_bold = bold;
            cell.font_italic = italic;
            self.grid.set_cell(row, col, cell);
        }

        let new_style = self.get_cell_style(row, col);
        let Some(row) = self.grid.row_id(row) else {
            return;
        };
        let action = EditAction::SetStyle {
            row,
            col,
            old_style,
            new_style,
        };
        self.undo_redo.record_action(action);
    }

    /// Set custom border for a cell (top, right, bottom, or left)
    /// side: 0=top, 1=right, 2=bottom, 3=left
    pub fn set_cell_border(&mut self, row: usize, col: usize, side: u8, color: u32, width: f32) {
        // Get or create borders for this cell
        let mut borders = self
            .grid
            .get_cell_borders(row, col)
            .cloned()
            .unwrap_or_default();

        let border = Some(CellBorder { color, width });
        match side {
            0 => borders.top = border,
            1 => borders.right = border,
            2 => borders.bottom = border,
            3 => borders.left = border,
            _ => {}
        }

        self.grid.set_cell_borders_at(row, col, borders);
    }

    /// Set all borders for a cell at once
    pub fn set_cell_borders(&mut self, row: usize, col: usize, color: u32, width: f32) {
        let border = Some(CellBorder { color, width });
        let borders = CellBorders {
            top: border.clone(),
            right: border.clone(),
            bottom: border.clone(),
            left: border,
        };
        self.grid.set_cell_borders_at(row, col, borders);
    }

    /// Clear border for a cell side
    /// side: 0=top, 1=right, 2=bottom, 3=left, 4=all
    pub fn clear_cell_border(&mut self, row: usize, col: usize, side: u8) {
        if side == 4 {
            // Clear all borders by removing the entry
            self.grid.remove_cell_borders(row, col);
        } else if let Some(borders) = self.grid.get_cell_borders(row, col) {
            // Clone borders and modify
            let mut new_borders = borders.clone();
            match side {
                0 => new_borders.top = None,
                1 => new_borders.right = None,
                2 => new_borders.bottom = None,
                3 => new_borders.left = None,
                _ => {}
            }
            // If all borders are None, remove the entry; otherwise update it
            if new_borders.top.is_none()
                && new_borders.right.is_none()
                && new_borders.bottom.is_none()
                && new_borders.left.is_none()
            {
                self.grid.remove_cell_borders(row, col);
            } else {
                self.grid.set_cell_borders_at(row, col, new_borders);
            }
        }
    }

    // ========== Column Grouping API ==========

    /// Add a column group for multi-level headers
    /// @param label - Group label text
    /// @param start_col - First column in group (0-indexed)
    /// @param end_col - Last column in group (0-indexed, inclusive)
    /// @param level - Header level (0 = top level, 1 = second level, etc.)
    pub fn add_column_group(
        &mut self,
        label: String,
        start_col: usize,
        end_col: usize,
        level: usize,
    ) {
        self.grid.add_column_group(label, start_col, end_col, level);
    }

    /// Clear all column groups (revert to single-level headers)
    pub fn clear_column_groups(&mut self) {
        self.grid.clear_column_groups();
    }
}
