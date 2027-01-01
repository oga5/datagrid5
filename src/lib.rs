mod api;
mod core;
mod error;
mod features;
mod input;
#[cfg(feature = "playground")]
mod playground;
mod renderer;

use std::collections::HashSet;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, KeyboardEvent, MouseEvent, WheelEvent};

use core::{
    cell::CellBorder, Cell, CellBorders, CellValue, ColumnConfig, DataType, Grid, Viewport,
};
pub use error::GridError;
use features::{
    editing::EditingState, resize::ResizeState, search::SearchState, selection::SelectionState,
    undo_redo::UndoRedoState, CellStyle, EditAction,
};
use input::{KeyboardHandler, MouseHandler, NavigationCommand};
use renderer::{TextRenderer, WebGLRenderer};

// Use wee_alloc as the global allocator for smaller WASM size
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

/// Main Sheetflow control
#[wasm_bindgen]
pub struct Sheetflow {
    grid: Grid,
    viewport: Viewport,
    webgl_renderer: WebGLRenderer,
    text_renderer: TextRenderer,
    mouse_handler: MouseHandler,
    keyboard_handler: KeyboardHandler,
    webgl_canvas: HtmlCanvasElement,
    text_canvas: HtmlCanvasElement,
    // Feature modules
    editing: EditingState,
    selection: SelectionState,
    resize: ResizeState,
    search: SearchState,
    undo_redo: UndoRedoState,
    // Performance monitoring
    fps_samples: Vec<f64>, // Store last N frame times
    last_frame_time: f64,  // Timestamp of last frame
    frame_count: u32,      // Total frame count
    render_time_ms: f64,   // Last render time in ms
    // Differential rendering
    dirty_cells: HashSet<(usize, usize)>, // Cells that need re-rendering
    needs_full_render: bool,              // Flag to force full re-render
}

#[wasm_bindgen]
impl Sheetflow {
    /// Create a new Sheetflow from a container div ID with JSON options
    /// Creates canvases automatically inside the div
    pub fn from_container(container_id: &str, options_json: &str) -> Result<Sheetflow, JsValue> {
        // Set panic hook for better error messages
        #[cfg(feature = "console_error_panic_hook")]
        console_error_panic_hook::set_once();

        let document = web_sys::window()
            .ok_or("No window")?
            .document()
            .ok_or("No document")?;

        // Get container div
        let container =
            document
                .get_element_by_id(container_id)
                .ok_or_else(|| GridError::ElementNotFound {
                    element_id: container_id.to_string(),
                })?;

        // Parse options
        let options: serde_json::Value =
            serde_json::from_str(options_json).map_err(|e| GridError::InvalidJson {
                error: format!("Invalid JSON options: {}", e),
            })?;

        let rows = options["rows"].as_u64().unwrap_or(100) as usize;
        let cols = options["cols"].as_u64().unwrap_or(26) as usize;
        let width = options["width"].as_u64().unwrap_or(800) as u32;
        let height = options["height"].as_u64().unwrap_or(600) as u32;

        // Clear container
        container.set_inner_html("");

        // Set container style - don't use height: 100% as it causes layout issues with absolute positioned canvases
        let container_style = format!("position: relative; width: 100%; height: {}px;", height);
        container.set_attribute("style", &container_style)?;

        // Create WebGL canvas
        let webgl_canvas = document
            .create_element("canvas")
            .map_err(|_| "Failed to create WebGL canvas")?
            .dyn_into::<HtmlCanvasElement>()
            .map_err(|_| "Failed to cast to canvas")?;

        webgl_canvas.set_width(width);
        webgl_canvas.set_height(height);
        webgl_canvas.set_attribute("style", "position: absolute; top: 0; left: 0; z-index: 1;")?;

        // Create text overlay canvas
        let text_canvas = document
            .create_element("canvas")
            .map_err(|_| "Failed to create text canvas")?
            .dyn_into::<HtmlCanvasElement>()
            .map_err(|_| "Failed to cast to canvas")?;

        text_canvas.set_width(width);
        text_canvas.set_height(height);
        text_canvas.set_attribute(
            "style",
            "position: absolute; top: 0; left: 0; z-index: 2; pointer-events: none;",
        )?;

        // Append canvases to container
        container.append_child(&webgl_canvas)?;
        container.append_child(&text_canvas)?;

        let canvas_width = width as f32;
        let canvas_height = height as f32;

        let mut grid = if options["dense"] == false {
            Grid::sparse(rows, cols)
        } else {
            Grid::new(rows, cols)
        };

        // Parse column configurations
        if let Some(columns) = options["columns"].as_array() {
            for (col_idx, col_config) in columns.iter().enumerate() {
                if col_idx >= cols {
                    break;
                }

                let display_name = col_config["display_name"]
                    .as_str()
                    .unwrap_or(&Grid::column_index_to_letter(col_idx))
                    .to_string();

                let internal_name = col_config["internal_name"]
                    .as_str()
                    .unwrap_or(&format!("col_{}", col_idx))
                    .to_string();

                let col_width = col_config["width"].as_f64().unwrap_or(100.0) as f32;

                let data_type = serde_json::from_value::<DataType>(col_config["data_type"].clone())
                    .unwrap_or(DataType::Text);
                let editable = col_config["readonly"]
                    .as_bool()
                    .map(|v| !v)
                    .or_else(|| col_config["editable"].as_bool())
                    .unwrap_or(true);
                let visible = col_config["visible"].as_bool().unwrap_or(true);
                let sortable = col_config["sortable"].as_bool().unwrap_or(true);
                let filterable = col_config["filterable"].as_bool().unwrap_or(true);

                let mut config = ColumnConfig::new(display_name, internal_name);
                config.width = col_width;
                config.data_type = data_type;
                config.choices =
                    serde_json::from_value(col_config["choices"].clone()).unwrap_or_default();
                config.scale = col_config["scale"].as_u64().unwrap_or(2).min(28) as u32;
                config.format =
                    serde_json::from_value(col_config["format"].clone()).unwrap_or_default();
                config.editable = editable;
                config.visible = visible;
                config.sortable = sortable;
                config.filterable = filterable;

                grid.set_column_config(col_idx, config);
            }
        }

        // Formula defaults may refer to later columns.
        if let Some(columns) = options["columns"].as_array() {
            for (i, cfg) in columns.iter().take(cols).enumerate() {
                if let Some(value) = cfg.get("default_value") {
                    if !grid.configure_column(
                        i,
                        &serde_json::json!({"default_value":value}).to_string(),
                    ) {
                        return Err(JsValue::from_str(&format!(
                            "Invalid default for column {i}"
                        )));
                    }
                }
            }
        }
        // Apply grid-wide options
        grid.frozen_bottom_rows = options["frozen_bottom_rows"].as_u64().unwrap_or(0) as usize;
        grid.frozen_rows = options["frozen_rows"].as_u64().unwrap_or(0) as usize;
        grid.frozen_cols = options["frozen_cols"].as_u64().unwrap_or(0) as usize;
        grid.readonly = options["readonly"].as_bool().unwrap_or(false);
        grid.show_headers = options["show_headers"].as_bool().unwrap_or(true);
        grid.show_grid_lines = options["show_grid_lines"].as_bool().unwrap_or(true);
        grid.enable_context_menu = options["enable_context_menu"].as_bool().unwrap_or(true);
        grid.enable_row_selection = options["enable_row_selection"].as_bool().unwrap_or(true);
        grid.enable_col_selection = options["enable_col_selection"].as_bool().unwrap_or(true);
        grid.alternate_row_colors = options["alternate_row_colors"].as_bool().unwrap_or(false);

        if let Some(row_header_width) = options["row_header_width"].as_f64() {
            grid.row_header_width = row_header_width as f32;
        }
        if let Some(col_header_height) = options["col_header_height"].as_f64() {
            grid.col_header_height = col_header_height as f32;
        }

        let mut viewport = Viewport::new(canvas_width, canvas_height);
        viewport.update_visible_range(&grid);

        let webgl_renderer =
            WebGLRenderer::new(&webgl_canvas).map_err(|e: GridError| JsValue::from(e))?;

        let text_renderer =
            TextRenderer::new(&text_canvas).map_err(|e: GridError| JsValue::from(e))?;

        let mouse_handler = MouseHandler::new();
        let keyboard_handler = KeyboardHandler::new();

        Ok(Sheetflow {
            grid,
            viewport,
            webgl_renderer,
            text_renderer,
            mouse_handler,
            keyboard_handler,
            webgl_canvas,
            text_canvas,
            editing: EditingState::new(),
            selection: SelectionState::new(),
            resize: ResizeState::new(),
            search: SearchState::new(),
            undo_redo: UndoRedoState::new(),
            fps_samples: Vec::new(),
            last_frame_time: 0.0,
            frame_count: 0,
            render_time_ms: 0.0,
            dirty_cells: HashSet::new(),
            needs_full_render: true,
        })
    }

