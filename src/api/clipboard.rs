use crate::*;

#[wasm_bindgen]
impl Sheetflow {
    pub fn fill_text(
        &self,
        rows: &[u32],
        col: usize,
        width: usize,
        vertical: bool,
        steps: i32,
    ) -> String {
        self.grid.fill_text(rows, col, width, vertical, steps)
    }
    pub fn copy_range(&self, rows: &[u32], col: usize, width: usize) -> String {
        self.grid.copy_range(rows, col, width)
    }
    pub fn range_stats(&self, rows: &[u32], col: usize, width: usize) -> Vec<f64> {
        self.grid.range_stats(rows, col, width)
    }

    /// Copy selected cells to TSV (Tab-Separated Values) format
    /// Returns a string with cells separated by tabs and rows separated by newlines
    pub fn copy_selected_cells(&self) -> String {
        if self.selection.is_empty() {
            return String::new();
        }

        // Get sorted selected cells
        let cells = self.selection.get_cells_sorted();

        // Find the bounding box
        let min_row = cells.iter().map(|(r, _)| r).min().unwrap();
        let max_row = cells.iter().map(|(r, _)| r).max().unwrap();
        let min_col = cells.iter().map(|(_, c)| c).min().unwrap();
        let max_col = cells.iter().map(|(_, c)| c).max().unwrap();

        // Build TSV string
        let mut result = String::new();
        for row in *min_row..=*max_row {
            for col in *min_col..=*max_col {
                if self.selection.is_selected(row, col) {
                    let value = self.grid.get_value_string(row, col);
                    crate::features::clipboard::write_field(&mut result, &value);
                } else {
                    // Empty cell in the rectangular selection
                    result.push_str("");
                }

                if col < *max_col {
                    result.push('\t');
                }
            }
            if row < *max_row {
                result.push('\n');
            }
        }

        result
    }

    /// Cut selected cells (copy and then clear)
    pub fn cut_selected_cells(&mut self) -> String {
        // First copy the cells
        let clipboard_text = self.copy_selected_cells();

        self.apply_edits(
            self.selection
                .get_cells()
                .into_iter()
                .map(|(r, c)| (r, c, "")),
        );
        clipboard_text
    }

    /// Paste cells from TSV (Tab-Separated Values) format
    /// Pastes starting from the current focus cell
    pub fn paste_cells(&mut self, tsv_text: String) -> Result<(), GridError> {
        if tsv_text.is_empty() {
            return Ok(());
        }

        let data = crate::features::clipboard::parse_bounded(
            &tsv_text,
            self.grid.row_count(),
            self.grid.col_count(),
        )
        .map_err(|reason| GridError::PasteFailed {
            reason: reason.into(),
        })?;
        if data.len() == 1 && data[0].len() == 1 && !self.selection.is_empty() {
            let value = data[0][0].as_ref();
            crate::features::clipboard::check_fill(self.selection.get_selection_count(), value)
                .map_err(|reason| GridError::PasteFailed {
                    reason: reason.into(),
                })?;
            let cells = self.selection.get_cells_sorted();
            self.paste_checked(cells.iter().map(|&(r, c)| (r, c, value)))?;
            return Ok(());
        }

        // Determine starting position (focus cell or first selected cell)
        let (start_row, start_col) = if let Some(anchor) = self.selection.get_selection_anchor() {
            anchor
        } else if !self.selection.is_empty() {
            let cells = self.selection.get_cells_sorted();
            cells[0]
        } else {
            return Err(GridError::PasteFailed {
                reason: "No cell selected for paste".to_string(),
            });
        };

        let rows = self.grid.row_count();
        let cols = self.grid.col_count();
        if data.len() > rows.saturating_sub(start_row)
            || data
                .iter()
                .any(|line| line.len() > cols.saturating_sub(start_col))
        {
            return Err(GridError::PasteFailed {
                reason: "Paste exceeds grid bounds".into(),
            });
        }
        self.paste_checked(crate::features::clipboard::paste_entries(
            &data, start_row, start_col, rows, cols,
        ))
    }
}

impl Sheetflow {
    fn paste_checked<'a>(
        &mut self,
        entries: impl Iterator<Item = (usize, usize, &'a str)>,
    ) -> Result<(), GridError> {
        let mut pending = Vec::new();
        for (row, col, text) in entries {
            let Some(value) = self.grid.validated_value(row, col, text) else {
                return Err(GridError::PasteFailed {
                    reason: format!(
                        "{}{}: invalid {} value or protected cell",
                        Grid::get_col_name(col),
                        row + 1,
                        self.cell_type(row, col)
                    ),
                });
            };
            pending.push((row, col, value));
        }
        let mut changes = Vec::new();
        for (row, col, value) in pending {
            if let Some(change) = self.grid.apply_validated(row, col, value) {
                self.dirty_cells.insert((row, col));
                changes.push(change);
            }
        }
        self.record_edits(changes);
        Ok(())
    }
}
