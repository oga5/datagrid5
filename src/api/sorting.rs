use crate::*;

#[wasm_bindgen]
impl DataGrid {
    /// Sort by column
    pub fn sort_by_column(&mut self, col: usize, ascending: bool) {
        self.grid.sort_by_column(col, ascending);
        self.invalidate_positions();
        self.viewport.update_visible_range(&self.grid);
    }

    /// Toggle sort on column (click column header)
    pub fn toggle_column_sort(&mut self, col: usize) {
        // If already sorting by this column, toggle direction
        if self.grid.sort_column == Some(col) {
            self.sort_by_column(col, !self.grid.sort_ascending);
        } else {
            // Otherwise, sort ascending
            self.sort_by_column(col, true);
        }
    }

    /// Get sort state for a column as JSON object
    /// Returns: "{\"is_sorted\": true/false, \"is_ascending\": true/false}"
    pub fn get_column_sort_state(&self, col: usize) -> String {
        let (is_sorted, is_ascending) = if self.grid.sort_column == Some(col) {
            (true, self.grid.sort_ascending)
        } else {
            (false, true)
        };
        format!(
            r#"{{"is_sorted":{},"is_ascending":{}}}"#,
            is_sorted, is_ascending
        )
    }

    /// Add column to multi-column sort (for Shift+Click)
    pub fn add_multi_column_sort(&mut self, col: usize, ascending: bool) {
        self.grid.add_sort_column(col, ascending);
        self.invalidate_positions();
        self.viewport.update_visible_range(&self.grid);
    }

    /// Toggle column in multi-column sort
    pub fn toggle_multi_column_sort(&mut self, col: usize) {
        // Check if column is already in sort list
        let existing = self
            .grid
            .sort_columns
            .iter()
            .find(|(c, _)| *c == col)
            .map(|(_, asc)| *asc);

        match existing {
            Some(true) => {
                // Currently ascending, switch to descending
                self.add_multi_column_sort(col, false);
            }
            Some(false) => {
                // Currently descending, remove from sort
                self.grid.sort_columns.retain(|(c, _)| *c != col);
                if self.grid.sort_columns.is_empty() {
                    self.grid.sort_column = None;
                } else {
                    self.grid.sort_by_multiple_columns();
                    self.invalidate_positions();
                }
                self.viewport.update_visible_range(&self.grid);
            }
            None => {
                // Not in sort list, add as ascending
                self.add_multi_column_sort(col, true);
            }
        }
    }

    /// Clear multi-column sort
    pub fn clear_multi_column_sort(&mut self) {
        self.grid.clear_multi_column_sort();
        self.viewport.update_visible_range(&self.grid);
    }

    /// Get multi-column sort state as JSON array of [col, ascending] pairs
    /// Returns: "[[col1, 1], [col2, 0], ...]" where 1=ascending, 0=descending
    pub fn get_multi_column_sort_state(&self) -> String {
        let state: Vec<Vec<u32>> = self
            .grid
            .sort_columns
            .iter()
            .map(|(col, asc)| vec![*col as u32, if *asc { 1 } else { 0 }])
            .collect();
        serde_json::to_string(&state).unwrap_or_else(|_| "[]".to_string())
    }

    /// Check if a column is in multi-column sort
    /// Returns JSON: "{\"is_sorted\": bool, \"is_ascending\": bool, \"sort_priority\": number}"
    pub fn get_column_multi_sort_state(&self, col: usize) -> String {
        if let Some((priority, (_, ascending))) = self
            .grid
            .sort_columns
            .iter()
            .enumerate()
            .find(|(_, (c, _))| *c == col)
        {
            format!(
                r#"{{"is_sorted":true,"is_ascending":{},"sort_priority":{}}}"#,
                ascending, priority
            )
        } else {
            r#"{"is_sorted":false,"is_ascending":true,"sort_priority":-1}"#.to_string()
        }
    }

    pub(crate) fn invalidate_positions(&mut self) {
        self.clear_selection();
        self.end_edit();
        self.search.clear_search();
        self.needs_full_render = true;
    }
}