    /// Create a new Sheetflow instance with two canvas IDs (WebGL and text overlay)
    #[wasm_bindgen(constructor)]
    pub fn new(
        webgl_canvas_id: &str,
        text_canvas_id: &str,
        rows: usize,
        cols: usize,
    ) -> Result<Sheetflow, JsValue> {
        // Set panic hook for better error messages
        #[cfg(feature = "console_error_panic_hook")]
        console_error_panic_hook::set_once();

        let document = web_sys::window()
            .ok_or("No window")?
            .document()
            .ok_or("No document")?;

        // Get WebGL canvas
        let webgl_canvas = document
            .get_element_by_id(webgl_canvas_id)
            .ok_or("WebGL canvas not found")?
            .dyn_into::<HtmlCanvasElement>()
            .map_err(|_| "WebGL element is not a canvas")?;

        // Get text overlay canvas
        let text_canvas = document
            .get_element_by_id(text_canvas_id)
            .ok_or("Text canvas not found")?
            .dyn_into::<HtmlCanvasElement>()
            .map_err(|_| "Text element is not a canvas")?;

        let canvas_width = webgl_canvas.width() as f32;
        let canvas_height = webgl_canvas.height() as f32;

        let grid = Grid::new(rows, cols);

        let mut viewport = Viewport::new(canvas_width, canvas_height);
        viewport.update_visible_range(&grid);

        let webgl_renderer =
            WebGLRenderer::new(&webgl_canvas).map_err(|e: GridError| JsValue::from(e))?;

        let text_renderer =
            TextRenderer::new(&text_canvas).map_err(|e: GridError| JsValue::from(e))?;

        let mouse_handler = MouseHandler::new();
        let keyboard_handler = KeyboardHandler::new();

        Ok(Sheetflow {
            grid,
            viewport,
            webgl_renderer,
            text_renderer,
            mouse_handler,
            keyboard_handler,
            webgl_canvas,
            text_canvas,
            editing: EditingState::new(),
            selection: SelectionState::new(),
            resize: ResizeState::new(),
            search: SearchState::new(),
            undo_redo: UndoRedoState::new(),
            fps_samples: Vec::new(),
            last_frame_time: 0.0,
            frame_count: 0,
            render_time_ms: 0.0,
            dirty_cells: HashSet::new(),
            needs_full_render: true, // Start with full render
        })
    }

