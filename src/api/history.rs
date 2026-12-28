use crate::*;

#[wasm_bindgen]
impl DataGrid {
    /// Undo last edit action
    pub fn undo(&mut self) -> bool {
        let result = self.undo_redo.undo(&mut self.grid, &mut self.viewport);
        self.needs_full_render |= result;
        result
    }

    /// Redo last undone action
    pub fn redo(&mut self) -> bool {
        let result = self.undo_redo.redo(&mut self.grid, &mut self.viewport);
        self.needs_full_render |= result;
        result
    }

    /// Check if undo is available
    pub fn can_undo(&self) -> bool {
        self.undo_redo.can_undo()
    }

    /// Check if redo is available
    pub fn can_redo(&self) -> bool {
        self.undo_redo.can_redo()
    }

    /// Get undo stack size
    pub fn get_undo_count(&self) -> usize {
        self.undo_redo.get_undo_count()
    }

    /// Get redo stack size
    pub fn get_redo_count(&self) -> usize {
        self.undo_redo.get_redo_count()
    }

    /// Clear undo history (useful after initial data load)
    pub fn clear_undo_history(&mut self) {
        self.undo_redo.clear_undo_history();
    }

    /// Clear redo history
    pub fn clear_redo_history(&mut self) {
        self.undo_redo.clear_redo_history();
    }
}
