use crate::*;

#[wasm_bindgen]
impl Sheetflow {
    /// Insert a row at the specified position
    pub fn insert_row(&mut self, at_index: usize) {
        if at_index > self.grid.row_count() {
            return;
        }
        let id = self.grid.insert_row(at_index);
        self.undo_redo.record_action(EditAction::InsertRow {
            index: at_index,
            id,
        });
        self.invalidate_positions();
        self.viewport.update_visible_range(&self.grid);
    }

    /// Delete a row at the specified position
    pub fn delete_row(&mut self, index: usize) {
        self.remove_rows(&[index]);
    }

    fn remove_rows(&mut self, indices: &[usize]) -> usize {
        let rows = self.grid.delete_rows(indices);
        let count = rows.len();
        if count > 0 {
            self.undo_redo
                .record_action(EditAction::DeleteRows { rows });
            self.invalidate_positions();
            self.viewport.update_visible_range(&self.grid);
            self.needs_full_render = true;
        }
        count
    }

    /// Delete multiple rows at once
    /// @param indices - JSON array of row indices to delete, e.g., "[0, 2, 5]"
    pub fn delete_rows(&mut self, indices_json: String) -> Result<(), JsValue> {
        // Parse indices
        let indices: Vec<usize> =
            serde_json::from_str(&indices_json).map_err(|e| GridError::InvalidJson {
                error: format!("Failed to parse indices: {}", e),
            })?;

        self.remove_rows(&indices);
        Ok(())
    }

    /// Get unique row indices from selected cells
    /// Returns JSON array of row indices, e.g., "[0, 2, 5]"
    pub fn get_selected_row_indices(&self) -> String {
        let rows = self.selection.get_selected_row_indices();
        serde_json::to_string(&rows).unwrap_or_else(|_| "[]".to_string())
    }

    /// Insert a column at the specified position
    pub fn insert_column(&mut self, at_index: usize) {
        if at_index > self.grid.col_count() {
            return;
        }
        self.undo_redo
            .record_action(EditAction::InsertColumn { index: at_index });
        self.grid.insert_column(at_index);
        self.invalidate_positions();
        self.viewport.update_visible_range(&self.grid);
    }

    /// Delete a column at the specified position
    pub fn delete_column(&mut self, index: usize) {
        if index >= self.grid.col_count() || self.grid.col_count() <= 1 {
            return;
        }
        self.undo_redo.record_action(EditAction::DeleteColumn {
            filter: self.grid.filters.columns.get(&index).cloned(),
            index,
            config: self.grid.column_configs[index].clone().into(),
            width: self.grid.col_width(index),
            cells: self.grid.get_column_cells(index),
            borders: self.grid.column_borders(index),
        });
        self.grid.delete_column(index);
        self.invalidate_positions();
        self.viewport.update_visible_range(&self.grid);
    }

    /// Delete all empty rows (rows with no non-empty cells)
    pub fn delete_empty_rows(&mut self) -> usize {
        let mut rows_to_delete = Vec::new();

        // Find all empty rows
        for row in 0..self.grid.row_count() {
            let mut is_empty = true;
            for col in 0..self.grid.col_count() {
                if !self.grid.get_value(row, col).is_empty() {
                    is_empty = false;
                    break;
                }
            }
            if is_empty {
                rows_to_delete.push(row);
            }
        }

        self.remove_rows(&rows_to_delete)
    }
}