    /// Render canvas layers and return clipped HTML runs for the DOM wrapper.
    pub fn render_with_html(&self) -> String {
        self.text_renderer.html.replace(Some(Vec::new()));
        self.render();
        let list = self.text_renderer.html.take().unwrap_or_default();
        if list.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&list).unwrap_or_default()
        }
    }

    /// Render the grid
    pub fn render(&self) {
        // Render WebGL layer (grid lines and backgrounds)
        self.webgl_renderer
            .render(&self.grid, &self.viewport, &self.selection);

        // Render text layer on top with search highlight info
        self.text_renderer.render_with_search(
            &self.grid,
            &self.viewport,
            &self.selection,
            &self.search.search_results,
            self.search.current_search_index,
        );
    }

    /// Resize the grid
    pub fn resize(&mut self, width: f32, height: f32) {
        self.webgl_canvas.set_width(width as u32);
        self.webgl_canvas.set_height(height as u32);
        self.text_canvas.set_width(width as u32);
        self.text_canvas.set_height(height as u32);

        self.webgl_renderer.resize(width, height);
        self.viewport.resize(width, height);
        self.viewport.update_visible_range(&self.grid);

        // Mark for full re-render after resize
        self.needs_full_render = true;
    }

    /// Handle mouse wheel event for scrolling
    pub fn handle_wheel(&mut self, event: WheelEvent) {
        let delta_x = event.delta_x() as f32;
        let delta_y = event.delta_y() as f32;

        self.viewport.scroll_by(delta_x, delta_y, &self.grid);
        self.viewport.update_visible_range(&self.grid);
    }

    /// Handle mouse down event with modifier keys
    pub fn handle_mouse_down_with_modifiers(&mut self, event: MouseEvent, shift: bool, ctrl: bool) {
        let x = event.offset_x() as f32;
        let y = event.offset_y() as f32;

        // If currently editing, commit the edit before processing the click
        if self.is_editing() {
            self.end_edit();
        }

        // Check if clicked on column header (for sorting)
        if let Some(col) = self.viewport.canvas_to_column_header(x, y, &self.grid) {
            log::debug!("Clicked column header: {}", col);
            if ctrl {
                self.toggle_multi_column_sort(col);
            } else {
                self.toggle_column_sort(col);
            }
            return;
        }

        // Check if clicked on row header (already handled for row selection)
        if let Some(row) = self.viewport.canvas_to_row_header(x, y, &self.grid) {
            // Row header click - select entire row
            if shift
                && self.grid.col_count() > 0
                && self
                    .selection
                    .selection_anchor
                    .is_some_and(|(_, col)| col == 0)
            {
                self.selection.select_range(
                    row,
                    self.grid.col_count() - 1,
                    self.grid.row_count(),
                    self.grid.col_count(),
                );
            } else {
                self.select_row(row);
            }
            return;
        }

        // Check if clicked on a cell
        if let Some((row, col)) = self.viewport.canvas_to_cell(x, y, &self.grid) {
            if shift {
                // Shift+Click: Range selection
                self.select_range(row, col);
                self.mouse_handler.start_selection(x, y);
            } else if ctrl {
                // Ctrl+Click: Toggle selection
                self.toggle_cell_selection(row, col);
                self.mouse_handler.mouse_down(x, y);
            } else {
                // Normal click: Single selection and start drag selection
                self.select_single_cell(row, col);
                self.mouse_handler.start_selection(x, y);
            }

            self.mouse_handler.select_cell(row, col);
            log::debug!("Selected {} cells", self.selection.get_selection_count());
        } else {
            // Clicked outside grid, clear selection
            if !ctrl {
                self.clear_selection();
            }
            self.mouse_handler.selected_cell = None;
            self.mouse_handler.mouse_down(x, y);
        }
    }

    /// Handle mouse down event (legacy, for backward compatibility)
    pub fn handle_mouse_down(&mut self, event: MouseEvent) {
        self.handle_mouse_down_with_modifiers(event, false, false);
    }

    /// Handle mouse down at coordinates with modifier keys (for JavaScript)
    pub fn handle_mouse_down_at_with_modifiers(&mut self, x: f32, y: f32, shift: bool, ctrl: bool) {
        log::debug!("handle_mouse_down_at_with_modifiers: x={}, y={}", x, y);

        // If currently editing, commit the edit before processing the click
        if self.is_editing() {
            self.end_edit();
        }

        // Check if clicked on column header (for sorting)
        if let Some(col) = self.viewport.canvas_to_column_header(x, y, &self.grid) {
            log::debug!("Clicked column header: {}", col);
            if ctrl {
                self.toggle_multi_column_sort(col);
            } else {
                self.toggle_column_sort(col);
            }
            return;
        }

        // Check if clicked on row header (for row selection)
        if let Some(row) = self.viewport.canvas_to_row_header(x, y, &self.grid) {
            log::debug!("Clicked row header: {}", row);
            if shift
                && self.grid.col_count() > 0
                && self
                    .selection
                    .selection_anchor
                    .is_some_and(|(_, col)| col == 0)
            {
                self.selection.select_range(
                    row,
                    self.grid.col_count() - 1,
                    self.grid.row_count(),
                    self.grid.col_count(),
                );
            } else {
                self.select_row(row);
            }
            return;
        }

        // Check if clicked on a cell
        if let Some((row, col)) = self.viewport.canvas_to_cell(x, y, &self.grid) {
            log::debug!(
                "Clicked cell: ({}, {}), shift={}, ctrl={}",
                row,
                col,
                shift,
                ctrl
            );
            if shift {
                // Shift+Click: Range selection
                self.select_range(row, col);
                self.mouse_handler.start_selection(x, y);
            } else if ctrl {
                // Ctrl+Click: Toggle selection
                self.toggle_cell_selection(row, col);
                self.mouse_handler.mouse_down(x, y);
            } else {
                // Normal click: Single selection and start drag selection
                log::debug!("Calling select_single_cell({}, {})", row, col);
                self.select_single_cell(row, col);
                log::debug!(
                    "After select_single_cell, selected_cells.len={}",
                    self.selection.get_selection_count()
                );
                self.mouse_handler.start_selection(x, y);
            }

            self.mouse_handler.select_cell(row, col);
            log::debug!("Selected {} cells", self.selection.get_selection_count());
        } else {
            log::debug!("Clicked outside grid area");
            // Clicked outside grid, clear selection
            if !ctrl {
                self.clear_selection();
            }
            self.mouse_handler.selected_cell = None;
            self.mouse_handler.mouse_down(x, y);
        }
    }

    /// Handle mouse down at specific coordinates
    pub fn handle_mouse_down_at(&mut self, x: f32, y: f32) {
        log::debug!("handle_mouse_down_at called: x={}, y={}", x, y);

        // If currently editing, commit the edit before processing the click
        if self.is_editing() {
            self.end_edit();
        }

        // Check if clicked on column header (for sorting)
        if let Some(col) = self.viewport.canvas_to_column_header(x, y, &self.grid) {
            log::debug!("Clicked column header: {}", col);
            self.toggle_column_sort(col);
            return;
        }

        // Check if clicked on row header (already handled for row selection)
        if let Some(row) = self.viewport.canvas_to_row_header(x, y, &self.grid) {
            log::debug!("Clicked row header: {}", row);
            // Row header click - select entire row
            self.select_row(row);
            return;
        }

        // Check if clicked on a cell
        if let Some((row, col)) = self.viewport.canvas_to_cell(x, y, &self.grid) {
            log::debug!("Clicked cell: ({}, {})", row, col);
            // Normal click: Single selection and start drag selection
            self.select_single_cell(row, col);
            self.mouse_handler.start_selection(x, y);
            self.mouse_handler.select_cell(row, col);
            log::debug!("Selected {} cells", self.selection.get_selection_count());
        } else {
            log::debug!("No cell found at coordinates");
            // Clicked outside grid, clear selection
            self.clear_selection();
            self.mouse_handler.selected_cell = None;
        }
    }

    /// Handle mouse up event
    pub fn handle_mouse_up(&mut self, _event: MouseEvent) {
        self.mouse_handler.mouse_up();
    }

    /// Handle mouse up at specific coordinates
    pub fn handle_mouse_up_at(&mut self, _x: f32, _y: f32) {
        self.mouse_handler.mouse_up();
    }

    /// Handle mouse move event
    pub fn handle_mouse_move(&mut self, event: MouseEvent) {
        let x = event.offset_x() as f32;
        let y = event.offset_y() as f32;

        if self.mouse_handler.is_selecting {
            // Drag selection: extend range to current cell
            if let Some((row, col)) = self.viewport.canvas_to_cell(x, y, &self.grid) {
                self.select_range(row, col);
                self.mouse_handler.last_x = x;
                self.mouse_handler.last_y = y;
            }
        }
    }

    /// Handle context menu (right-click) event
    /// Returns JSON with context info: {"type": "row"|"column"|"cell", "row": N, "col": N}
    /// Returns empty string if not on grid
    pub fn handle_context_menu(&self, event: MouseEvent) -> String {
        let x = event.offset_x() as f32;
        let y = event.offset_y() as f32;

        // Check if on row header
        if let Some(row) = self.viewport.canvas_to_row_header(x, y, &self.grid) {
            return format!(r#"{{"type":"row","row":{},"col":null}}"#, row);
        }

        // Check if on column header
        if let Some(col) = self.viewport.canvas_to_column_header(x, y, &self.grid) {
            return format!(r#"{{"type":"column","row":null,"col":{}}}"#, col);
        }

        // Check if on cell
        if let Some((row, col)) = self.viewport.canvas_to_cell(x, y, &self.grid) {
            return format!(r#"{{"type":"cell","row":{},"col":{}}}"#, row, col);
        }

        // Not on grid
        String::new()
    }

    /// Get row operations for context menu
    /// Returns available operations for the given row
    pub fn get_row_context_operations(&self, row: usize) -> Vec<String> {
        let mut operations = vec![
            "insert_row_above".to_string(),
            "insert_row_below".to_string(),
        ];

        if self.grid.row_count() > 1 {
            operations.push("delete_row".to_string());
        }

        operations.push("copy_row".to_string());
        operations.push("cut_row".to_string());

        if row > 0 {
            operations.push("move_row_up".to_string());
        }

        if row < self.grid.row_count().saturating_sub(1) {
            operations.push("move_row_down".to_string());
        }

        operations
    }

    /// Execute row context menu operation
    pub fn execute_row_operation(
        &mut self,
        operation: &str,
        row: usize,
    ) -> Result<String, JsValue> {
        match operation {
            "insert_row_above" | "insert_row_below" => {
                let index = row + usize::from(operation == "insert_row_below");
                if !self.insert_rows(index, 1) {
                    return Err(JsValue::from_str("Could not insert row"));
                }
                Ok(format!("Inserted row at {index}"))
            }
            "delete_row" => {
                if self.grid.row_count() <= 1 {
                    return Err(GridError::InvalidOperation {
                        operation: "delete_row".to_string(),
                        reason: "Cannot delete the last row".to_string(),
                    }
                    .into());
                }
                self.delete_row(row);
                Ok(format!("Deleted row {}", row))
            }
            "copy_row" => {
                let mut cells = Vec::new();
                for col in 0..self.grid.col_count() {
                    cells.push(self.grid.get_value_string(row, col));
                }
                Ok(cells.join("\t"))
            }
            "cut_row" => {
                let mut cells = Vec::new();
                for col in 0..self.grid.col_count() {
                    cells.push(self.grid.get_value_string(row, col));
                }
                self.apply_edits((0..self.grid.col_count()).map(|c| (row, c, "")));
                Ok(cells.join("\t"))
            }
            "move_row_up" => {
                if row == 0 {
                    return Err(GridError::InvalidOperation {
                        operation: "move_row_up".to_string(),
                        reason: "Cannot move first row up".to_string(),
                    }
                    .into());
                }
                self.swap_rows(row, row - 1);
                Ok(format!("Moved row {} up", row))
            }
            "move_row_down" => {
                if row >= self.grid.row_count().saturating_sub(1) {
                    return Err(GridError::InvalidOperation {
                        operation: "move_row_down".to_string(),
                        reason: "Cannot move last row down".to_string(),
                    }
                    .into());
                }
                self.swap_rows(row, row + 1);
                Ok(format!("Moved row {} down", row))
            }
            _ => Err(GridError::InvalidOperation {
                operation: operation.to_string(),
                reason: "Unknown operation".to_string(),
            }
            .into()),
        }
    }

    /// Swap two rows
    fn swap_rows(&mut self, row1: usize, row2: usize) {
        if row1 >= self.grid.row_count() || row2 >= self.grid.row_count() {
            return;
        }

        self.grid.swap_rows(row1, row2);
        self.invalidate_positions();
        self.needs_full_render = true;
    }

    fn apply_edits<'a>(
        &mut self,
        edits: impl IntoIterator<Item = (usize, usize, &'a str)>,
    ) -> usize {
        let mut cells = Vec::new();
        for (row, col, text) in edits {
            if let Some(change) = self.grid.edit(row, col, text) {
                self.dirty_cells.insert((row, col));
                cells.push(change);
            }
        }
        self.record_edits(cells)
    }

    fn record_edits(&mut self, cells: Vec<(usize, usize, CellValue, CellValue)>) -> usize {
        let count = cells.len();
        if count > 0 {
            self.needs_full_render |= cells
                .iter()
                .any(|(_, col, _, _)| self.grid.multiline_cols.contains(col))
                || self.grid.has_formula_overrides
                || self
                    .grid
                    .column_configs
                    .iter()
                    .any(|c| c.data_type == DataType::Formula);
            self.undo_redo
                .record_action(EditAction::SetMultipleCells { cells });
        }
        count
    }

    /// Get total content size (including headers) as JSON string
    /// Returns: "[total_width, total_height]"
    pub fn get_total_size(&self) -> String {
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

        let total_width = self.grid.total_width() + header_offset_x;
        let total_height = self.grid.total_height() + header_offset_y;

        format!("[{},{}]", total_width, total_height)
    }

    /// Set scroll position
    pub fn set_scroll(&mut self, x: f32, y: f32) {
        self.viewport.set_scroll(x, y, &self.grid);
        self.viewport.update_visible_range(&self.grid);
    }

    /// Set multiple cell values at once (for lazy loading/batch updates)
    /// Takes JSON array of [row, col, value_type, value_data]
    /// value_type: 0=empty, 1=text, 2=number, 3=boolean
    /// Example: "[[0, 0, 1, \"text\"], [1, 1, 2, \"123\"]]"
    pub fn set_cells_batch(&mut self, cells_data_json: &str) -> Result<(), JsValue> {
        let data: Vec<[serde_json::Value; 4]> =
            serde_json::from_str(cells_data_json).map_err(|e| GridError::InvalidJson {
                error: e.to_string(),
            })?;
        let index = |v: &serde_json::Value| {
            v.as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .or_else(|| v.as_str()?.parse().ok())
        };
        for [r, c, kind, value] in data {
            let (Some(row), Some(col), Some(kind)) = (index(&r), index(&c), index(&kind)) else {
                continue;
            };
            if !self.grid.can_edit(row, col) {
                continue;
            }
            let text = value
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| value.to_string());
            if self
                .grid
                .cell_settings(row, col)
                .and_then(|s| s.data_type)
                .is_some()
            {
                if let Some(cell) =
                    self.grid
                        .validated_value(row, col, if kind == 0 { "" } else { &text })
                {
                    self.grid.set_value(row, col, cell);
                    self.dirty_cells.insert((row, col));
                }
                continue;
            }
            let cell = match kind {
                0 => CellValue::Empty,
                1 => CellValue::Text(text),
                2 => match text.parse::<f64>() {
                    Ok(n) if n.is_finite() => CellValue::Number(n),
                    _ => continue,
                },
                3 => match text.as_str() {
                    "true" | "1" => CellValue::Boolean(true),
                    "false" | "0" => CellValue::Boolean(false),
                    _ => continue,
                },
                _ => continue,
            };
            if !self.grid.valid_input(row, col, &cell.to_string()) {
                continue;
            }
            self.grid.set_value(row, col, cell);
            self.dirty_cells.insert((row, col));
        }
        Ok(())
    }

    /// Load grid data from JSON
    /// Accepts JSON array: [{"row": 0, "col": 0, "value": "text"}, ...]
    /// Value can be string, number, boolean, date, or null (for empty)
    /// If column has data_type configured, value will be converted accordingly
    pub fn load_data_json(&mut self, data_json: &str) -> Result<(), JsValue> {
        log::debug!("load_data_json called with {} bytes", data_json.len());

        let data = self.checked_input_cells(data_json)?;
        let mut loaded_count = 0;
        for cell_data in data {
            let (row, col) = (cell_data.row, cell_data.col);
            let raw = &cell_data.value;
            let untyped = self.grid.column_configs[col].data_type == DataType::Text
                && self
                    .grid
                    .cell_settings(row, col)
                    .and_then(|s| s.data_type)
                    .is_none();
            let cell_value = match raw {
                serde_json::Value::Null => CellValue::Empty,
                serde_json::Value::Number(n) if untyped => CellValue::Number(n.as_f64().unwrap()),
                serde_json::Value::Bool(b) if untyped => CellValue::Boolean(*b),
                _ => {
                    let text = raw
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| raw.to_string());
                    let Some(value) = self.grid.parse_value(row, col, &text) else {
                        continue;
                    };
                    value
                }
            };
            self.grid.set_value(row, col, cell_value.clone());
            self.dirty_cells.insert((row, col));
            loaded_count += 1;

            if loaded_count <= 5 {
                log::debug!("Loaded cell ({}, {}): {:?}", row, col, cell_value);
            }
        }

        log::debug!(
            "load_data_json completed. Loaded {} cells, {} dirty cells",
            loaded_count,
            self.dirty_cells.len()
        );

        Ok(())
    }

    /// Load data for a specific range (for lazy loading)
    /// Returns true if data is already loaded, false if needs loading
    pub fn is_range_loaded(
        &self,
        start_row: usize,
        end_row: usize,
        start_col: usize,
        end_col: usize,
    ) -> bool {
        // Check if any cells in the range have data
        let mut has_data = false;
        for row in start_row..=end_row.min(self.grid.row_count().saturating_sub(1)) {
            for col in start_col..=end_col.min(self.grid.col_count().saturating_sub(1)) {
                if self.grid.get_cell(row, col).is_some() {
                    has_data = true;
                    break;
                }
            }
            if has_data {
                break;
            }
        }
        has_data
    }

    /// Handle keyboard event
    pub fn handle_keyboard(&mut self, event: KeyboardEvent) -> bool {
        if self.grid.row_count() == 0 {
            return false;
        }
        let key = event.key();

        // Get navigation command from key
        if let Some(command) = self.keyboard_handler.handle_key(&key) {
            // Get current selected cell
            let current = self.mouse_handler.selected_cell;

            let new_selection = match command {
                NavigationCommand::MoveUp => {
                    current.and_then(
                        |(row, col)| {
                            if row > 0 {
                                Some((row - 1, col))
                            } else {
                                None
                            }
                        },
                    )
                }
                NavigationCommand::MoveDown => current.and_then(|(row, col)| {
                    if row < self.grid.row_count() - 1 {
                        Some((row + 1, col))
                    } else {
                        None
                    }
                }),
                NavigationCommand::MoveLeft => {
                    current.and_then(
                        |(row, col)| {
                            if col > 0 {
                                Some((row, col - 1))
                            } else {
                                None
                            }
                        },
                    )
                }
                NavigationCommand::MoveRight => current.and_then(|(row, col)| {
                    if col < self.grid.col_count() - 1 {
                        Some((row, col + 1))
                    } else {
                        None
                    }
                }),
                NavigationCommand::PageUp => current.map(|(row, col)| {
                    let page_size = self.viewport.visible_row_count();
                    let new_row = row.saturating_sub(page_size);
                    (new_row, col)
                }),
                NavigationCommand::PageDown => current.map(|(row, col)| {
                    let page_size = self.viewport.visible_row_count();
                    let new_row = (row + page_size).min(self.grid.row_count() - 1);
                    (new_row, col)
                }),
                NavigationCommand::Home => current.map(|(row, _)| (row, 0)),
                NavigationCommand::End => current.map(|(row, _)| (row, self.grid.col_count() - 1)),
                NavigationCommand::DocumentStart => Some((0, 0)),
                NavigationCommand::DocumentEnd => {
                    Some((self.grid.row_count() - 1, self.grid.col_count() - 1))
                }
                NavigationCommand::Delete => {
                    let mut selected = self.selection.get_cells();
                    if selected.is_empty() {
                        selected.extend(current);
                    }
                    self.apply_edits(selected.into_iter().map(|(r, c)| (r, c, "")));
                    return true;
                }
                NavigationCommand::Undo => {
                    if self.undo() {
                        log::debug!("Undo action");
                        return true; // Force render
                    }
                    None
                }
                NavigationCommand::Redo => {
                    if self.redo() {
                        log::debug!("Redo action");
                        return true; // Force render
                    }
                    None
                }
                NavigationCommand::Enter => {
                    // If editing, end edit mode first
                    if self.is_editing() {
                        self.end_edit();
                    }
                    // Move down to next row
                    current.and_then(|(row, col)| {
                        if row < self.grid.row_count() - 1 {
                            Some((row + 1, col))
                        } else {
                            None
                        }
                    })
                }
                NavigationCommand::Escape => {
                    // If editing, cancel edit mode without moving
                    if self.is_editing() {
                        self.end_edit();
                    }
                    None
                }
                NavigationCommand::Tab => {
                    // If editing, end edit mode first
                    if self.is_editing() {
                        self.end_edit();
                    }
                    // Move right to next column
                    current.and_then(|(row, col)| {
                        if col < self.grid.col_count() - 1 {
                            Some((row, col + 1))
                        } else {
                            None
                        }
                    })
                }
                NavigationCommand::EditCell => {
                    // Return true to signal JavaScript to start editing
                    // JavaScript wrapper will handle the actual editing UI
                    return true;
                }
            };

            // Update selection if we have a new one
            if let Some((new_row, new_col)) = new_selection {
                // Set new selection
                self.select_single_cell(new_row, new_col);
                self.mouse_handler.select_cell(new_row, new_col);

                // Ensure selected cell is visible
                self.ensure_cell_visible(new_row, new_col);

                log::debug!("Navigated to cell: ({}, {})", new_row, new_col);

                return true; // Event handled
            }
        }

        false // Event not handled
    }

    /// Handle keyboard event with modifier keys
    pub fn handle_keyboard_with_modifiers(&mut self, event: KeyboardEvent, ctrl: bool) -> bool {
        if self.grid.row_count() == 0 {
            return false;
        }
        let key = event.key();
        let shift = event.shift_key();

        // Get navigation command with modifiers
        if let Some(command) = self
            .keyboard_handler
            .handle_key_with_modifiers(&key, ctrl, shift)
        {
            let current = self.mouse_handler.selected_cell;

            let new_selection = match command {
                NavigationCommand::MoveUp => {
                    current.and_then(
                        |(row, col)| {
                            if row > 0 {
                                Some((row - 1, col))
                            } else {
                                None
                            }
                        },
                    )
                }
                NavigationCommand::MoveDown => current.and_then(|(row, col)| {
                    if row < self.grid.row_count() - 1 {
                        Some((row + 1, col))
                    } else {
                        None
                    }
                }),
                NavigationCommand::MoveLeft => {
                    current.and_then(
                        |(row, col)| {
                            if col > 0 {
                                Some((row, col - 1))
                            } else {
                                None
                            }
                        },
                    )
                }
                NavigationCommand::MoveRight => current.and_then(|(row, col)| {
                    if col < self.grid.col_count() - 1 {
                        Some((row, col + 1))
                    } else {
                        None
                    }
                }),
                NavigationCommand::PageUp => current.map(|(row, col)| {
                    let page_size = self.viewport.visible_row_count();
                    let new_row = row.saturating_sub(page_size);
                    (new_row, col)
                }),
                NavigationCommand::PageDown => current.map(|(row, col)| {
                    let page_size = self.viewport.visible_row_count();
                    let new_row = (row + page_size).min(self.grid.row_count() - 1);
                    (new_row, col)
                }),
                NavigationCommand::Home => current.map(|(row, _)| (row, 0)),
                NavigationCommand::End => current.map(|(row, _)| (row, self.grid.col_count() - 1)),
                NavigationCommand::DocumentStart => Some((0, 0)),
                NavigationCommand::DocumentEnd => {
                    Some((self.grid.row_count() - 1, self.grid.col_count() - 1))
                }
                NavigationCommand::Delete => {
                    let mut selected = self.selection.get_cells();
                    if selected.is_empty() {
                        selected.extend(current);
                    }
                    self.apply_edits(selected.into_iter().map(|(r, c)| (r, c, "")));
                    return true;
                }
                NavigationCommand::Undo => {
                    if self.undo() {
                        log::debug!("Undo action");
                        return true; // Force render
                    }
                    None
                }
                NavigationCommand::Redo => {
                    if self.redo() {
                        log::debug!("Redo action");
                        return true; // Force render
                    }
                    None
                }
                NavigationCommand::EditCell => {
                    // Return true to signal JavaScript to start editing
                    // JavaScript wrapper will handle the actual editing UI
                    return true;
                }
                NavigationCommand::Enter | NavigationCommand::Escape | NavigationCommand::Tab => {
                    None
                }
            };

            if let Some((new_row, new_col)) = new_selection {
                if shift {
                    // Shift is pressed: extend selection (range selection)
                    if self.selection.get_selection_anchor().is_none() {
                        // No anchor yet, set current cell as anchor
                        if let Some((row, col)) = current {
                            self.selection.set_selection_anchor(Some((row, col)));
                        }
                    }
                    // Extend selection to new cell
                    self.select_range(new_row, new_col);
                } else {
                    // No shift: move selection to new cell
                    self.select_single_cell(new_row, new_col);
                }

                self.mouse_handler.select_cell(new_row, new_col);
                self.ensure_cell_visible(new_row, new_col);
                log::debug!("Navigated to cell: ({}, {})", new_row, new_col);

                return true;
            }
        }

        false
    }

    /// Handle keyboard with key string and modifier flags (called from JavaScript)
    pub fn handle_keyboard_with_modifiers_key(
        &mut self,
        key: &str,
        ctrl: bool,
        shift: bool,
    ) -> bool {
        if self.grid.row_count() == 0 {
            return false;
        }
        // Get navigation command with modifiers
        if let Some(command) = self
            .keyboard_handler
            .handle_key_with_modifiers(key, ctrl, shift)
        {
            let current = self.mouse_handler.selected_cell;

            let new_selection = match command {
                NavigationCommand::MoveUp => {
                    current.and_then(
                        |(row, col)| {
                            if row > 0 {
                                Some((row - 1, col))
                            } else {
                                None
                            }
                        },
                    )
                }
                NavigationCommand::MoveDown => current.and_then(|(row, col)| {
                    if row < self.grid.row_count() - 1 {
                        Some((row + 1, col))
                    } else {
                        None
                    }
                }),
                NavigationCommand::MoveLeft => {
                    current.and_then(
                        |(row, col)| {
                            if col > 0 {
                                Some((row, col - 1))
                            } else {
                                None
                            }
                        },
                    )
                }
                NavigationCommand::MoveRight => current.and_then(|(row, col)| {
                    if col < self.grid.col_count() - 1 {
                        Some((row, col + 1))
                    } else {
                        None
                    }
                }),
                NavigationCommand::PageUp => current.map(|(row, col)| {
                    let page_size = self.viewport.visible_row_count();
                    let new_row = row.saturating_sub(page_size);
                    (new_row, col)
                }),
                NavigationCommand::PageDown => current.map(|(row, col)| {
                    let page_size = self.viewport.visible_row_count();
                    let new_row = (row + page_size).min(self.grid.row_count() - 1);
                    (new_row, col)
                }),
                NavigationCommand::Home => current.map(|(row, _)| (row, 0)),
                NavigationCommand::End => current.map(|(row, _)| (row, self.grid.col_count() - 1)),
                NavigationCommand::DocumentStart => Some((0, 0)),
                NavigationCommand::DocumentEnd => {
                    Some((self.grid.row_count() - 1, self.grid.col_count() - 1))
                }
                NavigationCommand::Delete => {
                    let mut selected = self.selection.get_cells();
                    if selected.is_empty() {
                        selected.extend(current);
                    }
                    self.apply_edits(selected.into_iter().map(|(r, c)| (r, c, "")));
                    return true;
                }
                NavigationCommand::Undo => {
                    if self.undo() {
                        log::debug!("Undo action");
                        return true; // Force render
                    }
                    None
                }
                NavigationCommand::Redo => {
                    if self.redo() {
                        log::debug!("Redo action");
                        return true; // Force render
                    }
                    None
                }
                NavigationCommand::EditCell => {
                    // Return true to signal JavaScript to start editing
                    // JavaScript wrapper will handle the actual editing UI
                    return true;
                }
                NavigationCommand::Enter | NavigationCommand::Escape | NavigationCommand::Tab => {
                    None
                }
            };

            if let Some((new_row, new_col)) = new_selection {
                if shift {
                    // Shift is pressed: extend selection (range selection)
                    if self.selection.get_selection_anchor().is_none() {
                        // No anchor yet, set current cell as anchor
                        if let Some((row, col)) = current {
                            self.selection.set_selection_anchor(Some((row, col)));
                        }
                    }
                    // Extend selection to new cell
                    self.select_range(new_row, new_col);
                } else {
                    // No shift: move selection to new cell
                    self.select_single_cell(new_row, new_col);
                }

                self.mouse_handler.select_cell(new_row, new_col);
                self.ensure_cell_visible(new_row, new_col);

                return true;
            }
        }

        false
    }

    /// Ensure a cell is visible in the viewport
    fn ensure_cell_visible(&mut self, row: usize, col: usize) {
        let cell_x = self.grid.col_x_position(col);
        let cell_y = self.grid.row_y_position(row);
        let cell_width = self.grid.col_width(col);
        let cell_height = self.grid.row_height(row);

        let mut scroll_x = self.viewport.scroll_x;
        let mut scroll_y = self.viewport.scroll_y;

        // Account for row and column headers
        let row_header_width = self.grid.row_header_width;
        let col_header_height = self.grid.col_header_height;

        // Calculate visible area (excluding headers)
        let visible_width = self.viewport.canvas_width - row_header_width;
        let (bottom_start, bottom_y) = self.viewport.bottom_boundary(&self.grid);
        let visible_height = bottom_y - col_header_height;

        // Check horizontal visibility
        // Cell position relative to visible area (after row header)
        let cell_screen_x = cell_x - scroll_x;

        if cell_screen_x < 0.0 {
            // Cell is scrolled off to the left - align to left edge of visible area
            scroll_x = cell_x;
        } else if cell_screen_x + cell_width > visible_width {
            // Cell is scrolled off to the right - align to right edge of visible area
            scroll_x = cell_x + cell_width - visible_width;
        }

        // Check vertical visibility
        // Cell position relative to visible area (after column header)
        let cell_screen_y = cell_y - scroll_y;

        if (self.grid.frozen_rows..bottom_start).contains(&row) {
            let top = self.grid.frozen_row_bounds().1;
            if cell_screen_y < top {
                scroll_y = cell_y - top;
            } else if cell_screen_y + cell_height > visible_height {
                scroll_y = cell_y + cell_height - visible_height;
            }
        }

        // Update scroll if changed
        if scroll_x != self.viewport.scroll_x || scroll_y != self.viewport.scroll_y {
            self.viewport.set_scroll(scroll_x, scroll_y, &self.grid);
            self.viewport.update_visible_range(&self.grid);
        }
    }

    /// Get cell position for editing (returns canvas coordinates)
    pub fn get_cell_edit_rect(&self, row: usize, col: usize) -> Vec<f32> {
        // Use the EditingState's get_cell_edit_rect method
        self.editing
            .get_cell_edit_rect(row, col, &self.grid, &self.viewport)
    }

    /// Handle double-click for editing
    pub fn handle_double_click(&mut self, event: MouseEvent) -> Option<Vec<usize>> {
        let x = event.offset_x() as f32;
        let y = event.offset_y() as f32;

        // Get cell at click position
        if let Some((row, col)) = self.viewport.canvas_to_cell(x, y, &self.grid) {
            if self.start_edit(row, col) {
                return Some(vec![row, col]);
            }
        }

        None
    }

    /// Handle double-click at specific canvas coordinates (for wrapper use)
    pub fn handle_double_click_at(&mut self, x: f32, y: f32) -> Option<String> {
        // Get cell at click position
        if let Some((row, col)) = self.viewport.canvas_to_cell(x, y, &self.grid) {
            if self.start_edit(row, col) {
                return Some(format!("[{},{}]", row, col));
            }
        }

        None
    }

    /// Check if mouse is over a resize handle
    /// Returns: "col" for column resize, "row" for row resize, "none" otherwise
    pub fn check_resize_handle(&self, x: f32, y: f32) -> String {
        // Use ResizeState's check_resize_handle method
        self.resize
            .check_resize_handle(x, y, &self.grid, &self.viewport)
    }

    /// Start column or row resize
    pub fn start_resize(&mut self, x: f32, y: f32, resize_type: &str) -> bool {
        // Use ResizeState's start_resize method with viewport information
        self.resize
            .start_resize(x, y, resize_type, &self.grid, &self.viewport)
    }

    /// Update resize during drag
    pub fn update_resize(&mut self, x: f32, y: f32) {
        // Use ResizeState's update_resize method
        self.resize.update_resize(x, y, &mut self.grid);
    }

    /// End resize
    pub fn end_resize(&mut self) {
        if let Some(col) = self.resize.resizing_column {
            let old = self.resize.resize_start_size;
            let new = self.grid.col_width(col);
            if old != new {
                self.record_widths(vec![(col, old, new)]);
            }
        }
        self.resize.end_resize();
    }

    /// Check if currently resizing
    pub fn is_resizing(&self) -> bool {
        self.resize.is_resizing()
    }

    /// Check if currently drag-selecting (for live selection preview)
    pub fn is_selecting(&self) -> bool {
        self.mouse_handler.is_selecting
    }

    /// Select a single cell (clears previous selection)
    fn select_single_cell(&mut self, row: usize, col: usize) {
        self.selection.select_single_cell(row, col)
    }

    /// Toggle cell selection (add/remove from selection)
    fn toggle_cell_selection(&mut self, row: usize, col: usize) {
        self.selection.toggle_cell_selection(row, col)
    }

    /// Select range from anchor to target cell
    fn select_range(&mut self, target_row: usize, target_col: usize) {
        self.selection.select_range(
            target_row,
            target_col,
            self.grid.row_count(),
            self.grid.col_count(),
        )
    }

    /// Clear all selections
    fn clear_selection(&mut self) {
        self.selection.clear_selection()
    }

    /// Get selected cells as a JSON array of [row, col] pairs
    /// Returns: "[[row1, col1], [row2, col2], ...]"
    pub fn get_selected_cells(&self) -> String {
        self.selection.get_selected_cells()
    }

    /// Get the currently selected cell (first cell in selection)
    /// Returns: "[row, col]" or null if no selection
    pub fn get_selected_cell(&self) -> Option<String> {
        self.selection
            .get_cells()
            .first()
            .map(|(row, col)| format!("[{},{}]", row, col))
    }

    /// Get selection count
    pub fn get_selection_count(&self) -> usize {
        self.selection.get_selection_count()
    }

    /// Select a single cell and make it the active cell
    pub fn select_cell(&mut self, row: usize, col: usize) {
        // Select the cell
        self.select_single_cell(row, col);

        // Update mouse handler
        self.mouse_handler.select_cell(row, col);
    }

    /// Select all cells (Ctrl+A)
    pub fn select_all(&mut self) {
        self.selection
            .select_all(self.grid.row_count(), self.grid.col_count());
    }

    /// Select entire row
    pub fn select_row(&mut self, row: usize) {
        self.selection
            .select_row(row, self.grid.row_count(), self.grid.col_count());
    }

    /// Select entire column
    pub fn select_col(&mut self, col: usize) {
        self.selection
            .select_col(col, self.grid.row_count(), self.grid.col_count());
    }

    pub fn set_max_row_height(&mut self, pixels: f32) {
        self.grid.set_max_row_height(pixels);
        self.needs_full_render = true;
    }

    /// Set the height of each header row (default: 30px)
    pub fn set_header_row_height(&mut self, height: f32) {
        self.grid.set_header_row_height(height);
    }

    /// Get the current number of header levels
    pub fn get_header_levels(&self) -> usize {
        self.grid.header_levels
    }

    /// Get total header height
    pub fn get_header_height(&self) -> f32 {
        self.grid.col_header_height
    }

    // ========== Column Validation API ==========

    /// Set validation pattern for a column
    /// @param col - Column index (0-based)
    /// @param pattern - JavaScript regex pattern (e.g., "^[0-9]+$" for numbers only)
    /// @param message - Error message to display when validation fails
    pub fn set_column_validation(&mut self, col: usize, pattern: String, message: String) {
        self.grid.set_column_validation(col, pattern, message);
    }

    /// Clear validation pattern for a column
    pub fn clear_column_validation(&mut self, col: usize) {
        self.grid.clear_column_validation(col);
    }

    /// Get validation pattern and message for a column
    /// Returns JSON string: {"pattern": "regex", "message": "error msg"} or empty string if no validation
    pub fn get_column_validation(&self, col: usize) -> String {
        if let Some((pattern, message)) = self.grid.get_column_validation(col) {
            return format!(
                r#"{{"pattern":"{}","message":"{}"}}"#,
                pattern.replace("\\", "\\\\").replace("\"", "\\\""),
                message.replace("\\", "\\\\").replace("\"", "\\\"")
            );
        }
        String::new()
    }

    // ========== Column Editable Control API ==========

    /// Set whether a column is editable
    /// @param col - Column index (0-based)
    /// @param editable - true: editable, false: read-only
    pub fn set_column_editable(&mut self, col: usize, editable: bool) {
        self.grid.set_column_editable(col, editable);
    }

    /// Check if a column is editable
    pub fn is_column_editable(&self, col: usize) -> bool {
        self.grid.is_column_editable(col)
    }

    /// Get editable status for all columns as JSON array
    /// Returns: "[true, false, true, ...]"
    pub fn get_all_column_editable_status(&self) -> String {
        let status = self.grid.get_all_column_editable_status();
        format!(
            "[{}]",
            status
                .iter()
                .map(|b| b.to_string())
                .collect::<Vec<_>>()
                .join(",")
        )
    }

    /// Set column header name
    /// @param col - Column index (0-based)
    /// @param name - Header name to display
    pub fn set_column_name(&mut self, col: usize, name: &str) {
        if col < self.grid.column_configs.len() {
            self.grid.column_configs[col].display_name = name.to_string();
        }
    }

    /// Check if a row is empty (all cells are empty)
    pub fn is_row_empty(&self, row: usize) -> bool {
        for col in 0..self.grid.col_count() {
            if !self.grid.get_value(row, col).is_empty() {
                return false;
            }
        }
        true
    }

    /// Find all modified (edited) cells
    pub fn find_modified_cells(&mut self) -> usize {
        let count = self.search.find_modified_cells(&self.grid);

        if let Some((row, col)) = self.search.get_first_result() {
            self.select_single_cell(row, col);
            self.ensure_cell_visible(row, col);
        }

        count
    }

    /// Clear modified flags from all cells
    pub fn clear_all_modified_flags(&mut self) {
        self.needs_full_render = true;
        for row in 0..self.grid.row_count() {
            for col in 0..self.grid.col_count() {
                if let Some(cell) = self.grid.get_cell_mut(row, col) {
                    cell.original = None;
                }
            }
        }
    }

    pub fn is_cell_modified(&self, row: usize, col: usize) -> bool {
        self.grid
            .get_cell(row, col)
            .is_some_and(|c| c.is_modified())
    }

    pub fn get_original_cell_value(&self, row: usize, col: usize) -> String {
        self.grid
            .get_cell(row, col)
            .map(|c| c.original_value().to_string())
            .unwrap_or_default()
    }

    pub fn get_modified_cells_json(&self) -> String {
        self.grid.modified_json()
    }

    pub fn get_modified_cell_count(&self) -> usize {
        self.grid.modified_cells().count()
    }

    /// Search for text in grid cells (case-insensitive by default)
    pub fn search_text(&mut self, query: String) -> usize {
        self.search_text_with_options(query, false, false)
    }

    /// Search for text with options
    pub fn search_text_with_options(
        &mut self,
        query: String,
        case_sensitive: bool,
        whole_word: bool,
    ) -> usize {
        let count =
            self.search
                .search_text_with_options(query, case_sensitive, whole_word, &self.grid);

        if let Some((row, col)) = self.search.get_first_result() {
            self.select_single_cell(row, col);
            self.ensure_cell_visible(row, col);
        }

        count
    }

    /// Move to next search result
    pub fn search_next(&mut self) -> bool {
        if let Some((row, col)) = self.search.search_next() {
            self.select_single_cell(row, col);
            self.ensure_cell_visible(row, col);
            true
        } else {
            false
        }
    }

    /// Move to previous search result
    pub fn search_prev(&mut self) -> bool {
        if let Some((row, col)) = self.search.search_prev() {
            self.select_single_cell(row, col);
            self.ensure_cell_visible(row, col);
            true
        } else {
            false
        }
    }

    /// Search using regular expression
    pub fn search_regex(
        &mut self,
        pattern: String,
        case_sensitive: bool,
    ) -> Result<usize, GridError> {
        let count = self
            .search
            .search_regex(pattern, case_sensitive, &self.grid)?;

        if let Some((row, col)) = self.search.get_first_result() {
            self.select_single_cell(row, col);
            self.ensure_cell_visible(row, col);
        }

        Ok(count)
    }

    /// Validate regex pattern without performing search
    pub fn validate_regex_pattern(&self, pattern: String) -> bool {
        SearchState::validate_regex_pattern(&pattern)
    }

    /// Clear search results
    pub fn clear_search(&mut self) {
        self.search.clear_search();
    }

    /// Get search result count
    pub fn get_search_result_count(&self) -> usize {
        self.search.get_search_result_count()
    }

    /// Get current search index (1-based for display)
    pub fn get_current_search_index(&self) -> i32 {
        self.search.get_current_search_index()
    }

    /// Check if a cell is a search result
    pub fn is_search_result(&self, row: usize, col: usize) -> bool {
        self.search.is_search_result(row, col)
    }

    /// Check if a cell is the current (active) search result
    pub fn is_current_search_result(&self, row: usize, col: usize) -> bool {
        self.search.is_current_search_result(row, col)
    }

    /// Replace current search result with new text
    pub fn replace_current(&mut self, replacement: String) -> bool {
        let Some((row, col)) = self.search.get_current_result() else {
            return false;
        };
        let result = self.apply_edits([(row, col, replacement.as_str())]) > 0;
        self.search.search_next();
        if result {
            // Update selection after search state moves to next result
            if let Some((row, col)) = self.search.get_current_result() {
                self.select_single_cell(row, col);
                self.ensure_cell_visible(row, col);
            }
        }
        result
    }

    /// Replace all search results with new text
    pub fn replace_all(&mut self, replacement: String) -> usize {
        let targets = std::mem::take(&mut self.search.search_results);
        self.search.clear_search();
        self.apply_edits(
            targets
                .into_iter()
                .map(|(r, c)| (r, c, replacement.as_str())),
        )
    }

    /// Replace in selection only
    pub fn replace_in_selection(
        &mut self,
        search: String,
        replacement: String,
        case_sensitive: bool,
    ) -> usize {
        let query = if case_sensitive {
            search
        } else {
            search.to_lowercase()
        };
        let mut targets = self.selection.get_cells();
        targets.retain(|&(r, c)| {
            let text = self.grid.get_value_string(r, c);
            if case_sensitive {
                text.contains(&query)
            } else {
                text.to_lowercase().contains(&query)
            }
        });
        self.apply_edits(
            targets
                .into_iter()
                .map(|(r, c)| (r, c, replacement.as_str())),
        )
    }

    /// Freeze first N rows
    pub fn freeze_rows(&mut self, count: usize) {
        self.grid.frozen_rows = count.min(self.grid.row_count());
    }

    /// Freeze first N columns
    pub fn freeze_cols(&mut self, count: usize) {
        self.grid.frozen_cols = count.min(self.grid.col_count());
    }

    /// Get frozen row count
    pub fn get_frozen_rows(&self) -> usize {
        self.grid.frozen_rows
    }

    /// Set frozen row count
    pub fn set_frozen_rows(&mut self, count: usize) {
        self.grid.frozen_rows = count;
    }

    pub fn set_frozen_bottom_rows(&mut self, count: usize) {
        self.grid.frozen_bottom_rows = count.min(self.grid.row_count());
        self.needs_full_render = true;
    }

    pub fn get_frozen_bottom_rows(&self) -> usize {
        self.grid.frozen_bottom_rows.min(self.grid.row_count())
    }

    /// Get frozen column count
    pub fn get_frozen_cols(&self) -> usize {
        self.grid.frozen_cols
    }

    /// Set frozen column count
    pub fn set_frozen_cols(&mut self, count: usize) {
        self.grid.frozen_cols = count;
    }

    /// Auto-fit column width to content
    pub fn auto_fit_column(&mut self, col: usize) {
        if col >= self.grid.col_count() {
            return;
        }

        let width = self.fitted_width(col);
        self.set_column_width(col, width);
    }
    fn fitted_width(&mut self, col: usize) -> f32 {
        let padding = 20.0; // Padding on both sides
        let min_width = 50.0;
        let max_width = 400.0_f32;

        // Measure all cells in this column
        let mut max_text_width = 0.0_f32;

        for row in 0..self.grid.row_count() {
            let text = self.grid.display_text(row, col);
            if !text.is_empty() {
                let text_width = self.text_renderer.measure_text(&text);
                max_text_width = max_text_width.max(text_width);
            }
        }

        // Also measure column header
        let header_text = Grid::get_col_name(col);
        let header_width = self.text_renderer.measure_text(&header_text);
        max_text_width = max_text_width.max(header_width);

        // Calculate optimal width with padding
        (max_text_width + padding).clamp(min_width, max_width)
    }

    pub fn auto_fit_all_columns(&mut self) {
        self.resize_all(None);
    }
    pub fn set_all_columns_equal_width(&mut self, width: f32) {
        self.resize_all(Some(width));
    }
    fn resize_all(&mut self, width: Option<f32>) {
        let mut changes = Vec::new();
        for col in 0..self.grid.col_count() {
            let old = self.grid.col_width(col);
            let size = width.unwrap_or_else(|| self.fitted_width(col));
            self.grid.set_col_width(col, size);
            let new = self.grid.col_width(col);
            if old != new {
                changes.push((col, old, new));
            }
        }
        self.record_widths(changes);
    }

    /// Filter column by text (case-insensitive contains)
    pub fn filter_column_by_text(&mut self, col: usize, text: String) {
        let rule = (!text.is_empty()).then_some(core::filter::Rule::Contains(text));
        self.change_column_filter(col, rule);
    }
    pub fn filter_column_show_non_empty(&mut self, col: usize) {
        self.change_column_filter(col, Some(core::filter::Rule::NonEmpty));
    }
    pub fn clear_column_filter(&mut self, col: usize) {
        self.change_column_filter(col, None);
    }
    fn change_column_filter(&mut self, col: usize, rule: Option<core::filter::Rule>) {
        if col >= self.grid.col_count() {
            return;
        }
        let mut next = self.grid.filters.clone();
        if let Some(rule) = rule {
            next.columns.insert(col, rule);
        } else {
            next.columns.remove(&col);
        }
        next.enabled = !next.columns.is_empty();
        self.apply_filters(next);
    }
    pub fn clear_column_filters(&mut self) {
        self.apply_filters(Default::default());
    }
    fn apply_filters(&mut self, next: core::filter::Filters) {
        if let Some(action) = self.grid.replace_filters(next) {
            let view = self.capture_view();
            self.invalidate_positions();
            self.viewport
                .set_scroll(self.viewport.scroll_x, 0., &self.grid);
            self.undo_redo
                .record_with_view(action, view, self.capture_view());
        }
    }

    /// Check if a row is filtered (hidden)
    pub fn is_row_filtered(&self, row: usize) -> bool {
        self.grid.is_row_filtered(row)
    }

    /// Get visible row count
    pub fn get_visible_row_count(&self) -> usize {
        self.grid.visible_row_count()
    }
}

