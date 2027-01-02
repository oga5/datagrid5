//! Canvas-independent adapter for the static demo's virtual table.
use crate::features::undo_redo::{SortState, ViewState};
use crate::{CellValue, DataType, EditAction, Grid, UndoRedoState, Viewport};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Playground {
    grid: Grid,
    natural_order: Vec<usize>,
    history: UndoRedoState,
    viewport: Viewport,
    view: ViewState,
}

#[wasm_bindgen]
impl Playground {
    /// Configure types on empty columns. Formats can be changed independently.
    pub fn configure_column(&mut self, col: usize, json: &str) -> bool {
        self.grid.configure_column(col, json)
    }
    pub fn column_format(&self, col: usize) -> String {
        serde_json::to_string(
            &self
                .grid
                .get_column_config(col)
                .map(|column| &column.format),
        )
        .unwrap_or_else(|_| "null".into())
    }
    pub fn column_default(&self, col: usize) -> String {
        self.grid.column_default(col)
    }
    pub fn column_readonly(&self, col: usize) -> bool {
        !self.grid.is_column_editable(col)
    }
    pub fn set_column_readonly(&mut self, col: usize, readonly: bool) {
        if col < self.grid.col_count() && self.column_readonly(col) != readonly {
            self.grid.set_column_editable(col, !readonly);
            self.record(EditAction::ColumnReadonly { col, readonly });
        }
    }
    pub fn has_cell_settings(&self, row: usize, col: usize) -> bool {
        self.grid.cell_settings(row, col).is_some()
    }
    pub fn configure_cell(&mut self, row: usize, col: usize, json: &str) -> bool {
        let Some(action) = self.grid.configure_cell(row, col, json) else {
            return false;
        };
        self.record(action);
        true
    }
    pub fn cell_type(&self, row: usize, col: usize) -> String {
        self.grid
            .cell_type(row, col)
            .map_or("", |t| t.name())
            .into()
    }
    pub fn cell_settings(&self, row: usize, col: usize) -> String {
        self.grid
            .cell_settings(row, col)
            .map_or_else(|| "{}".into(), |s| serde_json::to_string(s).unwrap())
    }
    pub fn can_edit(&self, row: usize, col: usize) -> bool {
        self.grid.can_edit(row, col)
    }
    pub fn display_value(&self, row: usize, col: usize) -> String {
        self.grid.display_text(row, col)
    }
    pub fn row_line_counts(&self, rows: &[u32], cols: usize) -> Vec<u32> {
        rows.iter()
            .map(|&row| self.grid.row_lines(row as usize, cols) as u32)
            .collect()
    }
    pub fn column_type(&self, col: usize) -> String {
        self.grid
            .get_column_config(col)
            .map_or("", |c| c.data_type.name())
            .into()
    }
    pub fn set_choice_provider(&mut self, col: usize, provider: js_sys::Function) -> bool {
        self.grid.set_choice_provider(col, provider)
    }
    pub fn cell_choices(&self, row: usize, col: usize) -> Result<js_sys::Array, JsValue> {
        self.grid.cell_choices(row, col)
    }
    pub fn column_choices(&self, col: usize) -> String {
        self.grid.get_column_config(col).map_or_else(
            || "[]".into(),
            |c| serde_json::to_string(&c.choices).unwrap(),
        )
    }

