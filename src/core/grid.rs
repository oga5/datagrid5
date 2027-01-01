use super::cell::{Cell, CellBorders, CellValue, DataType};
use super::storage::Storage;
use std::collections::{HashMap, HashSet};

/// Column group for multi-level headers
#[derive(Clone, Debug)]
pub struct ColumnGroup {
    pub label: String,    // Group label text
    pub start_col: usize, // First column in group (inclusive)
    pub end_col: usize,   // Last column in group (inclusive)
    pub level: usize,     // Header level (0 = top, 1 = second, etc.)
}

impl ColumnGroup {
    pub fn new(label: String, start_col: usize, end_col: usize, level: usize) -> Self {
        Self {
            label,
            start_col,
            end_col,
            level,
        }
    }

    /// Get the span (number of columns) of this group
    #[allow(dead_code)]
    pub fn span(&self) -> usize {
        if self.end_col >= self.start_col {
            self.end_col - self.start_col + 1
        } else {
            0
        }
    }
}

/// Column configuration
#[derive(Clone, Debug)]
pub struct ColumnConfig {
    pub display_name: String, // Display name shown in header
    #[allow(dead_code)]
    pub internal_name: String, // Internal unique identifier
    pub width: f32,           // Column width in pixels
    pub data_type: DataType,
    pub default_value: CellValue,
    pub choices: Vec<String>,
    pub choice_provider: Option<js_sys::Function>,
    pub scale: u32,
    pub format: super::format::DisplayFormat,
    pub editable: bool,   // Can cells in this column be edited
    pub visible: bool,    // Is column visible
    pub sortable: bool,   // Can column be sorted
    pub filterable: bool, // Can column be filtered
    validation_regex: Option<regex::Regex>,
    pub validation_pattern: Option<String>, // Regex pattern for validation (Rust regex syntax)
    pub validation_message: String,         // Error message when validation fails
}

impl ColumnConfig {
    pub(super) fn accepts_pattern(&self, text: &str) -> bool {
        self.validation_pattern.is_none()
            || self
                .validation_regex
                .as_ref()
                .is_some_and(|re| re.is_match(text))
    }

    pub fn new(display_name: String, internal_name: String) -> Self {
        Self {
            display_name,
            internal_name,
            width: 100.0,
            data_type: DataType::Text,
            default_value: CellValue::Empty,
            choices: Vec::new(),
            choice_provider: None,
            scale: 2,
            format: Default::default(),
            editable: true,
            visible: true,
            sortable: true,
            filterable: true,
            validation_regex: None,
            validation_pattern: None,
            validation_message: String::from("入力値が正しくありません"),
        }
    }

    #[allow(dead_code)]
    pub fn with_width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    #[allow(dead_code)]
    pub fn with_data_type(mut self, data_type: DataType) -> Self {
        self.data_type = data_type;
        self
    }

    #[allow(dead_code)]
    pub fn with_editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    #[allow(dead_code)]
    pub fn with_validation(mut self, pattern: String, message: String) -> Self {
        self.validation_regex = regex::Regex::new(&pattern).ok();
        self.validation_pattern = Some(pattern);
        self.validation_message = message;
        self
    }
}

#[derive(Clone)]
pub struct DeletedRow {
    pub index: usize,
    pub id: usize,
    pub pending: bool,
    pub height: f32,
    pub cells: Vec<(usize, Cell)>,
    pub borders: Vec<(usize, CellBorders)>,
}

/// Main grid data structure optimized for sparse data
pub struct Grid {
    rows: usize,
    cols: usize,
    // Display positions map to immutable keys in cell storage.
    order: Vec<usize>,
    next_id: usize,
    pub initial_rows: usize,
    pub pending_deletions: HashSet<usize>,
    cells: Storage,

    // Sparse storage for cell borders (only cells with custom borders)
    // Key: (row, col), Value: CellBorders
    cell_borders: HashMap<(usize, usize), CellBorders>,

    // Column configurations
    pub column_configs: Vec<ColumnConfig>,

    // Column grouping for multi-level headers
    pub column_groups: Vec<ColumnGroup>,
    pub header_levels: usize, // Number of header rows (1 = normal, 2+ = grouped)
    pub header_row_height: f32, // Height of each header row

    // Column widths (in pixels)
    col_widths: Vec<f32>,

    // Row heights (in pixels)
    row_heights: Vec<f32>,
    max_row_height: f32,
    pub(super) row_offsets: std::cell::OnceCell<Vec<f32>>,
    // Candidate columns include past overrides so undo can reactivate them.
    pub(crate) multiline_cols: HashSet<usize>,

    // Default dimensions
    default_col_width: f32,
    default_row_height: f32,

    // Header dimensions
    pub row_header_width: f32,
    pub col_header_height: f32, // Total header height (calculated from header_levels * header_row_height)
    pub show_headers: bool,

    // Sort state
    pub sort_column: Option<usize>,
    pub sort_ascending: bool,
    pub sort_columns: Vec<(usize, bool)>, // Multi-column sort: (col, ascending)

    // Freeze state
    pub frozen_bottom_rows: usize,
    pub frozen_rows: usize,
    pub frozen_cols: usize,

    // Filter state
    pub filters: super::filter::Filters,

    // Grid-wide options
    pub has_formula_overrides: bool,
    pub readonly: bool,             // Read-only mode (no editing)
    pub enable_context_menu: bool,  // Enable right-click context menu
    pub enable_row_selection: bool, // Allow row selection
    pub enable_col_selection: bool, // Allow column selection
    pub show_grid_lines: bool,      // Show grid lines
    pub alternate_row_colors: bool, // Alternate row background colors
}