/// Initialize the library
#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    // Initialize console_log for proper logging
    console_log::init_with_level(log::Level::Debug).expect("Failed to initialize logger");

    log::info!("Sheetflow initialized");
}

// Performance monitoring methods (outside wasm_bindgen)
impl Sheetflow {
    /// Update FPS measurement
    fn update_fps(&mut self, current_time: f64) {
        if self.last_frame_time > 0.0 {
            let frame_time = current_time - self.last_frame_time;
            self.fps_samples.push(frame_time);

            // Keep only last 60 samples
            if self.fps_samples.len() > 60 {
                self.fps_samples.remove(0);
            }
        }

        self.last_frame_time = current_time;
        self.frame_count += 1;
    }

    /// Calculate current FPS
    fn calculate_fps(&self) -> f64 {
        if self.fps_samples.is_empty() {
            return 0.0;
        }

        let avg_frame_time: f64 =
            self.fps_samples.iter().sum::<f64>() / self.fps_samples.len() as f64;
        if avg_frame_time > 0.0 {
            1000.0 / avg_frame_time
        } else {
            0.0
        }
    }
}

#[wasm_bindgen]
impl Sheetflow {
    /// Start performance benchmark (returns start time)
    pub fn benchmark_start(&self) -> f64 {
        web_sys::window()
            .and_then(|w| w.performance())
            .map(|p| p.now())
            .unwrap_or(0.0)
    }

