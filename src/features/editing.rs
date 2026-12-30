use crate::core::{Grid, Viewport};
use web_sys::MouseEvent;

/// Cell editing functionality for Sheetflow
#[derive(Default)]
pub struct EditingState {
    pub is_editing: bool,
    pub editing_cell: Option<(usize, usize)>,
}

impl EditingState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start editing a cell
    pub fn start_edit(&mut self, row: usize, col: usize, grid: &Grid) -> bool {
        if !grid.can_edit(row, col) {
            return false;
        }
        self.is_editing = true;
        self.editing_cell = Some((row, col));

        log::debug!("Started editing cell: ({}, {})", row, col);
        true
    }

    /// End editing mode
    pub fn end_edit(&mut self) {
        self.is_editing = false;
        self.editing_cell = None;
        log::debug!("Ended editing");
    }

    /// Check if currently editing
    pub fn is_editing(&self) -> bool {
        self.is_editing
    }

    /// Get the currently editing cell
    #[allow(dead_code)]
    pub fn editing_cell(&self) -> Option<(usize, usize)> {
        self.editing_cell
    }

    /// Get cell position for editing (returns canvas coordinates)
    pub fn get_cell_edit_rect(
        &self,
        row: usize,
        col: usize,
        grid: &Grid,
        viewport: &Viewport,
    ) -> Vec<f32> {
        // Account for header offsets
        let x = grid.row_header_width + grid.col_x_position(col) - viewport.scroll_x;
        let y = grid.col_header_height + grid.row_y_position(row) - viewport.scroll_y;
        let width = grid.col_width(col);
        let height = grid.row_height(row);

        vec![x, y, width, height]
    }

    /// Handle double-click for editing
    #[allow(dead_code)]
    pub fn handle_double_click(
        &mut self,
        event: MouseEvent,
        grid: &Grid,
        viewport: &Viewport,
    ) -> Option<Vec<usize>> {
        let x = event.offset_x() as f32;
        let y = event.offset_y() as f32;

        // Get cell at click position
        if let Some((row, col)) = viewport.canvas_to_cell(x, y, grid) {
            if self.start_edit(row, col, grid) {
                return Some(vec![row, col]);
            }
        }

        None
    }
}