impl Grid {
    /// Create a new grid with specified dimensions
    pub fn new(rows: usize, cols: usize) -> Self {
        Self::dense(rows, cols)
    }

    pub fn dense(rows: usize, cols: usize) -> Self {
        Self::with_storage(rows, cols, Storage::dense(rows, cols))
    }

    pub fn sparse(rows: usize, cols: usize) -> Self {
        Self::with_storage(rows, cols, Storage::Sparse(HashMap::new()))
    }

    fn with_storage(rows: usize, cols: usize, cells: Storage) -> Self {
        let default_col_width = 100.0;
        let default_row_height = 25.0;

        // Create default column configs
        let column_configs = (0..cols)
            .map(|i| {
                let col_letter = Self::column_index_to_letter(i);
                ColumnConfig::new(col_letter.clone(), format!("col_{}", i))
            })
            .collect();

        Self {
            rows,
            cols,
            order: (0..rows).collect(),
            next_id: rows,
            initial_rows: rows,
            pending_deletions: HashSet::new(),
            cells,
            cell_borders: HashMap::new(),
            column_configs,
            column_groups: Vec::new(),
            header_levels: 1,
            header_row_height: 30.0,
            col_widths: vec![default_col_width; cols],
            row_heights: vec![default_row_height; rows],
            max_row_height: 160.,
            row_offsets: std::cell::OnceCell::new(),
            multiline_cols: HashSet::new(),
            default_col_width,
            default_row_height,
            row_header_width: 60.0,
            col_header_height: 30.0,
            show_headers: true,
            sort_column: None,
            sort_ascending: true,
            sort_columns: Vec::new(),
            frozen_bottom_rows: 0,
            frozen_rows: 0,
            frozen_cols: 0,
            filters: Default::default(),
            has_formula_overrides: false,
            readonly: false,
            enable_context_menu: true,
            enable_row_selection: true,
            enable_col_selection: true,
            show_grid_lines: true,
            alternate_row_colors: false,
        }
    }

    /// Get number of rows
    pub fn row_count(&self) -> usize {
        self.rows
    }

    /// Get number of columns
    pub fn col_count(&self) -> usize {
        self.cols
    }

    /// Get cell at position (row, col)
    pub fn get_cell(&self, row: usize, col: usize) -> Option<&Cell> {
        self.cells.get(*self.order.get(row)?, col)
    }

    /// Get mutable cell at position (row, col)
    pub fn get_cell_mut(&mut self, row: usize, col: usize) -> Option<&mut Cell> {
        self.invalidate_cell_height(col);
        self.cells.get_mut(*self.order.get(row)?, col)
    }

    /// Set cell at position (row, col)
    pub fn set_cell(&mut self, row: usize, col: usize, cell: Cell) {
        self.invalidate_cell_height(col);
        if row < self.rows && col < self.cols {
            *self.cells.entry(self.order[row], col) = cell;
        }
    }

    /// Set cell value at position (row, col)
    pub fn set_value(&mut self, row: usize, col: usize, value: CellValue) {
        self.invalidate_cell_height(col);
        if row < self.rows && col < self.cols {
            let cell = self.cells.entry(self.order[row], col);
            cell.value = value;
            cell.original = None;
        }
    }

    // Validate the entire numeric block before replacing any baselines.
    pub fn load_numbers(&mut self, start: usize, col: usize, width: usize, values: &[f64]) -> bool {
        if width == 0
            || !values.len().is_multiple_of(width)
            || start > self.rows
            || values.len() / width > self.rows - start
            || col > self.cols
            || width > self.cols - col
        {
            return false;
        }
        for (r, row) in values.chunks_exact(width).enumerate() {
            if row.iter().enumerate().any(|(c, v)| {
                !v.is_finite() || self.cell_type(start + r, col + c) != Some(DataType::Number)
            }) {
                return false;
            }
        }
        for (r, row) in values.chunks_exact(width).enumerate() {
            for (c, &v) in row.iter().enumerate() {
                self.set_value(start + r, col + c, CellValue::Number(v));
            }
        }
        true
    }

    pub fn modified_cells(&self) -> impl Iterator<Item = (usize, usize, &Cell)> {
        (0..self.rows).flat_map(move |row| {
            (0..self.cols).filter_map(move |col| {
                self.get_cell(row, col)
                    .filter(|c| c.is_modified())
                    .map(|c| (row, col, c))
            })
        })
    }

    pub fn modified_json(&self) -> String {
        let changes: Vec<_> = self
            .modified_cells()
            .map(|(row, col, c)| {
                serde_json::json!({
                    "row": row, "row_id": self.order[row], "col": col,
                    "original_value": c.original_value().to_string(), "value": c.value.to_string(),
                    "original_type": c.original_value().kind().map(|t| t.name()),
                    "type": c.value.kind().map(|t| t.name())
                })
            })
            .collect();
        serde_json::to_string(&changes).unwrap()
    }

    /// Get cell value
    pub fn get_value(&self, row: usize, col: usize) -> CellValue {
        self.get_cell(row, col)
            .map(|cell| cell.value.clone())
            .unwrap_or(CellValue::Empty)
    }

    /// Get cell value as string
    pub fn get_value_string(&self, row: usize, col: usize) -> String {
        self.get_cell(row, col)
            .map(|cell| cell.value.to_string())
            .unwrap_or_default()
    }