    /// End performance benchmark and return elapsed time in ms
    pub fn benchmark_end(&self, start_time: f64) -> f64 {
        let end_time = web_sys::window()
            .and_then(|w| w.performance())
            .map(|p| p.now())
            .unwrap_or(0.0);
        end_time - start_time
    }

    /// Update FPS tracking (call this in render loop)
    pub fn update_performance_metrics(&mut self) {
        let current_time = web_sys::window()
            .and_then(|w| w.performance())
            .map(|p| p.now())
            .unwrap_or(0.0);

        self.update_fps(current_time);
    }

    /// Get current FPS
    pub fn get_fps(&self) -> f64 {
        self.calculate_fps()
    }

    /// Get total frame count
    pub fn get_frame_count(&self) -> u32 {
        self.frame_count
    }

    /// Get last render time in ms
    pub fn get_last_render_time(&self) -> f64 {
        self.render_time_ms
    }

    /// Reset performance metrics
    pub fn reset_performance_metrics(&mut self) {
        self.fps_samples.clear();
        self.last_frame_time = 0.0;
        self.frame_count = 0;
        self.render_time_ms = 0.0;
    }

    /// Run performance benchmark (render N frames and return average time)
    pub fn run_benchmark(&mut self, frame_count: u32) -> f64 {
        let start = self.benchmark_start();

        for _ in 0..frame_count {
            self.render();
        }

        let total_time = self.benchmark_end(start);
        total_time / frame_count as f64
    }

