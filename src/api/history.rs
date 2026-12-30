use crate::*;

#[wasm_bindgen]
impl Sheetflow {
    /// Undo last edit action
    pub fn undo(&mut self) -> bool {
        self.replay(false)
    }

    /// Redo last undone action
    pub fn redo(&mut self) -> bool {
        self.replay(true)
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

impl Sheetflow {
    pub(crate) fn capture_view(&self) -> features::undo_redo::ViewState {
        features::undo_redo::ViewState {
            scroll: (self.viewport.scroll_x, self.viewport.scroll_y),
            anchor: self.selection.selection_anchor,
            cells: self.selection.get_cells(),
        }
    }
    fn replay(&mut self, redo: bool) -> bool {
        let view = self.undo_redo.next_view(redo).cloned();
        let changed = if redo {
            self.undo_redo.redo(&mut self.grid, &mut self.viewport)
        } else {
            self.undo_redo.undo(&mut self.grid, &mut self.viewport)
        };
        if let Some(view) = view {
            self.selection.selection_anchor = view.anchor;
            self.selection.selected_cells = view.cells.into_iter().collect();
            self.viewport
                .set_scroll(view.scroll.0, view.scroll.1, &self.grid);
            self.search.clear_search();
        }
        self.needs_full_render |= changed;
        changed
    }
    pub(crate) fn record_widths(&mut self, changes: Vec<(usize, f32, f32)>) {
        if changes.is_empty() {
            return;
        }
        let view = self.capture_view();
        self.viewport.update_visible_range(&self.grid);
        self.undo_redo
            .record_with_view(EditAction::Widths(changes), view, self.capture_view());
        self.needs_full_render = true;
    }
}