    /// Get column width
    pub fn col_width(&self, col: usize) -> f32 {
        if col < self.cols {
            self.col_widths[col]
        } else {
            self.default_col_width
        }
    }

    /// Set column width
    pub fn set_col_width(&mut self, col: usize, width: f32) {
        self.invalidate_cell_height(col);
        if col < self.cols {
            self.col_widths[col] = width.max(0.0); // Zero hides the column
        }
    }

    pub fn row_lines(&self, row: usize, cols: usize) -> usize {
        self.multiline_cols
            .iter()
            .filter_map(|&col| {
                if col >= cols
                    || self.col_width(col) == 0.
                    || self.cell_type(row, col) != Some(DataType::Multiline)
                {
                    return None;
                }
                match &self.get_cell(row, col)?.value {
                    CellValue::Text(s) => Some(1 + s.matches('\n').count()),
                    _ => None,
                }
            })
            .max()
            .unwrap_or(1)
    }

    pub fn set_max_row_height(&mut self, pixels: f32) {
        self.max_row_height = pixels.max(self.default_row_height);
        self.row_offsets.take();
    }

    fn invalidate_cell_height(&mut self, col: usize) {
        if self.row_offsets.get().is_some() && self.multiline_cols.contains(&col) {
            self.row_offsets.take();
        }
    }

    // A frame can query the same row position for every visible column.
    pub(super) fn offsets(&self) -> &[f32] {
        self.row_offsets.get_or_init(|| {
            let mut offsets = Vec::with_capacity(self.rows + 1);
            offsets.push(0.);
            if self.multiline_cols.is_empty() {
                let mut y = 0.;
                for height in &self.row_heights {
                    y += height;
                    offsets.push(y);
                }
                return offsets;
            }
            for (r, &base) in self.row_heights.iter().enumerate() {
                let lines = self.row_lines(r, self.cols);
                let height = (base + (lines - 1) as f32 * 20.).min(self.max_row_height.max(base));
                offsets.push(offsets[r] + height);
            }
            offsets
        })
    }

    pub fn row_height(&self, row: usize) -> f32 {
        if row >= self.rows {
            return self.default_row_height;
        }
        if self.multiline_cols.is_empty() {
            return self.row_heights[row];
        }
        let offsets = self.offsets();
        offsets[row + 1] - offsets[row]
    }

    /// Set row height
    pub fn set_row_height(&mut self, row: usize, height: f32) {
        self.row_offsets.take();
        if row < self.rows {
            self.row_heights[row] = height.max(15.0); // Minimum height
        }
    }

    /// Calculate X position of column
    pub fn col_x_position(&self, col: usize) -> f32 {
        (0..col).map(|c| self.col_width(c)).sum()
    }

    /// Calculate Y position of row
    pub fn row_y_position(&self, row: usize) -> f32 {
        self.offsets()[row.min(self.rows)]
    }

    /// Get total grid width
    pub fn total_width(&self) -> f32 {
        self.col_widths.iter().sum()
    }

    /// Get total grid height
    pub fn total_height(&self) -> f32 {
        self.row_y_position(self.rows)
    }

    /// Resize grid
    #[allow(dead_code)]
    pub fn resize(&mut self, rows: usize, cols: usize) {
        self.row_offsets.take();
        self.filters.columns.retain(|&c, _| c < cols);
        self.order.truncate(rows);
        while self.order.len() < rows {
            self.order.push(self.next_id);
            self.next_id += 1;
        }
        let kept: HashSet<_> = self.order.iter().copied().collect();
        self.pending_deletions.retain(|id| kept.contains(id));
        self.column_configs
            .resize_with(cols, || ColumnConfig::new(String::new(), String::new()));
        // Remove cells outside new bounds
        self.cells
            .sparse_mut()
            .retain(|&(r, c), _| kept.contains(&r) && c < cols);

        // Remove borders outside new bounds
        self.cell_borders
            .retain(|&(r, c), _| kept.contains(&r) && c < cols);

        // Adjust column widths
        if cols > self.cols {
            self.col_widths.resize(cols, self.default_col_width);
        } else {
            self.col_widths.truncate(cols);
        }

        // Adjust row heights
        if rows > self.rows {
            self.row_heights.resize(rows, self.default_row_height);
        } else {
            self.row_heights.truncate(rows);
        }

        self.rows = rows;
        self.cols = cols;
    }