    /// Mark a specific cell as dirty (needs re-rendering)
    pub fn mark_cell_dirty(&mut self, row: usize, col: usize) {
        if row < self.grid.row_count() && col < self.grid.col_count() {
            self.dirty_cells.insert((row, col));
        }
    }

    /// Mark all cells as dirty (force full re-render)
    pub fn mark_all_dirty(&mut self) {
        self.needs_full_render = true;
        self.dirty_cells.clear();
    }

    /// Clear dirty cells (after rendering)
    pub fn clear_dirty_cells(&mut self) {
        self.dirty_cells.clear();
        self.needs_full_render = false;
    }

    /// Get count of dirty cells
    pub fn get_dirty_cell_count(&self) -> usize {
        if self.needs_full_render {
            self.grid.row_count() * self.grid.col_count()
        } else {
            self.dirty_cells.len()
        }
    }

    /// Check if full render is needed
    pub fn needs_full_render(&self) -> bool {
        self.needs_full_render
    }

    /// Optimize memory by reserving capacity for expected data size
    pub fn reserve_capacity(&mut self, expected_cells: usize) {
        // Reserve capacity for dirty cells tracking
        if self.dirty_cells.capacity() < expected_cells {
            self.dirty_cells.reserve(expected_cells);
        }

        // Reserve capacity for selected cells
        if self.selection.capacity() < expected_cells / 10 {
            self.selection.reserve(expected_cells / 10);
        }

        // Reserve capacity for search results
        if self.search.capacity() < expected_cells / 100 {
            self.search.reserve_capacity(expected_cells / 100);
        }
    }

