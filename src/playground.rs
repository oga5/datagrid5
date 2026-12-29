//! Canvas-independent adapter for the static demo's virtual table.
use crate::{CellValue, DataType, EditAction, Grid, UndoRedoState, Viewport};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Playground {
    grid: Grid,
    history: UndoRedoState,
    viewport: Viewport,
}

#[wasm_bindgen]
impl Playground {
    #[wasm_bindgen(constructor)]
    pub fn new(rows: usize, cols: usize) -> Self {
        let mut grid = Grid::new(rows, cols);
        grid.reserve_cells(rows * cols);
        for (col, config) in grid.column_configs.iter_mut().enumerate() {
            if matches!(col, 3..=5 | 8..) {
                config.data_type = DataType::Number;
            }
        }
        Self {
            grid,
            history: UndoRedoState::new(),
            viewport: Viewport::new(1., 1.),
        }
    }
    pub fn load(&mut self, start: usize, json: &str) -> Result<(), JsValue> {
        let data: Vec<Vec<serde_json::Value>> =
            serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        for (r, row) in data.into_iter().enumerate() {
            for (c, value) in row.into_iter().enumerate() {
                let cell = match value {
                    serde_json::Value::String(s) => CellValue::Text(s),
                    serde_json::Value::Number(n) => CellValue::Number(n.as_f64().unwrap()),
                    _ => return Err(JsValue::from_str("Expected text or number")),
                };
                self.grid.set_value(start + r, c, cell);
            }
        }
        Ok(())
    }
    pub fn value(&self, row: usize, col: usize) -> String {
        self.grid.get_value_string(row, col)
    }
    pub fn id(&self, row: usize) -> Option<usize> {
        self.grid.row_id(row)
    }
    pub fn reset_order(&mut self) {
        let mut positions = vec![0; self.grid.row_count()];
        for row in 0..positions.len() {
            positions[self.grid.row_id(row).unwrap()] = row;
        }
        self.grid.reorder(&positions);
    }

    pub fn sort(&mut self, col: usize, ascending: bool) {
        self.grid.sort_by_column(col, ascending);
    }
    pub fn edit(&mut self, row: usize, col: usize, text: &str) -> bool {
        let Some(change) = self.grid.edit(row, col, text) else {
            return false;
        };
        self.history.record_action(EditAction::SetMultipleCells {
            cells: vec![change],
        });
        true
    }
    /// Row indices follow the filtered view. A single field fills the destination.
    pub fn paste(&mut self, rows: &[u32], col: usize, width: usize, text: &str) -> usize {
        let end = col.saturating_add(width).min(self.grid.col_count());
        let mut changes = Vec::new();
        let mut skipped = 0;
        let mut apply = |r: usize, c: usize, value: &str| {
            let row = rows[r] as usize;
            if c == 5
                || !self.grid.valid_input(row, c, value)
                || self.grid.parse_value(c, value).is_none()
            {
                skipped += 1;
            } else if let Some(change) = self.grid.edit(row, c, value) {
                changes.push(change);
            }
        };
        if text.contains(['\n', '\t']) {
            for (r, c, value) in
                crate::features::clipboard::paste_entries(text, 0, col, rows.len(), end)
            {
                apply(r, c, value);
            }
        } else {
            for r in 0..rows.len() {
                for c in col..end {
                    apply(r, c, text);
                }
            }
        }
        if !changes.is_empty() {
            self.history
                .record_action(EditAction::SetMultipleCells { cells: changes });
        }
        skipped
    }

    pub fn undo(&mut self) -> bool {
        self.history.undo(&mut self.grid, &mut self.viewport)
    }
    pub fn redo(&mut self) -> bool {
        self.history.redo(&mut self.grid, &mut self.viewport)
    }
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paste_uses_view_order_and_one_undo_per_operation() {
        let mut data = Playground::new(3, 6);
        assert_eq!(data.paste(&[2, 0], 0, 2, "A\tB\r\nC\tD"), 0);
        assert_eq!(data.value(2, 0), "A");
        assert_eq!(data.value(0, 1), "D");
        assert_eq!(data.paste(&[2, 0], 0, 2, "X"), 0);
        assert_eq!(data.value(0, 0), "X");
        assert_eq!(data.value(2, 1), "X");
        assert_eq!(data.value(1, 1), "");
        assert!(data.undo());
        assert_eq!(data.value(0, 1), "D");
        assert_eq!(data.value(2, 0), "A");
        assert_eq!(data.paste(&[0], 3, 3, "bad\t10\t12"), 2);
        assert_eq!(data.value(0, 4), "10");
    }
    #[test]
    fn edits_follow_records_after_sort_and_reset() {
        let mut data = Playground::new(2, 4);
        data.load(0, r#"[["A","IT","Trial",120],["B","IT","Trial",30]]"#)
            .unwrap();
        data.sort(3, true);
        assert_eq!(data.value(0, 0), "B");
        assert!(data.edit(0, 3, "45"));
        data.reset_order();
        assert_eq!(data.value(1, 3), "45");
        assert!(data.undo());
        assert_eq!(data.value(1, 3), "30");
        assert!(data.redo());
        assert_eq!(data.value(1, 3), "45");
    }
}