    /// Clear all cells
    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.row_offsets.take();
        self.cells.clear();
        self.cell_borders.clear();
    }

    /// Fill grid with sample data (for testing)
    #[allow(dead_code)]
    pub fn fill_sample_data(&mut self) {
        // Header row
        for col in 0..self.cols {
            let header = format!("Column {}", col + 1);
            self.set_value(0, col, CellValue::Text(header));
        }

        // Data rows
        for row in 1..self.rows {
            for col in 0..self.cols {
                let value = if col == 0 {
                    CellValue::Text(format!("Row {}", row))
                } else {
                    CellValue::Number((row * self.cols + col) as f64)
                };
                self.set_value(row, col, value);
            }
        }
    }

    /// Get column name (A, B, C, ... Z, AA, AB, ...)
    pub fn get_col_name(col: usize) -> String {
        let mut result = String::new();
        let mut n = col;

        loop {
            let remainder = n % 26;
            result.insert(0, (b'A' + remainder as u8) as char);
            if n < 26 {
                break;
            }
            n = n / 26 - 1;
        }

        result
    }

    pub fn row_id(&self, index: usize) -> Option<usize> {
        self.order.get(index).copied()
    }

    pub fn cell_by_id(&mut self, id: usize, col: usize) -> &mut Cell {
        self.invalidate_cell_height(col);
        self.cells.entry(id, col)
    }

    pub fn column_default(&self, col: usize) -> String {
        self.column_configs
            .get(col)
            .map(|c| c.default_value.to_string())
            .unwrap_or_default()
    }

    pub fn row_defaults(&self) -> Vec<(usize, CellValue)> {
        self.column_configs
            .iter()
            .enumerate()
            .filter(|(_, cfg)| !cfg.default_value.is_empty())
            .map(|(col, cfg)| (col, cfg.default_value.clone()))
            .collect()
    }

    pub fn insert_batch(&mut self, index: usize, count: usize) -> Option<crate::EditAction> {
        self.insert_with_defaults(index, count, self.row_defaults())
    }

    pub(crate) fn insert_with_defaults(
        &mut self,
        index: usize,
        count: usize,
        defaults: Vec<(usize, CellValue)>,
    ) -> Option<crate::EditAction> {
        if self.readonly || index > self.rows || count == 0 || count > self.rows.max(1) {
            return None;
        }
        let first = self.next_id;
        let next = first.checked_add(count)?;
        // Check every row-dependent choice before allocating IDs or changing the grid.
        for (col, value) in &defaults {
            let cfg = &self.column_configs[*col];
            if !cfg.accepts_pattern(&value.to_string()) {
                return None;
            }
            if cfg.choice_provider.is_some() {
                let text = wasm_bindgen::JsValue::from_str(&value.to_string());
                for n in 0..count {
                    if !self
                        .choices_for_id(index + n, *col, first + n)?
                        .includes(&text, 0)
                    {
                        return None;
                    }
                }
            }
        }
        self.next_id = next;
        self.insert_ids(index, first, count, &defaults);
        Some(crate::EditAction::InsertRows {
            index,
            first,
            count,
            defaults,
        })
    }

    pub fn insert_ids(
        &mut self,
        index: usize,
        first: usize,
        count: usize,
        defaults: &[(usize, CellValue)],
    ) {
        self.row_offsets.take();
        self.order.splice(index..index, first..first + count);
        self.row_heights.splice(
            index..index,
            std::iter::repeat_n(self.default_row_height, count),
        );
        self.rows += count;
        for row in index..index + count {
            for (col, value) in defaults {
                self.set_value(row, *col, value.clone());
            }
        }
    }

    pub fn pending(&self, row: usize) -> bool {
        self.row_id(row)
            .is_some_and(|id| self.pending_deletions.contains(&id))
    }

    pub fn set_pending(&mut self, ids: &[usize], pending: bool) {
        for &id in ids {
            if pending {
                self.pending_deletions.insert(id);
            } else {
                self.pending_deletions.remove(&id);
            }
        }
    }

    pub fn change_rows(
        &mut self,
        indices: &[u32],
        defer: bool,
        cancel: bool,
    ) -> Option<crate::EditAction> {
        if self.readonly {
            return None;
        }
        let mut remove = Vec::new();
        let mut marks = Vec::new();
        for &index in indices {
            let row = index as usize;
            let id = self.row_id(row)?;
            if cancel || (defer && id < self.initial_rows) {
                if self.pending(row) == cancel {
                    marks.push(id);
                }
            } else {
                remove.push(row);
            }
        }
        let mut actions = Vec::new();
        if !marks.is_empty() {
            self.set_pending(&marks, !cancel);
            actions.push(crate::EditAction::RowMarks {
                ids: marks,
                pending: !cancel,
            });
        }
        if !remove.is_empty() {
            let rows = self.remove_rows(&remove, false);
            actions.push(crate::EditAction::DeleteRows { rows });
        }
        match actions.len() {
            0 => None,
            1 => actions.pop(),
            _ => Some(crate::EditAction::Batch(actions)),
        }
    }

    pub fn delete_rows(&mut self, indices: &[usize]) -> Vec<DeletedRow> {
        self.remove_rows(indices, true)
    }

    fn remove_rows(&mut self, indices: &[usize], keep_one: bool) -> Vec<DeletedRow> {
        self.row_offsets.take();
        let mut remove = vec![false; self.rows];
        for &i in indices {
            if i < self.rows {
                remove[i] = true;
            }
        }
        // Preserve the first row when every row was selected.
        if keep_one && !remove.is_empty() && remove.iter().all(|&x| x) {
            remove[0] = false;
        }
        let mut deleted = Vec::new();
        let mut slots = HashMap::new();
        for (index, &id) in self.order.iter().enumerate() {
            if remove[index] {
                slots.insert(id, deleted.len());
                deleted.push(DeletedRow {
                    index,
                    id,
                    pending: self.pending_deletions.remove(&id),
                    height: self.row_heights[index],
                    cells: Vec::new(),
                    borders: Vec::new(),
                });
            }
        }
        if deleted.is_empty() {
            return deleted;
        }
        self.cells.take_rows(&slots, &mut deleted);
        self.cell_borders.retain(|&(id, col), borders| {
            if let Some(&slot) = slots.get(&id) {
                deleted[slot].borders.push((col, borders.clone()));
                return false;
            }
            true
        });
        self.order.retain(|id| !slots.contains_key(id));
        let mut flags = remove.into_iter();
        self.row_heights.retain(|_| !flags.next().unwrap());
        self.rows = self.order.len();
        deleted
    }

    pub fn delete_ids(&mut self, ids: HashSet<usize>) -> Vec<DeletedRow> {
        let indices: Vec<_> = self
            .order
            .iter()
            .enumerate()
            .filter_map(|(i, id)| ids.contains(id).then_some(i))
            .collect();
        self.remove_rows(&indices, false)
    }

    pub fn restore_rows(&mut self, rows: &[DeletedRow]) {
        self.row_offsets.take();
        let mut remaining = std::mem::take(&mut self.order)
            .into_iter()
            .zip(std::mem::take(&mut self.row_heights));
        self.rows += rows.len();
        self.order.reserve(self.rows);
        self.row_heights.reserve(self.rows);
        for row in rows {
            while self.order.len() < row.index {
                let (id, height) = remaining.next().unwrap();
                self.order.push(id);
                self.row_heights.push(height);
            }
            if row.pending {
                self.pending_deletions.insert(row.id);
            }
            self.order.push(row.id);
            self.row_heights.push(row.height);
            for (col, cell) in &row.cells {
                *self.cells.entry(row.id, *col) = cell.clone();
            }
            for (col, borders) in &row.borders {
                self.cell_borders.insert((row.id, *col), borders.clone());
            }
        }
        for (id, height) in remaining {
            self.order.push(id);
            self.row_heights.push(height);
        }
    }

    pub fn reorder(&mut self, indices: &[usize]) -> bool {
        self.row_offsets.take();
        let mut seen = vec![false; self.rows];
        if indices.len() != self.rows
            || indices
                .iter()
                .any(|&i| i >= self.rows || std::mem::replace(&mut seen[i], true))
        {
            return false;
        }
        self.order = indices.iter().map(|&i| self.order[i]).collect();
        self.row_heights = indices.iter().map(|&i| self.row_heights[i]).collect();
        true
    }

    pub fn swap_rows(&mut self, a: usize, b: usize) {
        self.row_offsets.take();
        self.order.swap(a, b);
        self.row_heights.swap(a, b);
    }

    /// Insert a new column at the specified position
    pub fn insert_column(&mut self, at_index: usize) {
        self.row_offsets.take();
        if at_index > self.cols {
            return;
        }

        self.multiline_cols = self
            .multiline_cols
            .drain()
            .map(|c| if c >= at_index { c + 1 } else { c })
            .collect();
        let shifted = self.filters.columns.split_off(&at_index);
        self.filters
            .columns
            .extend(shifted.into_iter().map(|(c, r)| (c + 1, r)));
        // Move all cells at or after the insertion point right by one column
        let mut new_cells = HashMap::new();
        for ((row, col), cell) in self.cells.sparse_mut().drain() {
            if col >= at_index {
                new_cells.insert((row, col + 1), cell);
            } else {
                new_cells.insert((row, col), cell);
            }
        }
        self.cells = Storage::Sparse(new_cells);

        // Move all borders at or after the insertion point right by one column
        let mut new_borders = HashMap::new();
        for ((row, col), borders) in self.cell_borders.drain() {
            if col >= at_index {
                new_borders.insert((row, col + 1), borders);
            } else {
                new_borders.insert((row, col), borders);
            }
        }
        self.cell_borders = new_borders;

        self.column_configs.insert(
            at_index,
            ColumnConfig::new(
                Self::column_index_to_letter(at_index),
                format!("col_{}", at_index),
            ),
        );
        // Insert new column width
        self.col_widths.insert(at_index, self.default_col_width);
        self.cols += 1;
    }

    /// Delete a column at the specified position
    pub fn delete_column(&mut self, index: usize) {
        self.row_offsets.take();
        if index >= self.cols || self.cols <= 1 {
            return;
        }

        self.multiline_cols = self
            .multiline_cols
            .drain()
            .filter(|&c| c != index)
            .map(|c| if c > index { c - 1 } else { c })
            .collect();
        self.filters.columns.remove(&index);
        let shifted = self.filters.columns.split_off(&index);
        self.filters
            .columns
            .extend(shifted.into_iter().map(|(c, r)| (c - 1, r)));
        // Remove cells in the deleted column and shift remaining cells left
        let mut new_cells = HashMap::new();
        for ((row, col), cell) in self.cells.sparse_mut().drain() {
            if col == index {
                // Skip cells in deleted column
                continue;
            } else if col > index {
                // Shift columns left
                new_cells.insert((row, col - 1), cell);
            } else {
                new_cells.insert((row, col), cell);
            }
        }
        self.cells = Storage::Sparse(new_cells);

        // Remove borders in the deleted column and shift remaining borders left
        let mut new_borders = HashMap::new();
        for ((row, col), borders) in self.cell_borders.drain() {
            if col == index {
                // Skip borders in deleted column
                continue;
            } else if col > index {
                // Shift columns left
                new_borders.insert((row, col - 1), borders);
            } else {
                new_borders.insert((row, col), borders);
            }
        }
        self.cell_borders = new_borders;

        self.column_configs.remove(index);
        // Remove column width
        if index < self.col_widths.len() {
            self.col_widths.remove(index);
        }
        self.cols -= 1;
    }

    /// Sort grid by column
    pub fn sort_by_column(&mut self, col: usize, ascending: bool) {
        if col >= self.cols {
            return;
        }

        // Store sort state
        self.sort_column = Some(col);
        self.sort_ascending = ascending;

        self.sort_rows(&[(col, ascending)]);

        // Clear multi-column sort when single column sort is used
        self.sort_columns.clear();
    }

    pub fn toggle_sort_key(&mut self, col: usize) {
        if col >= self.col_count() {
            return;
        }
        if self.sort_columns.is_empty() {
            if let Some(primary) = self.sort_column {
                self.sort_columns.push((primary, self.sort_ascending));
            }
        }
        match self.sort_columns.iter().position(|&(c, _)| c == col) {
            Some(i) if self.sort_columns[i].1 => self.sort_columns[i].1 = false,
            Some(i) => {
                self.sort_columns.remove(i);
            }
            None => self.sort_columns.push((col, true)),
        }
        self.sort_column = self.sort_columns.first().map(|key| key.0);
        self.sort_ascending = self.sort_columns.first().is_none_or(|key| key.1);
        self.sort_by_multiple_columns();
    }

    /// Add column to multi-column sort (for Shift+Click)
    pub fn add_sort_column(&mut self, col: usize, ascending: bool) {
        if col >= self.cols {
            return;
        }

        // Check if column already in sort list
        if let Some(pos) = self.sort_columns.iter().position(|(c, _)| *c == col) {
            // Update sort direction
            self.sort_columns[pos] = (col, ascending);
        } else {
            // Add new column to sort list
            self.sort_columns.push((col, ascending));
        }

        // Update primary sort column for compatibility
        if !self.sort_columns.is_empty() {
            self.sort_column = Some(self.sort_columns[0].0);
            self.sort_ascending = self.sort_columns[0].1;
        }

        // Perform multi-column sort
        self.sort_by_multiple_columns();
    }

    /// Sort by multiple columns
    pub fn sort_by_multiple_columns(&mut self) {
        self.sort_rows(&self.sort_columns.clone());
    }

    fn sort_rows(&mut self, keys: &[(usize, bool)]) {
        if keys.is_empty() || self.rows < 2 {
            return;
        }
        // Resolve formulas once, borrow ordinary cells, then sort only row indices.
        let mut values = Vec::with_capacity(self.rows * keys.len());
        for row in 0..self.rows {
            for &(col, _) in keys {
                values.push(self.resolved(row, col));
            }
        }
        let mut indices: Vec<_> = (0..self.rows).collect();
        indices.sort_by(|&a, &b| {
            for (i, &(_, ascending)) in keys.iter().enumerate() {
                let cmp = values[a * keys.len() + i].compare(&values[b * keys.len() + i]);
                if !cmp.is_eq() {
                    return if ascending { cmp } else { cmp.reverse() };
                }
            }
            std::cmp::Ordering::Equal
        });
        self.reorder(&indices);
    }

    /// Clear multi-column sort
    pub fn clear_multi_column_sort(&mut self) {
        self.sort_columns.clear();
        self.sort_column = None;
    }

    /// Get multi-column sort state
    #[allow(dead_code)]
    pub fn get_sort_columns(&self) -> &[(usize, bool)] {
        &self.sort_columns
    }

    pub fn is_row_filtered(&self, row: usize) -> bool {
        row < self.rows && !self.filters.matches(self, row, None)
    }

    /// Get count of visible (non-filtered) rows
    pub fn visible_row_count(&self) -> usize {
        if self.filters.columns.is_empty() {
            return self.rows;
        }
        (0..self.rows).filter(|&r| !self.is_row_filtered(r)).count()
    }

    /// Get frozen row bounds (y positions)
    #[allow(dead_code)]
    pub fn frozen_row_bounds(&self) -> (f32, f32) {
        (0., self.row_y_position(self.frozen_rows))
    }

    /// Get frozen column bounds (x positions)
    #[allow(dead_code)]
    pub fn frozen_col_bounds(&self) -> (f32, f32) {
        if self.frozen_cols == 0 {
            return (0.0, 0.0);
        }

        let mut x = 0.0;
        for col in 0..self.frozen_cols.min(self.cols) {
            x += self.col_width(col);
        }
        (0.0, x)
    }
    pub fn column_borders(&self, col: usize) -> Vec<(usize, CellBorders)> {
        self.cell_borders
            .iter()
            .filter(|((_, c), _)| *c == col)
            .map(|(&(id, _), b)| (id, b.clone()))
            .collect()
    }

    pub fn restore_column_borders(&mut self, col: usize, borders: &[(usize, CellBorders)]) {
        for (id, b) in borders {
            self.cell_borders.insert((*id, col), b.clone());
        }
    }

    pub fn can_edit(&self, row: usize, col: usize) -> bool {
        !self.readonly
            && row < self.rows
            && col < self.cols
            && self.get_cell(row, col).is_none_or(|c| c.editable)
            && self
                .cell_settings(row, col)
                .and_then(|s| s.readonly)
                .map_or_else(|| self.is_column_editable(col), |v| !v)
    }

    pub fn cell_choices(
        &self,
        row: usize,
        col: usize,
    ) -> Result<js_sys::Array, wasm_bindgen::JsValue> {
        let config = self
            .get_column_config(col)
            .ok_or_else(|| wasm_bindgen::JsValue::from_str("Invalid column"))?;
        if let Some(choices) = self
            .cell_settings(row, col)
            .and_then(|s| s.choices.as_ref())
        {
            return Ok(choices.iter().map(wasm_bindgen::JsValue::from).collect());
        }
        if config.choice_provider.is_some() {
            return self
                .dynamic_choices(row, col)
                .ok_or_else(|| wasm_bindgen::JsValue::from_str("Choice provider failed"));
        }
        Ok(config
            .choices
            .iter()
            .map(wasm_bindgen::JsValue::from)
            .collect())
    }
    fn dynamic_choices(&self, row: usize, col: usize) -> Option<js_sys::Array> {
        self.choices_for_id(row, col, self.row_id(row)?)
    }
    fn choices_for_id(&self, row: usize, col: usize, id: usize) -> Option<js_sys::Array> {
        let provider = self.column_configs.get(col)?.choice_provider.as_ref()?;
        let result = provider
            .call3(
                &wasm_bindgen::JsValue::UNDEFINED,
                &row.into(),
                &col.into(),
                &id.into(),
            )
            .ok()?;
        use wasm_bindgen::JsCast;
        result.dyn_into().ok()
    }
    pub fn set_choice_provider(&mut self, col: usize, provider: js_sys::Function) -> bool {
        let Some(cfg) = self.column_configs.get_mut(col) else {
            return false;
        };
        if cfg.data_type != DataType::Enum {
            return false;
        }
        cfg.choice_provider = Some(provider);
        true
    }
    pub fn parse_value(&self, row: usize, col: usize, text: &str) -> Option<CellValue> {
        self.parse_with_settings(row, col, text, self.cell_settings(row, col))
    }
    pub(super) fn parse_with_settings(
        &self,
        row: usize,
        col: usize,
        text: &str,
        settings: Option<&super::format::CellSettings>,
    ) -> Option<CellValue> {
        let config = self.column_configs.get(col)?;
        let kind = settings
            .and_then(|s| s.data_type)
            .unwrap_or(config.data_type);
        let choices = settings.and_then(|s| s.choices.as_deref());
        let scale = settings.and_then(|s| s.scale).unwrap_or(config.scale);
        if text.is_empty() {
            return Some(CellValue::Empty);
        }
        if kind == DataType::Enum && choices.is_none() && config.choice_provider.is_some() {
            return self
                .dynamic_choices(row, col)?
                .includes(&text.into(), 0)
                .then(|| CellValue::Enum(text.to_owned()));
        }
        let value = CellValue::parse(kind, text, choices.unwrap_or(&config.choices), scale)?;
        if let CellValue::Formula(source) = &value {
            super::formula::evaluate(source, row, true, |r, c| {
                if r >= self.row_count()
                    || !matches!(
                        self.cell_type(r, c)?,
                        DataType::Number | DataType::Decimal | DataType::Integer
                    )
                {
                    return None;
                }
                Some(rust_decimal::Decimal::ONE)
            })?;
        }
        Some(value)
    }

    pub fn validated_value(&self, row: usize, col: usize, text: &str) -> Option<CellValue> {
        if !self.valid_input(row, col, text) {
            return None;
        }
        self.parse_value(row, col, text)
    }
    pub fn valid_input(&self, row: usize, col: usize, text: &str) -> bool {
        if !self.can_edit(row, col) {
            return false;
        }
        self.column_configs[col].accepts_pattern(text)
    }

    pub fn edit(
        &mut self,
        row: usize,
        col: usize,
        text: &str,
    ) -> Option<(usize, usize, CellValue, CellValue)> {
        let new = self.validated_value(row, col, text)?;
        self.apply_validated(row, col, new)
    }
    pub fn apply_validated(
        &mut self,
        row: usize,
        col: usize,
        new: CellValue,
    ) -> Option<(usize, usize, CellValue, CellValue)> {
        let old = self.get_value(row, col);
        if new == old {
            return None;
        }
        let id = self.order[row];
        let cell = self.cell_by_id(id, col);
        cell.edit_value(new.clone());
        Some((id, col, old, new))
    }

    /// Get all cells in a specific column (for undo/redo)
    pub fn get_column_cells(&self, col: usize) -> Vec<(usize, Cell)> {
        self.cells.column(col)
    }

    /// Restore cells for a specific column (for undo)
    pub fn restore_column_cells(&mut self, col: usize, cells: &[(usize, Cell)]) {
        self.row_offsets.take();
        for (row, cell) in cells {
            if cell.settings.as_ref().and_then(|s| s.data_type) == Some(DataType::Multiline) {
                self.multiline_cols.insert(col);
            }
            *self.cells.entry(*row, col) = cell.clone();
        }
    }

    /// Convert column index to letter (0 -> A, 1 -> B, ..., 25 -> Z, 26 -> AA, ...)
    pub fn column_index_to_letter(index: usize) -> String {
        let mut result = String::new();
        let mut n = index + 1;

        while n > 0 {
            let rem = (n - 1) % 26;
            result.insert(0, (b'A' + rem as u8) as char);
            n = (n - 1) / 26;
        }

        result
    }

    /// Set column configuration by index
    pub fn set_column_config(&mut self, col: usize, config: ColumnConfig) {
        self.row_offsets.take();
        if col < self.cols {
            if config.data_type == DataType::Multiline {
                self.multiline_cols.insert(col);
            }
            if col < self.column_configs.len() {
                self.column_configs[col] = config;
            } else {
                // Extend configs if needed
                while self.column_configs.len() < col {
                    let default = ColumnConfig::new(
                        Self::column_index_to_letter(self.column_configs.len()),
                        format!("col_{}", self.column_configs.len()),
                    );
                    self.column_configs.push(default);
                }
                self.column_configs.push(config);
            }

            // Update column width if specified
            if col < self.col_widths.len() {
                self.col_widths[col] = self.column_configs[col].width;
            }
        }
    }

    /// Get column configuration by index
    pub fn get_column_config(&self, col: usize) -> Option<&ColumnConfig> {
        self.column_configs.get(col)
    }

    /// Get column index by internal name
    #[allow(dead_code)]
    pub fn get_column_by_name(&self, name: &str) -> Option<usize> {
        self.column_configs
            .iter()
            .position(|c| c.internal_name == name)
    }

    // ========== Column Group Management ==========

    /// Add a column group for multi-level headers
    pub fn add_column_group(
        &mut self,
        label: String,
        start_col: usize,
        end_col: usize,
        level: usize,
    ) {
        let group = ColumnGroup::new(label, start_col, end_col, level);
        self.column_groups.push(group);

        // Update header levels if this group introduces a new level
        let max_level = self
            .column_groups
            .iter()
            .map(|g| g.level)
            .max()
            .unwrap_or(0);
        self.header_levels = max_level + 2; // +1 for the level itself (0-indexed), +1 for the column headers row

        // Update total header height
        self.col_header_height = self.header_row_height * self.header_levels as f32;
    }

    /// Clear all column groups
    pub fn clear_column_groups(&mut self) {
        self.column_groups.clear();
        self.header_levels = 1;
        self.col_header_height = self.header_row_height;
    }

    /// Get column groups at a specific level
    pub fn get_column_groups_at_level(&self, level: usize) -> Vec<&ColumnGroup> {
        self.column_groups
            .iter()
            .filter(|g| g.level == level)
            .collect()
    }

    /// Set header row height (affects total header height)
    pub fn set_header_row_height(&mut self, height: f32) {
        self.header_row_height = height;
        self.col_header_height = self.header_row_height * self.header_levels as f32;
    }

    // ========== Column Validation ==========

    /// Set validation pattern for a column
    pub fn set_column_validation(&mut self, col: usize, pattern: String, message: String) {
        if col < self.column_configs.len() {
            self.column_configs[col].validation_regex = regex::Regex::new(&pattern).ok();
            self.column_configs[col].validation_pattern = Some(pattern);
            self.column_configs[col].validation_message = message;
        }
    }

    /// Clear validation pattern for a column
    pub fn clear_column_validation(&mut self, col: usize) {
        if col < self.column_configs.len() {
            self.column_configs[col].validation_regex = None;
            self.column_configs[col].validation_pattern = None;
            self.column_configs[col].validation_message = String::from("入力値が正しくありません");
        }
    }

    /// Get validation pattern for a column
    pub fn get_column_validation(&self, col: usize) -> Option<(String, String)> {
        if col < self.column_configs.len() {
            if let Some(pattern) = &self.column_configs[col].validation_pattern {
                return Some((
                    pattern.clone(),
                    self.column_configs[col].validation_message.clone(),
                ));
            }
        }
        None
    }

    // ========== Column Editable Control ==========

    /// Set whether a column is editable
    pub fn set_column_editable(&mut self, col: usize, editable: bool) {
        if col < self.column_configs.len() {
            self.column_configs[col].editable = editable;
        }
    }

    /// Check if a column is editable
    pub fn is_column_editable(&self, col: usize) -> bool {
        if col < self.column_configs.len() {
            return self.column_configs[col].editable;
        }
        true // Default to editable if column doesn't exist
    }

    /// Get editable status for all columns
    pub fn get_all_column_editable_status(&self) -> Vec<bool> {
        self.column_configs.iter().map(|c| c.editable).collect()
    }

    // ========== Cell Border Management ==========

    /// Get borders for a specific cell
    pub fn get_cell_borders(&self, row: usize, col: usize) -> Option<&CellBorders> {
        self.cell_borders.get(&(*self.order.get(row)?, col))
    }

    /// Get mutable borders for a specific cell
    #[allow(dead_code)]
    pub fn get_cell_borders_mut(&mut self, row: usize, col: usize) -> Option<&mut CellBorders> {
        self.cell_borders.get_mut(&(*self.order.get(row)?, col))
    }

    /// Set borders for a specific cell
    pub fn set_cell_borders_at(&mut self, row: usize, col: usize, borders: CellBorders) {
        if row < self.rows && col < self.cols {
            self.cell_borders.insert((self.order[row], col), borders);
        }
    }

    /// Remove borders for a specific cell
    pub fn remove_cell_borders(&mut self, row: usize, col: usize) {
        if let Some(&id) = self.order.get(row) {
            self.cell_borders.remove(&(id, col));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_creation() {
        let grid = Grid::new(100, 50);
        assert_eq!(grid.row_count(), 100);
        assert_eq!(grid.col_count(), 50);
    }

    #[test]
    fn test_cell_operations() {
        let mut grid = Grid::new(10, 10);

        grid.set_value(5, 5, CellValue::Text("test".to_string()));
        assert_eq!(grid.get_value_string(5, 5), "test");

        grid.set_value(3, 3, CellValue::Number(42.0));
        assert_eq!(grid.get_value_string(3, 3), "42");
    }
}

#[cfg(test)]
#[test]
fn storage_defaults_to_dense_and_supports_sparse() {
    assert!(matches!(Grid::new(2, 3).cells, Storage::Dense { .. }));
    assert!(matches!(Grid::sparse(2, 3).cells, Storage::Sparse(_)));
}