    #[wasm_bindgen(constructor)]
    pub fn new(rows: usize, cols: usize) -> Self {
        let mut grid = Grid::new(rows, cols);
        for (col, config) in grid.column_configs.iter_mut().enumerate() {
            if matches!(col, 3..=5 | 8..) {
                config.data_type = DataType::Number;
            }
        }
        Self {
            grid,
            natural_order: (0..rows).collect(),
            history: UndoRedoState::new(),
            view: ViewState::default(),
            viewport: Viewport::new(1., 1.),
        }
    }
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
        self.record(action);
        true
    }
    pub fn cancel_row_deletion(&mut self, rows: &[u32]) -> bool {
        let Some(action) = self.grid.change_rows(rows, false, true) else {
            return false;
        };
        self.record(action);
        true
    }
    pub fn insert_rows(&mut self, index: usize, count: usize) -> bool {
        let anchor = self.grid.row_id(index);
        let mut defaults = self.grid.row_defaults();
        // The playground's monthly sales and chart are projections of the month columns.
        if self.grid.col_count() >= 20
            && defaults.iter().any(|(c, _)| *c == 3 || (8..20).contains(c))
        {
            if !defaults.iter().any(|(c, _)| *c == 8) {
                if let Some((_, value)) = defaults.iter().find(|(c, _)| *c == 3) {
                    defaults.push((8, value.clone()));
                }
            }
            defaults.retain(|(col, _)| !(3..=5).contains(col));
            let summary =
                Self::sales_summary(|col| defaults.iter().find(|(c, _)| *c == col)?.1.number());
            defaults.extend(summary.into_iter().filter_map(|(col, n)| {
                n.filter(|v| v.is_finite())
                    .map(|value| (col, CellValue::Number(value)))
            }));
        }
        let Some(action) = self.grid.insert_with_defaults(index, count, defaults) else {
            return false;
        };
        let pos = anchor
            .and_then(|id| self.natural_order.iter().position(|&x| x == id))
            .unwrap_or(self.natural_order.len());
        let first = self.grid.row_id(index).unwrap();
        self.natural_order.splice(pos..pos, first..first + count);
        self.record(action);
        true
    }
    pub fn load(&mut self, start: usize, json: &str) -> Result<(), JsValue> {
        self.load_at(start, 0, json)
    }
    pub fn load_numbers(&mut self, start: usize, col: usize, width: usize, values: &[f64]) -> bool {
        self.grid.load_numbers(start, col, width, values)
    }
    pub fn load_at(&mut self, start: usize, col: usize, json: &str) -> Result<(), JsValue> {
        let data: Vec<Vec<serde_json::Value>> =
            serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        if start > self.grid.row_count()
            || data.len() > self.grid.row_count() - start
            || col > self.grid.col_count()
            || data.iter().any(|r| r.len() > self.grid.col_count() - col)
        {
            return Err(JsValue::from_str("Data exceeds grid bounds"));
        }
        for (r, row) in data.into_iter().enumerate() {
            for (offset, value) in row.into_iter().enumerate() {
                let c = col + offset;
                let cell = match value {
                    serde_json::Value::Number(n)
                        if self.grid.cell_type(start + r, c) == Some(DataType::Number) =>
                    {
                        CellValue::Number(n.as_f64().unwrap())
                    }
                    serde_json::Value::Null => CellValue::Empty,
                    _ => {
                        let text = match value {
                            serde_json::Value::String(s) => s,
                            other => other.to_string(),
                        };
                        self.grid
                            .parse_value(start + r, c, &text)
                            .ok_or_else(|| JsValue::from_str("Invalid sample value"))?
                    }
                };
                self.grid.set_value(start + r, c, cell);
            }
        }
        Ok(())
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

    pub fn value(&self, row: usize, col: usize) -> String {
        self.grid.get_value_string(row, col)
    }
    pub fn row_count(&self) -> usize {
        self.grid.row_count()
    }

    pub fn id(&self, row: usize) -> Option<usize> {
        self.grid.row_id(row)
    }
    /// Input and output layout: scroll offsets, then optional anchor and extent.
    pub fn capture_view(&mut self, x: f32, y: f32, coords: &[u32]) {
        self.view = ViewState {
            scroll: (x, y),
            ..Default::default()
        };
        if let [r, c, end_r, end_c] = coords {
            self.view.anchor = Some((*r as usize, *c as usize));
            self.view.cells.push((*end_r as usize, *end_c as usize));
        }
    }
    pub fn history_view(&self, redo: bool) -> Vec<f32> {
        let Some(view) = self.history.next_view(redo) else {
            return Vec::new();
        };
        let mut result = vec![view.scroll.0, view.scroll.1];
        if let (Some((r, c)), Some(&(end_r, end_c))) = (view.anchor, view.cells.first()) {
            result.extend([r as f32, c as f32, end_r as f32, end_c as f32]);
        }
        result
    }
    pub fn layout_action(&self, redo: bool) -> bool {
        self.history.next_is_layout(redo)
    }
    pub fn sort_keys(&self) -> Vec<i32> {
        let encode = |c: usize, asc: bool| (c as i32 + 1) * if asc { 1 } else { -1 };
        if self.grid.sort_columns.is_empty() {
            return self
                .grid
                .sort_column
                .map(|c| vec![encode(c, self.grid.sort_ascending)])
                .unwrap_or_default();
        }
        self.grid
            .sort_columns
            .iter()
            .map(|&(c, asc)| encode(c, asc))
            .collect()
    }
    /// Signed, one-based keys use the same encoding as sort_keys().
    /// An empty list restores the original sample order without resetting widths.
    pub fn set_sort_keys(&mut self, keys: &[i32]) -> bool {
        let mut seen = vec![false; self.grid.col_count()];
        let mut columns = Vec::new();
        for &key in keys {
            let index = key.unsigned_abs() as usize;
            if index == 0 || index > seen.len() || seen[index - 1] {
                return false;
            }
            seen[index - 1] = true;
            columns.push((index - 1, key > 0));
        }
        let positions = columns.is_empty().then(|| self.original_positions());
        self.change_sort(|grid| {
            if let Some(&(col, asc)) = columns.first() {
                grid.sort_column = Some(col);
                grid.sort_ascending = asc;
                grid.sort_columns = columns;
                grid.sort_by_multiple_columns();
            } else {
                grid.reorder(positions.as_ref().unwrap());
                grid.clear_multi_column_sort();
            }
        });
        true
    }
    pub fn toggle_multi_column_sort(&mut self, col: usize) {
        self.change_sort(|g| g.toggle_sort_key(col));
    }
    pub fn default_column_width(&mut self, col: usize, width: f32) {
        self.grid.set_col_width(col, width);
    }
    pub fn reset_order(&mut self) {
        self.grid.reorder(&self.original_positions());
        self.grid.clear_multi_column_sort();
        self.grid.filters = Default::default();
        self.history.reset_layout();
    }

    pub fn sort(&mut self, col: usize, ascending: bool) {
        self.change_sort(|g| g.sort_by_column(col, ascending));
    }
    pub fn edit(&mut self, row: usize, col: usize, text: &str) -> bool {
        let mut changes = vec![];
        if !self.update(row, col, text, &mut changes) {
            return false;
        }
        if !changes.is_empty() {
            if col == 3 || (8..20).contains(&col) {
                self.summarize(row, &mut changes);
            }
            self.record(EditAction::SetMultipleCells { cells: changes });
        }
        true
    }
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
    pub fn column_widths(&self) -> Vec<f32> {
        (0..self.grid.col_count())
            .map(|c| self.grid.col_width(c))
            .collect()
    }
    pub fn set_column_width(&mut self, col: usize, width: f32) {
        self.set_column_widths(col, &[width]);
    }
    pub fn set_column_widths(&mut self, start: usize, widths: &[f32]) {
        if start > self.grid.col_count() || widths.len() > self.grid.col_count() - start {
            return;
        }
        let mut changes = Vec::new();
        for (offset, &width) in widths.iter().enumerate() {
            let col = start + offset;
            let old = self.grid.col_width(col);
            if old == width {
                continue;
            }
            self.grid.set_col_width(col, width);
            let new = self.grid.col_width(col);
            if old != new {
                changes.push((col, old, new));
            }
        }
        if !changes.is_empty() {
            self.record(EditAction::Widths(changes));
        }
    }
    pub fn filter_state(&self) -> String {
        serde_json::to_string(&self.grid.filters).unwrap()
    }
    pub fn set_filters(&mut self, json: &str) -> bool {
        let Ok(next) = serde_json::from_str::<crate::core::filter::Filters>(json) else {
            return false;
        };
        if next.columns.keys().any(|&col| col >= self.grid.col_count()) {
            return false;
        }
        if let Some(action) = self.grid.replace_filters(next) {
            let after = ViewState {
                scroll: (self.view.scroll.0, 0.),
                ..Default::default()
            };
            self.history
                .record_with_view(action, self.view.clone(), after);
        }
        true
    }
    pub fn filter_values(&self, limit: usize, query: &str, col: usize) -> String {
        if col >= self.grid.col_count() {
            return "[]".into();
        }
        let values: std::collections::BTreeSet<_> = self
            .matching_rows(limit, query, Some(col))
            .into_iter()
            .map(|r| self.grid.resolved(r as usize, col).to_string())
            .collect();
        serde_json::to_string(&values).unwrap()
    }
    pub fn visible_rows(&self, limit: usize, query: &str) -> Vec<u32> {
        self.matching_rows(limit, query, None)
    }
    /// Success: [height, width, computed cells]. Invalid input: [0,0,1,row offset,column].
    /// A malformed TSV returns [] and an out-of-bounds paste returns [0,0,0].
    pub fn paste_range(
        &mut self,
        rows: &[u32],
        col: usize,
        max_width: usize,
        selected_height: usize,
        selected_width: usize,
        text: &str,
    ) -> Vec<u32> {
        use crate::features::clipboard::{parse_bounded, OUT_OF_BOUNDS};
        let data = match parse_bounded(
            text,
            rows.len(),
            max_width.min(self.grid.col_count().saturating_sub(col)),
        ) {
            Ok(data) => data,
            Err(OUT_OF_BOUNDS) => return vec![0, 0, 0],
            Err(_) => return vec![],
        };
        let single = data.len() == 1 && data[0].len() == 1;
        let height = if single { selected_height } else { data.len() };
        let width = if single {
            selected_width
        } else {
            data.iter().map(Vec::len).max().unwrap_or(0)
        };
        if single
            && crate::features::clipboard::check_fill(height.saturating_mul(width), &data[0][0])
                .is_err()
        {
            return vec![];
        }
        if height > rows.len() || width > max_width.min(self.grid.col_count().saturating_sub(col)) {
            return vec![0, 0, 0];
        }
        let mut pending = Vec::new();
        let mut skipped = 0;
        let sales = self.grid.col_count() >= 20;
        // Snapshot each parsed value once. A callback can return different options on its next call.
        for (r, &index) in rows.iter().take(height).enumerate() {
            let row = index as usize;
            let fields = &data[if single { 0 } else { r }];
            let count = if single { width } else { fields.len() };
            for i in 0..count {
                let c = col + i;
                let text = &fields[if single { 0 } else { i }];
                let error = || vec![0, 0, 1, r as u32, c as u32];
                let Some(value) = self.grid.validated_value(row, c, text) else {
                    return error();
                };
                if self.computed(row, c) {
                    skipped += 1;
                    continue;
                }
                if sales && c == 3 && !self.custom_type(row, c) {
                    if col + count > 8 {
                        continue;
                    }
                    let Some(latest) = self.grid.validated_value(row, 8, text) else {
                        return error();
                    };
                    pending.push((row, 8, latest));
                } else {
                    pending.push((row, c, value));
                }
            }
        }
        let mut changes = Vec::new();
        let mut dirty = Vec::new();
        for (row, c, value) in pending {
            if let Some(change) = self.grid.apply_validated(row, c, value) {
                changes.push(change);
                if (8..20).contains(&c) && dirty.last() != Some(&row) {
                    dirty.push(row);
                }
            }
        }
        for row in dirty {
            self.summarize(row, &mut changes);
        }
        if !changes.is_empty() {
            self.record(EditAction::SetMultipleCells { cells: changes });
        }
        vec![height as u32, width as u32, skipped]
    }
    pub fn undo(&mut self) -> bool {
        let count = self.grid.row_count();
        let changed = self.history.undo(&mut self.grid, &mut self.viewport);
        // A layout reset drops prior sorts. Restore deleted records in natural order.
        if self.grid.row_count() > count && self.grid.sort_column.is_none() {
            self.grid.reorder(&self.original_positions());
        }
        changed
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

type Changes = Vec<(usize, usize, CellValue, CellValue)>;
impl Playground {
    fn matching_rows(&self, limit: usize, query: &str, except: Option<usize>) -> Vec<u32> {
        let matches_query = crate::core::filter::contains_ignore_case(query);
        (0..self.grid.row_count())
            .filter(|&r| {
                self.grid
                    .row_id(r)
                    .is_some_and(|id| id < limit || id >= self.grid.initial_rows)
                    && self.grid.filters.matches(&self.grid, r, except)
                    && (query.is_empty()
                        || self
                            .grid
                            .get_cell(r, 0)
                            .is_some_and(|cell| matches_query(&cell.value.text())))
            })
            .map(|r| r as u32)
            .collect()
    }
    fn original_positions(&self) -> Vec<usize> {
        // Deleted IDs can return via undo. Keep their slot in the unsorted order.
        let mut positions = vec![None; self.natural_order.len()];
        for r in 0..self.grid.row_count() {
            positions[self.grid.row_id(r).unwrap()] = Some(r);
        }
        self.natural_order
            .iter()
            .filter_map(|&id| positions[id])
            .collect()
    }
    fn record(&mut self, action: EditAction) {
        self.history
            .record_with_view(action, self.view.clone(), self.view.clone());
    }
    fn change_sort(&mut self, apply: impl FnOnce(&mut Grid)) {
        let before = SortState::capture(&self.grid);
        apply(&mut self.grid);
        if let Some(action) = before.change(&self.grid) {
            let after = ViewState {
                scroll: (self.view.scroll.0, 0.),
                ..Default::default()
            };
            self.history
                .record_with_view(action, self.view.clone(), after);
        }
    }
    fn custom_type(&self, row: usize, col: usize) -> bool {
        self.grid
            .cell_settings(row, col)
            .is_some_and(|s| s.data_type.is_some())
    }
    fn computed(&self, row: usize, col: usize) -> bool {
        (col == 5 || (self.grid.col_count() >= 20 && col == 4)) && !self.custom_type(row, col)
    }
    fn update(&mut self, row: usize, col: usize, text: &str, changes: &mut Changes) -> bool {
        let sales = self.grid.col_count() >= 20;
        if self.computed(row, col) {
            return false;
        }
        if !self.grid.can_edit(row, col) {
            return false;
        }
        let c = if sales && col == 3 && !self.custom_type(row, col) {
            8
        } else {
            col
        };
        let Some(value) = self.grid.validated_value(row, c, text) else {
            return false;
        };
        if let Some(change) = self.grid.apply_validated(row, c, value) {
            changes.push(change);
        }
        true
    }
    fn sales_summary(number: impl Fn(usize) -> Option<f64>) -> [(usize, Option<f64>); 3] {
        let current = number(8);
        let rate = match (current, number(9)) {
            (Some(a), Some(b)) if b != 0.0 => Some(((a / b - 1.) * 1000.).round() / 10.),
            _ => None,
        };
        let sum = (8..20).filter_map(number).sum::<f64>();
        [(3, current), (4, rate), (5, Some(sum))]
    }
    fn summarize(&mut self, row: usize, changes: &mut Changes) {
        if self.grid.col_count() < 20 {
            return;
        }
        let summary = Self::sales_summary(|col| match self.grid.get_value(row, col) {
            CellValue::Number(v) => Some(v),
            _ => None,
        });
        for (col, value) in summary {
            if self.custom_type(row, col) {
                continue;
            }
            let text = value
                .filter(|v| v.is_finite())
                .map(|v| v.to_string())
                .unwrap_or_default();
            // Computed values still refresh when user input is locked.
            let Some(value) = self.grid.parse_value(row, col, &text) else {
                continue;
            };
            if let Some(change) = self.grid.apply_validated(row, col, value) {
                changes.push(change);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn row_batches_preserve_identity_and_history() {
        let mut p = Playground::new(4, 2);
        p.load(0, r#"[["D"],["C"],["A"],["B"]]"#).unwrap();
        assert!(p.insert_rows(1, 2));
        assert_eq!(p.visible_rows(2, ""), [0, 1, 2, 3]);
        assert!(p.edit(1, 0, "Z"));
        assert!(p.configure_cell(1, 1, r#"{"readonly":true}"#));
        assert!(p.delete_selected_rows(&[0, 1, 2, 3], true));
        assert_eq!(p.row_count(), 4);
        assert_eq!(p.pending_row_ids(), [0, 1]);
        assert!(p.undo());
        assert_eq!(p.row_count(), 6);
        assert_eq!(p.value(1, 0), "Z");
        assert!(!p.can_edit(1, 1));
        assert!(p.pending_row_ids().is_empty());
        assert!(p.redo());
        p.sort(0, true);
        assert!(p.is_row_pending(3));
        assert!(p.cancel_row_deletion(&[3]));
        assert_eq!(p.pending_row_ids(), [1]);
        assert!(p.delete_selected_rows(&[2], false));
        assert!(p.pending_row_ids().is_empty());
        p.reset_order();
        assert!(p.undo());
        assert_eq!(p.id(1), Some(1));
        assert!(p.is_row_pending(1));
        assert!(p.redo());
        assert!(p.set_sort_keys(&[]));
        assert_eq!(p.value(1, 0), "A");
    }
    #[test]
    fn row_insert_undo_and_empty_table() {
        let mut p = Playground::new(2, 2);
        assert!(p.insert_rows(0, 2));
        assert!(p.undo());
        assert_eq!(p.row_count(), 2);
        assert!(p.redo());
        assert!(p.is_added_row(1));
        assert!(!p.delete_selected_rows(&[0, 99], true));
        assert_eq!(p.row_count(), 4);
        assert!(p.delete_selected_rows(&[0, 1, 2, 3], false));
        assert_eq!(p.row_count(), 0);
        assert!(p.insert_rows(0, 1));
        assert!(p.delete_selected_rows(&[0], true));
        assert_eq!(p.row_count(), 0);
        assert!(p.undo() && p.undo() && p.undo());
        assert_eq!(p.row_count(), 4);
        assert_eq!(p.id(0), Some(2));
    }
    #[test]
    fn paste_uses_view_order_and_one_undo_per_operation() {
        let mut data = Playground::new(3, 6);
        assert_eq!(data.paste_range(&[2, 0], 0, 2, 2, 2, "A\tB\r\nC\tD")[2], 0);
        assert_eq!(data.value(2, 0), "A");
        assert_eq!(data.value(0, 1), "D");
        assert_eq!(data.paste_range(&[2, 0], 0, 2, 2, 2, "X")[2], 0);
        assert_eq!(data.value(0, 0), "X");
        assert_eq!(data.value(2, 1), "X");
        assert_eq!(data.value(1, 1), "");
        assert!(data.undo());
        assert_eq!(data.value(0, 1), "D");
        assert_eq!(data.value(2, 0), "A");
        assert_eq!(
            data.paste_range(&[0], 3, 3, 1, 3, "bad\t10\t12"),
            [0, 0, 1, 0, 3]
        );
        assert_eq!(data.value(0, 4), "");
        assert!(data.can_redo());
    }
    #[test]
    fn explicit_month_wins_over_alias() {
        let mut data = Playground::new(1, 20);
        data.edit(0, 3, "5");
        data.paste_range(&[0], 3, 6, 1, 1, "10\t0\t0\tA\tB\t20");
        assert_eq!(data.value(0, 3), "20");
        assert!(data.undo());
        assert_eq!(data.value(0, 8), "5");
        assert_eq!(data.value(0, 3), "5");
    }
    #[test]
    fn summaries_follow_history() {
        let mut data = Playground::new(2, 20);
        assert_eq!(data.paste_range(&[0], 8, 12, 1, 1, "120\t100"), [1, 2, 0]);
        assert_eq!(data.value(0, 4), "20");
        assert_eq!(data.value(0, 5), "220");
        assert!(data.edit(0, 3, "50"));
        assert_eq!(data.value(0, 8), "50");
        assert!(data.undo());
        assert_eq!(data.value(0, 5), "220");
        assert!(data.redo());
        assert_eq!(data.value(0, 4), "-50");
        assert!(data.edit(0, 9, "0"));
        assert_eq!(data.value(0, 4), "");
        assert_eq!(data.paste_range(&[0], 8, 12, 1, 1, "1\n2"), [0, 0, 0]);
        assert_eq!(data.value(0, 8), "50");
    }
    #[test]
    fn filters_compose_with_history_and_sort() {
        let mut data = Playground::new(4, 4);
        data.load(
            0,
            r#"[["A","IT","",1],["B","IT","",2],["C","HR","",3],["D","HR","",4]]"#,
        )
        .unwrap();
        let all = r#"{"enabled":true,"columns":{}}"#;
        assert!(data.set_filters(r#"{"enabled":true,"columns":{"1":{"values":["IT"]}}}"#));
        data.capture_view(1., 2., &[0, 1, 1, 2]);
        assert!(data.set_filters(
            r#"{"enabled":true,"columns":{"1":{"values":["IT"]},"3":{"between":[2,3]}}}"#
        ));
        assert_eq!(data.visible_rows(4, ""), [1]);
        assert_eq!(data.filter_values(4, "", 1), r#"["HR","IT"]"#);
        assert_eq!(data.history_view(false), [1., 2., 0., 1., 1., 2.]);
        data.sort(3, false);
        assert_eq!(data.visible_rows(4, "b"), [2]);
        assert!(data.set_filters(all));
        assert_eq!(data.visible_rows(4, "").len(), 4);
        assert!(data.undo());
        assert_eq!(data.visible_rows(4, ""), [2]);
        assert!(data.undo());
        assert!(data.undo());
        assert_eq!(data.visible_rows(4, ""), [0, 1]);
        assert!(data.redo());
        assert_eq!(data.visible_rows(4, ""), [1]);
        assert!(data.edit(1, 1, "HR"));
        assert!(data.visible_rows(4, "").is_empty());
        assert!(data.undo());
        assert_eq!(data.visible_rows(4, ""), [1]);
        assert!(data.set_filters(r#"{"enabled":true,"columns":{"0":{"contains":"a"}}}"#));
        assert_eq!(data.visible_rows(4, ""), [0]);
    }
    #[test]
    fn applying_sort_levels_is_atomic() {
        let mut data = Playground::new(3, 4);
        data.load(0, r#"[["B","","",8],["A","","",3],["A","","",9]]"#)
            .unwrap();
        assert!(data.set_sort_keys(&[1, -4]));
        assert_eq!(data.id(0), Some(2));
        assert_eq!(data.id(1), Some(1));
        for bad in [vec![1, -1], vec![0], vec![5], vec![i32::MIN]] {
            assert!(!data.set_sort_keys(&bad));
            assert_eq!(data.sort_keys(), [1, -4]);
        }
        assert!(data.undo());
        assert_eq!(data.id(0), Some(0));
        assert!(!data.can_undo());
        assert!(data.redo());
        assert!(data.set_sort_keys(&[]));
        assert_eq!(data.id(0), Some(0));
        assert!(data.undo());
        assert_eq!(data.sort_keys(), [1, -4]);
    }
    #[test]
    fn sorts_widths_and_edits_share_history() {
        let mut data = Playground::new(3, 4);
        data.load(0, r#"[["B","x"],["A","y"],["A","a"]]"#).unwrap();
        data.capture_view(15., 80., &[1, 0, 2, 1]);
        data.edit(0, 1, "z");
        data.sort(0, true);
        assert_eq!(data.id(0), Some(1));
        data.toggle_multi_column_sort(1);
        assert_eq!(data.id(0), Some(2));
        assert_eq!(data.sort_keys(), [1, 2]);
        let old = data.column_widths()[1];
        data.set_column_width(1, 245.);
        data.set_column_width(1, 245.);
        assert!(data.undo());
        assert_eq!(data.column_widths()[1], old);
        assert!(data.undo());
        assert_eq!(data.sort_keys(), [1]);
        assert_eq!(data.id(0), Some(1));
        assert_eq!(data.history_view(false), [15., 80., 1., 0., 2., 1.]);
        assert!(data.undo());
        assert!(data.sort_keys().is_empty());
        assert_eq!(data.value(0, 1), "z");
        assert!(data.undo());
        assert_eq!(data.value(0, 1), "x");
        for _ in 0..4 {
            assert!(data.redo());
        }
        assert_eq!(data.column_widths()[1], 245.);
        assert_eq!(data.id(0), Some(2));
        assert!(data.undo());
        data.sort(1, false);
        assert!(!data.can_redo());
    }
    #[test]
    fn new_rows_use_typed_defaults_as_baseline() {
        let mut p = Playground::new(3, 8);
        p.load(0, r#"[["existing"]]"#).unwrap();
        assert!(p.configure_column(0, r#"{"default_value":"new"}"#));
        assert!(p.configure_column(
            1,
            r#"{"data_type":"boolean","default_value":false,"readonly":true}"#
        ));
        assert!(p.configure_column(
            2,
            r#"{"data_type":"enum","choices":["A","B"],"default_value":"B"}"#
        ));
        assert!(!p.configure_column(2, r#"{"default_value":"C"}"#));
        assert!(p.configure_column(3, r#"{"default_value":0}"#));
        assert!(!p.configure_column(3, r#"{"default_value":"bad"}"#));
        assert!(p.configure_column(6, r#"{"data_type":"date","default_value":"2028/02/29"}"#));
        assert!(p.configure_column(7, r#"{"data_type":"multiline","default_value":"a\nb"}"#));
        assert!(p.insert_rows(0, 2));
        assert_eq!(p.get_modified_cell_count(), 0);
        for row in 0..2 {
            assert_eq!(p.value(row, 0), "new");
            assert_eq!(p.value(row, 1), "false");
            assert!(!p.can_edit(row, 1));
            assert_eq!(p.value(row, 2), "B");
            assert_eq!(p.value(row, 3), "0");
            assert_eq!(p.value(row, 6), "2028-02-29");
            assert_eq!(p.value(row, 7), "a\nb");
        }
        assert_eq!(p.value(2, 0), "existing");
        assert!(p.edit(1, 0, "other"));
        assert_eq!(p.get_original_cell_value(1, 0), "new");
        assert!(p.undo());
        assert!(p.undo());
        assert!(p.configure_column(0, r#"{"default_value":null}"#));
        assert!(p.redo());
        assert_eq!(p.value(1, 0), "new");
        assert!(p.insert_rows(0, 1));
        assert_eq!(p.value(0, 0), "");
    }
    #[test]
    fn numeric_block_respects_types_and_bounds() {
        let mut p = Playground::new(3, 6);
        p.load_at(1, 1, r#"[["left"]]"#).unwrap();
        assert!(p.load_numbers(1, 3, 2, &[1., 2., 3., 4.]));
        assert_eq!(p.value(1, 1), "left");
        assert_eq!(p.value(2, 4), "4");
        assert!(!p.load_numbers(1, 3, 2, &[9., 8., 7., f64::NAN]));
        assert!(!p.load_numbers(1, 3, 0, &[1.]));
        assert!(!p.load_numbers(2, 3, 2, &[1., 2., 3., 4.]));
        assert!(!p.load_numbers(1, 3, 2, &[1.]));
        assert!(!p.load_numbers(1, 5, 2, &[1., 2.]));
        assert_eq!(p.value(1, 3), "1");
        assert!(p.configure_cell(2, 4, r#"{"data_type":"text"}"#));
        assert!(!p.load_numbers(1, 3, 2, &[9., 8., 7., 6.]));
        assert_eq!(p.value(1, 3), "1");
        assert!(p.edit(1, 3, "10"));
        assert!(p.load_numbers(1, 3, 1, &[20.]));
        assert!(!p.is_cell_modified(1, 3));
        assert_eq!(p.get_original_cell_value(1, 3), "20");
    }
    #[test]
    fn new_row_sales() {
        let mut p = Playground::new(1, 20);
        assert!(p.configure_column(8, r#"{"default_value":120}"#));
        assert!(p.configure_column(9, r#"{"default_value":100}"#));
        assert!(p.insert_rows(1, 1));
        assert_eq!(p.value(1, 3), "120");
        assert_eq!(p.value(1, 4), "20");
        assert_eq!(p.value(1, 5), "220");
        assert_eq!(p.get_modified_cell_count(), 0);
    }
    #[test]
    fn multiline_height_and_clipboard() {
        let mut p = Playground::new(3, 3);
        assert!(p.configure_column(0, r#"{"data_type":"multiline"}"#));
        assert!(p.edit(0, 0, "one\r\ntwo\r"));
        assert_eq!(p.value(0, 0), "one\ntwo\n");
        assert_eq!(p.grid.row_height(0), 65.);
        assert_eq!(p.grid.row_y_position(1), 65.);
        assert!(p.configure_cell(0, 1, r#"{"data_type":"multiline","value":"1\n2\n3\n4"}"#));
        assert_eq!(p.grid.row_height(0), 85.);
        p.grid.set_max_row_height(48.);
        assert_eq!(p.grid.row_height(0), 48.);
        let text = p.copy_range(&[0], 0, 1);
        assert_eq!(p.paste_range(&[1, 2], 0, 1, 1, 1, &text)[0], 1);
        assert_eq!(p.value(1, 0), p.value(0, 0));
        assert_eq!(p.grid.total_height(), 121.);
        assert!(p.undo());
        assert_eq!(p.grid.total_height(), 98.);
        assert!(p.undo());
        assert!(p.undo());
        assert_eq!(p.grid.total_height(), 75.);
        assert!(p.redo());
        assert_eq!(p.grid.total_height(), 98.);
        p.grid.set_col_width(0, 0.);
        assert_eq!(p.grid.row_height(0), 25.);
    }
    #[test]
    fn changes_follow_initial_values() {
        let mut data = Playground::new(2, 4);
        data.load(0, r#"[["A","IT","Trial",120],["B","IT","Trial",30]]"#)
            .unwrap();
        assert_eq!(data.get_modified_cell_count(), 0);
        data.sort(3, true);
        assert!(data.edit(0, 3, "45"));
        assert!(data.edit(0, 3, "52"));
        data.reset_order();
        assert_eq!(data.get_original_cell_value(1, 3), "30");
        assert!(data.delete_selected_rows(&[1], false));
        assert_eq!(data.get_modified_cell_count(), 0);
        assert!(data.undo());
        assert_eq!(data.get_original_cell_value(1, 3), "30");
        assert!(data.edit(1, 3, "30"));
        assert!(!data.is_cell_modified(1, 3));
        assert!(data.undo());
        assert!(data.is_cell_modified(1, 3));
        assert!(data.redo());
        assert_eq!(data.get_modified_cells_json(), "[]");
        assert!(data.insert_rows(0, 1));
        data.paste_range(&[0, 1], 0, 1, 2, 1, "X");
        assert_eq!(data.get_original_cell_value(0, 0), "");
        assert_eq!(data.get_original_cell_value(1, 0), "A");
        assert_eq!(data.get_modified_cell_count(), 2);
        assert!(data.undo());
        assert_eq!(data.get_modified_cell_count(), 0);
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

#[cfg(test)]
mod typed_tests {
    use super::*;
    #[test]
    fn cell_overrides_and_readonly() {
        let mut p = Playground::new(3, 3);
        assert!(p.configure_column(1, r#"{"data_type":"integer","format":{"grouping":true}}"#));
        assert!(p.edit(0, 1, "1234"));
        assert!(p.edit(1, 1, "1000"));
        assert!(p.configure_cell(2, 0, r#"{"data_type":"text","value":"合計"}"#));
        assert!(p.configure_cell(
            2,
            1,
            r#"{"data_type":"formula","value":"=B1+B2","readonly":true}"#
        ));
        assert_eq!(p.display_value(2, 1), "2,234");
        assert!(p.configure_cell(2, 1, r#"{"format":{"currency":"¥"}}"#));
        assert_eq!(p.display_value(2, 1), "¥2234");
        assert!(!p.edit(2, 1, "=1"));
        assert_eq!(p.paste_range(&[1, 2], 1, 1, 2, 1, "7"), [0, 0, 1, 1, 1]);
        assert_eq!(p.value(1, 1), "1000");
        assert!(p.edit(1, 1, "2000"));
        assert_eq!(p.display_value(2, 1), "¥3234");
        assert!(p.undo());
        assert!(p.undo());
        assert_eq!(p.display_value(2, 1), "2,234");
        assert!(p.redo());
        assert!(p.configure_cell(2, 1, r#"{"format":null}"#));
        assert!(!p.configure_cell(2, 1, r#"{"data_type":null}"#));
        assert_eq!(p.cell_type(2, 1), "formula");
        assert!(p.configure_column(1, r#"{"readonly":true}"#));
        assert!(!p.edit(0, 1, "33"));
        assert!(p.configure_cell(0, 1, r#"{"readonly":false}"#));
        assert!(p.edit(0, 1, "33"));
        assert!(!p.edit(1, 1, "33"));
        p.grid.readonly = true;
        assert!(!p.edit(0, 1, "100"));
    }
    #[test]
    fn cell_settings_follow_rows_and_columns() {
        let mut p = Playground::new(2, 2);
        assert!(p.edit(0, 0, "Z"));
        assert!(p.edit(1, 0, "A"));
        assert!(p.configure_cell(
            0,
            1,
            r#"{"data_type":"date","format":{"date":"YYYY/MM/DD"},"value":"2028-02-29"}"#
        ));
        p.sort(0, true);
        assert_eq!(p.display_value(1, 1), "2028/02/29");
        assert_eq!(p.cell_type(0, 1), "text");
        assert!(!p.edit(1, 1, "2026/02/29"));
        p.grid.insert_column(0);
        let rows = p.grid.delete_rows(&[1]);
        p.grid.restore_rows(&rows);
        assert_eq!(p.cell_type(1, 2), "date");
        assert_eq!(p.copy_range(&[1], 2, 1), "2028/02/29");
        assert!(p.configure_cell(1, 2, r#"{"data_type":null,"format":null}"#));
        assert!(!p.has_cell_settings(1, 2));
    }
    #[test]
    fn atomic_paste_and_recalculation() {
        let mut p = Playground::new(2, 12);
        for (col, opts) in [
            (8, r#"{"data_type":"integer"}"#),
            (9, r#"{"data_type":"decimal","scale":2}"#),
            (
                10,
                r#"{"data_type":"formula","format":{"currency":"¥","decimals":2,"grouping":true}}"#,
            ),
        ] {
            assert!(p.configure_column(col, opts));
        }
        let rows = &[1, 0];
        assert_eq!(
            p.paste_range(rows, 8, 4, 1, 1, "2\t750.25\t=@I*@J\n3\t4\t=J1/(I1-1)"),
            [2, 3, 0]
        );
        assert_eq!(p.display_value(1, 10), "¥1,500.50");
        assert_eq!(p.display_value(0, 10), "¥2.00");
        assert!(p.edit(1, 8, "4"));
        assert_eq!(p.display_value(1, 10), "¥3,001.00");
        assert!(p.undo());
        let before = p.copy_range(rows, 0, 12);
        for (col, h, w, text) in [
            (8, 1, 1, "7\t9\n4\t1.234"),
            (8, 2, 2, "1.1"),
            (7, 2, 2, "bad"),
            (8, 1, 1, "1\t2\t=K1"),
            (8, 1, 1, "1\t2\t=(@I+"),
            (3, 1, 1, "1\tbad"),
            (3, 1, 1, "bad\t2\t3\tA\tB\t5"),
        ] {
            assert_eq!(p.paste_range(rows, col, 12 - col, h, w, text).len(), 5);
            assert_eq!(p.copy_range(rows, 0, 12), before);
            assert!(p.can_redo());
        }
        assert!(p.redo());
        assert_eq!(p.value(1, 8), "4");
        assert!(p.undo());
        assert!(p.undo());
        assert!(!p.can_undo());
    }
    #[test]
    fn date_formats_round_trip() {
        let mut p = Playground::new(2, 1);
        assert!(p.configure_column(0, r#"{"data_type":"date"}"#));
        assert!(p.edit(0, 0, "2024-02-29"));
        for (pattern, text) in [
            ("YYYY/MM/DD", "2024/02/29"),
            ("YYYY.MM.DD", "2024.02.29"),
            ("YYYYMMDD", "20240229"),
            ("YYYY-MM-DD", "2024-02-29"),
        ] {
            assert!(p.configure_column(0, &format!(r#"{{"format":{{"date":"{pattern}"}}}}"#)));
            assert_eq!(p.display_value(0, 0), text);
            assert_eq!(p.copy_range(&[0], 0, 1), text);
            assert!(p.edit(1, 0, ""));
            p.paste_range(&[1], 0, 1, 1, 1, text);
            assert_eq!(p.value(1, 0), "2024-02-29");
        }
        for invalid in ["2025/02/29", "2026/10.12", "20261301", "2026.02.30"] {
            assert!(!p.edit(0, 0, invalid));
        }
        assert!(!p.configure_column(0, r#"{"format":{"date":"bad"}}"#));
    }
    #[test]
    fn strict_types() {
        let mut p = Playground::new(1, 1);
        for (kind, good, bad) in [
            ("integer", "9223372036854775807", "9223372036854775808"),
            ("decimal", "-1.25", "1.251"),
            ("date", "2024-02-29", "2025-02-29"),
            ("time", "23:59", "24:00"),
            ("datetime", "2026-01-01T00:00", "2026-04-31T10:00"),
            ("enum", "yes", "other"),
            ("boolean", "1", "yes"),
            ("number", "-2.51", "NaN"),
            ("formula", "=2*(1+3)", "=A1"),
        ] {
            assert!(
                p.configure_column(0, &format!(r#"{{"data_type":"{kind}","choices":["yes"]}}"#))
            );
            assert!(p.grid.validated_value(0, 0, good).is_some(), "{kind}");
            assert!(p.grid.validated_value(0, 0, bad).is_none(), "{kind}");
            assert!(p.grid.validated_value(0, 0, "").is_some());
        }
    }
}
