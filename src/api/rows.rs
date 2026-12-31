use crate::*;

#[wasm_bindgen]
impl Sheetflow {
    pub fn is_added_row(&self, row: usize) -> bool {
        self.grid
            .row_id(row)
            .is_some_and(|id| id >= self.grid.initial_rows)
    }
    pub fn is_row_pending(&self, row: usize) -> bool {
        self.grid.pending(row)
    }
    pub fn pending_row_ids(&self) -> Vec<u32> {
        let mut ids: Vec<_> = self
            .grid
            .pending_deletions
            .iter()
            .map(|&id| id as u32)
            .collect();
        ids.sort_unstable();
        ids
    }
    pub fn delete_selected_rows(&mut self, rows: &[u32], defer: bool) -> bool {
        let Some(action) = self.grid.change_rows(rows, defer, false) else {
            return false;
        };
        self.record_rows(action);
        true
    }
    pub fn cancel_row_deletion(&mut self, rows: &[u32]) -> bool {
        let Some(action) = self.grid.change_rows(rows, false, true) else {
            return false;
        };
        self.record_rows(action);
        true
    }
    fn record_rows(&mut self, action: EditAction) {
        let before = self.capture_view();
        self.invalidate_positions();
        self.viewport
            .set_scroll(self.viewport.scroll_x, self.viewport.scroll_y, &self.grid);
        self.undo_redo
            .record_with_view(action, before, self.capture_view());
        self.viewport.update_visible_range(&self.grid);
        self.needs_full_render = true;
    }
    pub fn insert_rows(&mut self, index: usize, count: usize) -> bool {
        let Some(action) = self.grid.insert_batch(index, count) else {
            return false;
        };
        self.record_rows(action);
        true
    }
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