    /// Clear all non-essential cached data to free memory
    pub fn clear_caches(&mut self) {
        self.search.clear_search();
        self.search.shrink_to_fit();

        self.dirty_cells.clear();
        self.dirty_cells.shrink_to_fit();

        self.fps_samples.clear();
        self.fps_samples.shrink_to_fit();
    }

    /// Get estimated memory usage in bytes (approximate)
    pub fn get_memory_usage(&self) -> usize {
        let cell_count = self.grid.row_count() * self.grid.col_count();
        let selected_cells_mem =
            self.selection.get_selection_count() * std::mem::size_of::<(usize, usize)>();
        let search_results_mem = self.search.memory_usage();
        let dirty_cells_mem = self.dirty_cells.len() * std::mem::size_of::<(usize, usize)>();

        // Base structure + hash maps + vectors
        let base_mem = std::mem::size_of::<Self>();
        let grid_mem = cell_count * 100; // Approximate per-cell overhead

        base_mem
            + grid_mem
            + selected_cells_mem
            + search_results_mem
            + self.undo_redo.bytes()
            + dirty_cells_mem
    }

    /// Compact memory by removing unused allocations
    pub fn compact_memory(&mut self) {
        // Shrink vectors to fit actual data
        self.search.shrink_to_fit();
        self.undo_redo.shrink_to_fit();
        self.fps_samples.shrink_to_fit();

        // Keep dirty_cells and selected_cells at reasonable capacity
        if self.dirty_cells.capacity() > self.dirty_cells.len() * 2 {
            self.dirty_cells.shrink_to_fit();
        }
        if self.selection.capacity() > self.selection.get_selection_count() * 2 {
            self.selection.shrink_to_fit();
        }
    }

