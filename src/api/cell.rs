use crate::*;

#[wasm_bindgen]
impl Sheetflow {
    /// Load a row-major numeric rectangle without recording edits.
    pub fn load_numbers(&mut self, start: usize, col: usize, width: usize, values: &[f64]) -> bool {
        let loaded = self.grid.load_numbers(start, col, width, values);
        self.needs_full_render |= loaded;
        loaded
    }

    /// Configure types on empty columns. Formats can be changed independently.
    pub fn configure_column(&mut self, col: usize, json: &str) -> bool {
        let ok = self.grid.configure_column(col, json);
        self.needs_full_render |= ok;
        ok
    }
    pub fn column_format(&self, col: usize) -> String {
        serde_json::to_string(
            &self
                .grid
                .get_column_config(col)
                .map(|column| &column.format),
        )
        .unwrap_or_else(|_| "null".into())
    }
    pub fn column_default(&self, col: usize) -> String {
        self.grid.column_default(col)
    }
    pub fn column_readonly(&self, col: usize) -> bool {
        !self.grid.is_column_editable(col)
    }
    pub fn set_column_readonly(&mut self, col: usize, readonly: bool) {
        if col < self.grid.col_count() && self.column_readonly(col) != readonly {
            self.grid.set_column_editable(col, !readonly);
            self.undo_redo
                .record_action(EditAction::ColumnReadonly { col, readonly });
            self.needs_full_render = true;
        }
    }
    pub fn has_cell_settings(&self, row: usize, col: usize) -> bool {
        self.grid.cell_settings(row, col).is_some()
    }
    pub fn configure_cell(&mut self, row: usize, col: usize, json: &str) -> bool {
        let Some(action) = self.grid.configure_cell(row, col, json) else {
            return false;
        };
        self.undo_redo.record_action(action);
        self.needs_full_render = true;
        true
    }
    pub fn cell_type(&self, row: usize, col: usize) -> String {
        self.grid
            .cell_type(row, col)
            .map_or("", |t| t.name())
            .into()
    }
    pub fn cell_settings(&self, row: usize, col: usize) -> String {
        self.grid
            .cell_settings(row, col)
            .map_or_else(|| "{}".into(), |s| serde_json::to_string(s).unwrap())
    }
    pub fn can_edit(&self, row: usize, col: usize) -> bool {
        self.grid.can_edit(row, col)
    }
    pub fn display_value(&self, row: usize, col: usize) -> String {
        self.grid.display_text(row, col)
    }
    pub fn column_type(&self, col: usize) -> String {
        self.grid
            .get_column_config(col)
            .map_or("", |c| c.data_type.name())
            .into()
    }
    pub fn set_choice_provider(&mut self, col: usize, provider: js_sys::Function) -> bool {
        self.grid.set_choice_provider(col, provider)
    }
    pub fn cell_choices(&self, row: usize, col: usize) -> Result<js_sys::Array, JsValue> {
        self.grid.cell_choices(row, col)
    }
    pub fn column_choices(&self, col: usize) -> String {
        self.grid.get_column_config(col).map_or_else(
            || "[]".into(),
            |c| serde_json::to_string(&c.choices).unwrap(),
        )
    }

    pub fn column_widths(&self) -> Vec<f32> {
        (0..self.grid.col_count())
            .map(|c| self.grid.col_width(c))
            .collect()
    }
    pub fn set_column_width(&mut self, col: usize, width: f32) {
        let old = self.grid.col_width(col);
        self.grid.set_col_width(col, width);
        let new = self.grid.col_width(col);
        if old != new {
            self.record_widths(vec![(col, old, new)]);
        }
    }

    /// Set cell value
    pub fn set_cell_value(&mut self, row: usize, col: usize, value: &str) {
        self.apply_edits([(row, col, value)]);
    }

    /// Set cell value without recording to undo stack (useful for bulk data loading)
    pub fn set_cell_value_no_undo(&mut self, row: usize, col: usize, value: &str) {
        let Some(new_value) = self.grid.parse_value(row, col, value) else {
            return;
        };
        self.grid.set_value(row, col, new_value);
        self.needs_full_render |= self.grid.multiline_cols.contains(&col);

        // Mark cell as dirty for differential rendering
        self.dirty_cells.insert((row, col));
        // Note: We do NOT record to undo stack
    }

    /// Get cell value
    pub fn get_cell_value(&self, row: usize, col: usize) -> String {
        self.grid.get_value_string(row, col)
    }

    /// Get grid dimensions
    pub fn get_dimensions(&self) -> Vec<usize> {
        vec![self.grid.row_count(), self.grid.col_count()]
    }

    /// Get row count
    pub fn row_count(&self) -> usize {
        self.grid.row_count()
    }

    /// Get column count
    pub fn col_count(&self) -> usize {
        self.grid.col_count()
    }

    /// Get viewport info
    pub fn get_viewport_info(&self) -> String {
        format!(
            "Visible: rows {}-{}, cols {}-{}",
            self.viewport.first_visible_row,
            self.viewport.last_visible_row,
            self.viewport.first_visible_col,
            self.viewport.last_visible_col
        )
    }

    /// Get visible cell range for lazy loading (returns [first_row, last_row, first_col, last_col])
    pub fn get_visible_range(&self) -> Vec<usize> {
        vec![
            self.viewport.first_visible_row,
            self.viewport.last_visible_row,
            self.viewport.first_visible_col,
            self.viewport.last_visible_col,
        ]
    }

    /// Get viewport information as JSON string
    /// Returns: "[canvas_width, canvas_height, scroll_y, scroll_x]"
    pub fn get_viewport_info_array(&self) -> String {
        format!(
            "[{},{},{},{}]",
            self.viewport.canvas_width,
            self.viewport.canvas_height,
            self.viewport.scroll_y,
            self.viewport.scroll_x
        )
    }

    /// Get maximum scroll values as JSON string
    /// Returns: "[max_scroll_x, max_scroll_y]"
    pub fn get_max_scroll(&self) -> String {
        let header_offset_x = if self.grid.show_headers {
            self.grid.row_header_width
        } else {
            0.0
        };
        let header_offset_y = if self.grid.show_headers {
            self.grid.col_header_height
        } else {
            0.0
        };

        let viewport_width = self.viewport.canvas_width - header_offset_x;
        let viewport_height = self.viewport.canvas_height - header_offset_y;

        let max_scroll_x = (self.grid.total_width() - viewport_width).max(0.0);
        let max_scroll_y = (self.grid.total_height() - viewport_height).max(0.0);

        format!("[{},{}]", max_scroll_x, max_scroll_y)
    }
}
