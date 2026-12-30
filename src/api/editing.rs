use crate::*;

#[wasm_bindgen]
impl Sheetflow {
    /// Start editing a cell (called from JavaScript)
    pub fn start_edit(&mut self, row: usize, col: usize) -> bool {
        // Use the EditingState's start_edit method
        self.editing.start_edit(row, col, &self.grid)
    }

    /// End editing mode
    pub fn end_edit(&mut self) {
        // Use the EditingState's end_edit method
        self.editing.end_edit();
    }

    /// Check if currently editing
    pub fn is_editing(&self) -> bool {
        // Use the EditingState's is_editing method
        self.editing.is_editing()
    }

    /// Update cell value during editing
    pub fn update_cell_value(&mut self, row: usize, col: usize, value: String) {
        if self.editing.editing_cell == Some((row, col)) {
            self.set_cell_value(row, col, &value);
        }
    }
}