    // ============================================================================
    // Worker Thread Support for Background Data Processing
    // ============================================================================

    /// Export grid data as JSON for worker thread processing
    /// Returns JSON array: [{"row":0,"col":0,"value":"text","type":"text"}, ...]
    pub fn export_grid_data_json(&self) -> String {
        let mut data = Vec::new();

        for row in 0..self.grid.row_count() {
            for col in 0..self.grid.col_count() {
                if let Some(_cell) = self.grid.get_cell(row, col) {
                    let value = self.grid.get_value(row, col);
                    if !matches!(value, CellValue::Empty) {
                        data.push(serde_json::json!({"row":row,"col":col,"value":value.to_string(),"type":value.kind().unwrap().name()}).to_string());
                    }
                }
            }
        }

        format!("[{}]", data.join(","))
    }

    /// Export a specific range of data as JSON for worker processing
    /// Returns JSON array for the specified range
    pub fn export_range_json(
        &self,
        start_row: usize,
        end_row: usize,
        start_col: usize,
        end_col: usize,
    ) -> String {
        let mut data = Vec::new();

        if self.grid.row_count() == 0 || self.grid.col_count() == 0 {
            return "[]".into();
        }
        let end_row = end_row.min(self.grid.row_count() - 1);
        let end_col = end_col.min(self.grid.col_count() - 1);

        for row in start_row..=end_row {
            for col in start_col..=end_col {
                if let Some(_cell) = self.grid.get_cell(row, col) {
                    let value = self.grid.get_value(row, col);
                    if !matches!(value, CellValue::Empty) {
                        data.push(serde_json::json!({"row":row,"col":col,"value":value.to_string(),"type":value.kind().unwrap().name()}).to_string());
                    }
                }
            }
        }

        format!("[{}]", data.join(","))
    }

    /// Import processed data from worker thread
    /// Accepts JSON array: [{"row":0,"col":0,"value":"text","type":"text"}, ...]
    pub fn import_worker_result(&mut self, result_json: &str) -> Result<usize, JsValue> {
        let data = self.checked_input_cells(result_json)?;
        let mut updated_count = 0;
        for cell_data in data {
            let (row, col) = (cell_data.row, cell_data.col);
            let raw = &cell_data.value;
            let text = raw
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| raw.to_string());
            let config = &self.grid.column_configs[col];
            let kind = cell_data
                .kind
                .and_then(|kind| serde_json::from_value(kind.into()).ok())
                .unwrap_or(config.data_type);
            let parsed = if self.grid.cell_settings(row, col).is_some() {
                self.grid.parse_value(row, col, &text)
            } else {
                CellValue::parse(kind, &text, &config.choices, config.scale)
            };
            let Some(cell_value) = parsed else {
                continue;
            };
            self.grid.set_value(row, col, cell_value);
            self.dirty_cells.insert((row, col));
            updated_count += 1;
        }

        Ok(updated_count)
    }

    /// Get grid metadata for worker thread (dimensions, frozen areas, etc.)
    pub fn get_grid_metadata_json(&self) -> String {
        format!(
            r#"{{"rows":{},"cols":{},"frozen_rows":{},"frozen_bottom_rows":{},"frozen_cols":{}}}"#,
            self.grid.row_count(),
            self.grid.col_count(),
            self.grid.frozen_rows,
            self.get_frozen_bottom_rows(),
            self.grid.frozen_cols
        )
    }

    /// Prepare data for sorting in worker thread
    /// Returns JSON with data and sort configuration
    /// sort_columns_json: JSON array of column indices, e.g. "[0, 1]"
    /// ascending_json: JSON array of booleans, e.g. "[true, false]"
    pub fn prepare_sort_data(
        &self,
        sort_columns_json: &str,
        ascending_json: &str,
    ) -> Result<String, JsValue> {
        let sort_columns: Vec<usize> =
            serde_json::from_str(sort_columns_json).map_err(|e| GridError::InvalidJson {
                error: format!("Invalid sort_columns JSON: {}", e),
            })?;
        let ascending: Vec<bool> =
            serde_json::from_str(ascending_json).map_err(|e| GridError::InvalidJson {
                error: format!("Invalid ascending JSON: {}", e),
            })?;

        Ok(format!(
            r#"{{"data":{},"sort_columns":{},"ascending":{}}}"#,
            self.export_grid_data_json(),
            serde_json::to_string(&sort_columns).unwrap_or_else(|_| "[]".to_string()),
            serde_json::to_string(&ascending).unwrap_or_else(|_| "[]".to_string())
        ))
    }

    /// Apply sorted row indices from worker result
    /// Takes array of row indices representing the new order
    pub fn apply_sorted_indices(&mut self, indices_json: &str) -> Result<(), JsValue> {
        let indices: Vec<usize> =
            serde_json::from_str(indices_json).map_err(|e| GridError::InvalidJson {
                error: format!("Invalid indices JSON: {}", e),
            })?;

        if indices.len() != self.grid.row_count() {
            return Err(GridError::InvalidOperation {
                operation: "apply_sorted_indices".to_string(),
                reason: format!(
                    "Indices length {} does not match row count {}",
                    indices.len(),
                    self.grid.row_count()
                ),
            }
            .into());
        }

        if !self.grid.reorder(&indices) {
            return Err(GridError::InvalidOperation {
                operation: "apply_sorted_indices".into(),
                reason: "Expected a permutation of row indices".into(),
            }
            .into());
        }
        self.invalidate_positions();
        self.viewport.update_visible_range(&self.grid);
        Ok(())
    }
}

#[derive(serde::Deserialize)]
struct InputCell {
    row: usize,
    col: usize,
    value: serde_json::Value,
    #[serde(rename = "type")]
    kind: Option<String>,
}

impl Sheetflow {
    fn checked_input_cells(&self, json: &str) -> Result<Vec<InputCell>, GridError> {
        let invalid = || GridError::InvalidJson {
            error: "Invalid cell coordinates, value or batch size".into(),
        };
        if json.len() > 128 * 1024 * 1024 {
            return Err(invalid());
        }
        let entries: Vec<InputCell> = serde_json::from_str(json).map_err(|_| invalid())?;
        if entries.len() > crate::features::clipboard::MAX_FIELDS {
            return Err(invalid());
        }
        for cell in &entries {
            if cell.row >= self.grid.row_count()
                || cell.col >= self.grid.col_count()
                || cell.value.is_array()
                || cell.value.is_object()
            {
                return Err(invalid());
            }
        }
        Ok(entries)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_creation() {
        let grid = Grid::new(10, 10);
        assert_eq!(grid.row_count(), 10);
        assert_eq!(grid.col_count(), 10);
    }
}
