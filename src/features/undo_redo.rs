use crate::core::filter::{Filters, Rule};
use crate::core::{grid::DeletedRow, Cell, CellBorders, CellValue, ColumnConfig, Grid, Viewport};
use std::collections::VecDeque;
use std::mem::size_of;

#[derive(Clone, Debug)]
pub struct CellStyle {
    pub bg_color: Option<u32>,
    pub fg_color: Option<u32>,
    pub font_bold: bool,
    pub font_italic: bool,
}

// History always stores stable row IDs, never display positions.
pub type Change = (usize, usize, CellValue, CellValue);
/// Row IDs keep the exact tie order without copying cell data.
#[derive(PartialEq)]
pub struct SortState {
    ids: Vec<usize>,
    primary: Option<usize>,
    ascending: bool,
    keys: Vec<(usize, bool)>,
}
impl SortState {
    pub fn capture(grid: &Grid) -> Self {
        Self {
            ids: (0..grid.row_count())
                .map(|r| grid.row_id(r).unwrap())
                .collect(),
            primary: grid.sort_column,
            ascending: grid.sort_ascending,
            keys: grid.sort_columns.clone(),
        }
    }
    fn restore(&self, grid: &mut Grid) {
        let positions: std::collections::HashMap<_, _> = (0..grid.row_count())
            .map(|i| (grid.row_id(i).unwrap(), i))
            .collect();
        let Some(order) = self
            .ids
            .iter()
            .map(|id| positions.get(id).copied())
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        if grid.reorder(&order) {
            grid.sort_column = self.primary;
            grid.sort_ascending = self.ascending;
            grid.sort_columns.clone_from(&self.keys);
        }
    }
    pub fn change(self, grid: &Grid) -> Option<EditAction> {
        let after = Self::capture(grid);
        (self != after).then(|| EditAction::Sort(Box::new((self, after))))
    }
}

#[derive(Clone, Default)]
pub struct ViewState {
    pub scroll: (f32, f32),
    pub anchor: Option<(usize, usize)>,
    // Canvas uses an arbitrary selection. The playground only needs two corners.
    pub cells: Vec<(usize, usize)>,
}

pub enum EditAction {
    Batch(Vec<EditAction>),
    InsertRows {
        index: usize,
        first: usize,
        count: usize,
    },
    RowMarks {
        ids: Vec<usize>,
        pending: bool,
    },
    ColumnReadonly {
        col: usize,
        readonly: bool,
    },
    ConfigureCell {
        id: usize,
        col: usize,
        cells: Box<(Cell, Cell)>,
    },
    Filter(Box<(Filters, Filters)>),
    Sort(Box<(SortState, SortState)>),
    Widths(Vec<(usize, f32, f32)>),
    Viewed(Box<(EditAction, ViewState, ViewState)>),
    SetMultipleCells {
        cells: Vec<Change>,
    },
    InsertRow {
        index: usize,
        id: usize,
    },
    DeleteRows {
        rows: Vec<DeletedRow>,
    },
    InsertColumn {
        index: usize,
    },
    DeleteColumn {
        index: usize,
        filter: Option<Rule>,
        config: Box<ColumnConfig>,
        width: f32,
        cells: Vec<(usize, Cell)>,
        borders: Vec<(usize, CellBorders)>,
    },
    SetStyle {
        row: usize,
        col: usize,
        old_style: CellStyle,
        new_style: CellStyle,
    },
}

fn payload(value: &CellValue) -> usize {
    match value {
        CellValue::Text(s)
        | CellValue::Date(s)
        | CellValue::Time(s)
        | CellValue::DateTime(s)
        | CellValue::Enum(s)
        | CellValue::Formula(s) => s.capacity(),
        _ => 0,
    }
}

fn allocated<T>(items: &Vec<T>) -> usize {
    items.capacity() * size_of::<T>()
}

fn cell_payload(cell: &Cell) -> usize {
    payload(&cell.value)
        + cell
            .original
            .as_deref()
            .map_or(0, |v| size_of::<CellValue>() + payload(v))
        + cell.settings.as_ref().map_or(0, |s| s.bytes())
}
impl EditAction {
    #[cfg(feature = "playground")]
    fn is_layout(&self) -> bool {
        match self {
            Self::Viewed(entry) => entry.0.is_layout(),
            Self::Filter(_) | Self::Sort(_) | Self::Widths(_) => true,
            _ => false,
        }
    }
    fn bytes(&self) -> usize {
        size_of::<Self>()
            + match self {
                Self::Viewed(entry) => {
                    entry.0.bytes()
                        + 2 * size_of::<ViewState>()
                        + allocated(&entry.1.cells)
                        + allocated(&entry.2.cells)
                }
                Self::Filter(pair) => 2 * size_of::<Filters>() + pair.0.bytes() + pair.1.bytes(),
                Self::Sort(states) => {
                    2 * size_of::<SortState>()
                        + allocated(&states.0.ids)
                        + allocated(&states.1.ids)
                        + allocated(&states.0.keys)
                        + allocated(&states.1.keys)
                }
                Self::ConfigureCell { cells, .. } => {
                    2 * size_of::<Cell>() + cell_payload(&cells.0) + cell_payload(&cells.1)
                }
                Self::Batch(actions) => actions.iter().map(Self::bytes).sum(),
                Self::RowMarks { ids, .. } => allocated(ids),
                Self::Widths(widths) => allocated(widths),
                Self::SetMultipleCells { cells } => {
                    allocated(cells)
                        + cells
                            .iter()
                            .map(|(_, _, a, b)| payload(a) + payload(b))
                            .sum::<usize>()
                }
                Self::DeleteRows { rows } => {
                    allocated(rows)
                        + rows
                            .iter()
                            .map(|r| {
                                allocated(&r.cells)
                                    + allocated(&r.borders)
                                    + r.cells.iter().map(|(_, c)| cell_payload(c)).sum::<usize>()
                            })
                            .sum::<usize>()
                }
                Self::DeleteColumn {
                    cells,
                    borders,
                    config,
                    filter,
                    ..
                } => {
                    filter.as_ref().map_or(0, Rule::bytes)
                        + allocated(cells)
                        + allocated(borders)
                        + std::mem::size_of::<ColumnConfig>()
                        + config.choices.capacity() * std::mem::size_of::<String>()
                        + config.choices.iter().map(String::capacity).sum::<usize>()
                        + config.format.currency.capacity()
                        + config.display_name.capacity()
                        + config.internal_name.capacity()
                        + config.validation_message.capacity()
                        + config
                            .validation_pattern
                            .as_ref()
                            .map_or(0, String::capacity)
                        + cells.iter().map(|(_, c)| cell_payload(c)).sum::<usize>()
                }
                _ => 0,
            }
    }

    fn apply(&self, grid: &mut Grid, undo: bool) {
        match self {
            Self::Viewed(entry) => entry.0.apply(grid, undo),
            Self::ColumnReadonly { col, readonly } => {
                grid.set_column_editable(*col, *readonly == undo)
            }
            Self::Filter(pair) => grid.filters = if undo { &pair.0 } else { &pair.1 }.clone(),
            Self::Sort(states) => if undo { &states.0 } else { &states.1 }.restore(grid),
            Self::ConfigureCell { id, col, cells } => {
                let snapshot = if undo { &cells.0 } else { &cells.1 };
                let cell = grid.cell_by_id(*id, *col);
                cell.settings.clone_from(&snapshot.settings);
                cell.edit_value(snapshot.value.clone());
            }
            Self::Widths(widths) => {
                for &(i, before, after) in widths {
                    grid.set_col_width(i, if undo { before } else { after });
                }
            }
            Self::SetMultipleCells { cells } => {
                for (id, col, old, new) in cells {
                    grid.cell_by_id(*id, *col)
                        .edit_value(if undo { old } else { new }.clone());
                }
            }
            Self::SetStyle {
                row,
                col,
                old_style,
                new_style,
            } => {
                let s = if undo { old_style } else { new_style };
                let c = grid.cell_by_id(*row, *col);
                c.bg_color = s.bg_color;
                c.fg_color = s.fg_color;
                c.font_bold = s.font_bold;
                c.font_italic = s.font_italic;
            }
            Self::Batch(actions) => {
                if undo {
                    for action in actions.iter().rev() {
                        action.apply(grid, true);
                    }
                } else {
                    for action in actions {
                        action.apply(grid, false);
                    }
                }
            }
            Self::RowMarks { ids, pending } => grid.set_pending(ids, *pending != undo),
            Self::InsertRows {
                index,
                first,
                count,
            } => {
                if undo {
                    grid.delete_ids((*first..*first + *count).collect());
                } else {
                    grid.insert_ids(*index, *first, *count);
                }
            }
            Self::InsertRow { index, id } => {
                if undo {
                    grid.delete_ids([*id].into());
                } else {
                    grid.insert_row_with_id(*index, *id);
                }
            }
            Self::DeleteRows { rows } => {
                if undo {
                    grid.restore_rows(rows);
                } else {
                    grid.delete_ids(rows.iter().map(|r| r.id).collect());
                }
            }
            Self::InsertColumn { index } => {
                if undo {
                    grid.delete_column(*index)
                } else {
                    grid.insert_column(*index)
                }
            }
            Self::DeleteColumn {
                index,
                filter,
                config,
                width,
                cells,
                borders,
            } => {
                if undo {
                    grid.insert_column(*index);
                    if let Some(rule) = filter {
                        grid.filters.columns.insert(*index, rule.clone());
                    }
                    grid.set_column_config(*index, (**config).clone());
                    grid.set_col_width(*index, *width);
                    grid.restore_column_cells(*index, cells);
                    grid.restore_column_borders(*index, borders);
                } else {
                    grid.delete_column(*index)
                }
            }
        }
    }
}

const HISTORY_LIMIT: usize = 100;
const BYTE_LIMIT: usize = 64 * 1024 * 1024;

#[derive(Default)]
pub struct UndoRedoState {
    undo_stack: VecDeque<(EditAction, usize)>,
    redo_stack: Vec<(EditAction, usize)>,
    bytes: usize,
}
impl UndoRedoState {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn record_with_view(&mut self, action: EditAction, before: ViewState, after: ViewState) {
        self.record_action(EditAction::Viewed(Box::new((action, before, after))));
    }
    fn next(&self, redo: bool) -> Option<&EditAction> {
        if redo {
            self.redo_stack.last()
        } else {
            self.undo_stack.back()
        }
        .map(|entry| &entry.0)
    }
    pub fn next_view(&self, redo: bool) -> Option<&ViewState> {
        match self.next(redo)? {
            EditAction::Viewed(entry) => Some(if redo { &entry.2 } else { &entry.1 }),
            _ => None,
        }
    }
    #[cfg(feature = "playground")]
    pub fn next_is_layout(&self, redo: bool) -> bool {
        self.next(redo).is_some_and(EditAction::is_layout)
    }
    #[cfg(feature = "playground")]
    pub fn reset_layout(&mut self) {
        self.clear_redo_history();
        self.undo_stack.retain(|(a, _)| !a.is_layout());
        self.bytes = self.undo_stack.iter().map(|e| e.1).sum();
    }
    pub fn record_action(&mut self, action: EditAction) {
        self.record_with_limit(action, BYTE_LIMIT);
    }

    fn record_with_limit(&mut self, action: EditAction, limit: usize) {
        self.clear_redo_history();
        let bytes = action.bytes();
        // An unrecordable edit is a history boundary. Earlier positions may be invalid.
        if bytes > limit {
            self.clear_undo_history();
            return;
        }
        while self.undo_stack.len() >= HISTORY_LIMIT || self.bytes > limit - bytes {
            self.bytes -= self.undo_stack.pop_front().unwrap().1;
        }
        self.bytes += bytes;
        self.undo_stack.push_back((action, bytes));
    }
    pub fn undo(&mut self, grid: &mut Grid, viewport: &mut Viewport) -> bool {
        let Some(entry) = self.undo_stack.pop_back() else {
            return false;
        };
        entry.0.apply(grid, true);
        self.redo_stack.push(entry);
        viewport.update_visible_range(grid);
        true
    }
    pub fn redo(&mut self, grid: &mut Grid, viewport: &mut Viewport) -> bool {
        let Some(entry) = self.redo_stack.pop() else {
            return false;
        };
        entry.0.apply(grid, false);
        self.undo_stack.push_back(entry);
        viewport.update_visible_range(grid);
        true
    }
    pub fn clear_undo_history(&mut self) {
        self.bytes -= self.undo_stack.drain(..).map(|e| e.1).sum::<usize>();
    }
    pub fn clear_redo_history(&mut self) {
        self.bytes -= self.redo_stack.drain(..).map(|e| e.1).sum::<usize>();
    }
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
    pub fn get_undo_count(&self) -> usize {
        self.undo_stack.len()
    }
    pub fn get_redo_count(&self) -> usize {
        self.redo_stack.len()
    }
    pub fn bytes(&self) -> usize {
        self.bytes
    }
    pub fn shrink_to_fit(&mut self) {
        self.undo_stack.shrink_to_fit();
        self.redo_stack.shrink_to_fit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::DataType;
    use crate::features::clipboard::paste_entries;

    fn values(g: &Grid) -> String {
        (0..g.row_count())
            .map(|r| g.get_value_string(r, 0))
            .collect()
    }
    fn sample() -> (Grid, UndoRedoState, Viewport) {
        let mut g = Grid::new(5, 2);
        for (r, v) in ["A", "B", "C", "D", "E"].iter().enumerate() {
            g.set_value(r, 0, CellValue::Text(v.to_string()));
        }
        (g, UndoRedoState::new(), Viewport::new(640., 480.))
    }

    #[test]
    fn delete_duplicates_and_restore_metadata() {
        let (mut g, mut h, mut v) = sample();
        g.set_row_height(3, 51.);
        g.set_cell_borders_at(1, 0, CellBorders::default());
        g.filters.enabled = true;
        g.filters.columns.insert(
            0,
            Rule::Values("ABCE".chars().map(|v| v.to_string()).collect()),
        );
        let rows = g.delete_rows(&[3, 1, 99, 1]);
        assert_eq!(rows.len(), 2);
        h.record_action(EditAction::DeleteRows { rows });
        assert_eq!(values(&g), "ACE");
        assert_eq!(g.visible_row_count(), 3);
        for _ in 0..2 {
            assert!(h.undo(&mut g, &mut v));
            assert_eq!(values(&g), "ABCDE");
            assert!(g.get_cell_borders(1, 0).is_some());
            assert_eq!(g.row_height(3), 51.);
            assert!(g.is_row_filtered(3));
            assert!(h.redo(&mut g, &mut v));
            assert_eq!(values(&g), "ACE");
        }
    }

    #[test]
    fn deleting_all_preserves_one_row() {
        let (mut g, mut h, mut v) = sample();
        let rows = g.delete_rows(&[0, 1, 2, 3, 4]);
        assert_eq!(values(&g), "A");
        assert!(g.delete_rows(&[0]).is_empty());
        h.record_action(EditAction::DeleteRows { rows });
        h.undo(&mut g, &mut v);
        assert_eq!(values(&g), "ABCDE");
    }

    #[test]
    fn edit_survives_sort_filter_and_redo() {
        let (mut g, mut h, mut v) = sample();
        let change = g.edit(0, 0, "Z").unwrap();
        h.record_action(EditAction::SetMultipleCells {
            cells: vec![change],
        });
        g.filters.enabled = true;
        g.filters.columns.insert(
            0,
            Rule::Values("ABCDE".chars().map(|v| v.to_string()).collect()),
        );
        g.sort_by_column(0, true);
        assert_eq!(values(&g), "BCDEZ");
        assert!(g.is_row_filtered(4));
        h.undo(&mut g, &mut v);
        assert_eq!(values(&g), "BCDEA");
        g.add_sort_column(0, false);
        h.redo(&mut g, &mut v);
        assert_eq!(values(&g), "EDCBZ");
        assert!(!g.reorder(&[1, 1, 2, 3, 4]));
        assert_eq!(values(&g), "EDCBZ");
    }

    #[test]
    fn insert_sort_undo_redo() {
        let (mut g, mut h, mut v) = sample();
        let id = g.insert_row(1);
        h.record_action(EditAction::InsertRow { index: 1, id });
        h.record_action(EditAction::SetMultipleCells {
            cells: vec![g.edit(1, 0, "Z").unwrap()],
        });
        g.sort_by_column(0, true);
        for _ in 0..2 {
            assert!(h.undo(&mut g, &mut v));
        }
        assert_eq!(values(&g), "ABCDE");
        for _ in 0..2 {
            assert!(h.redo(&mut g, &mut v));
        }
        assert_eq!(values(&g), "AZBCDE");
    }

    #[test]
    fn individual_edits_respect_types_validation_and_permissions() {
        let (mut g, mut h, mut v) = sample();
        g.set_column_editable(1, false);
        g.set_column_validation(0, "^[0-9]+$".into(), String::new());
        let data = crate::features::clipboard::parse_tsv("00123\tblocked\r\nbad\tX\n99").unwrap();
        let cells = paste_entries(&data, 3, 0, 5, 2)
            .filter_map(|(r, c, t)| g.edit(r, c, t))
            .collect();
        h.record_action(EditAction::SetMultipleCells { cells });
        assert_eq!(values(&g), "ABC00123E");
        assert_eq!(g.get_value(3, 1), CellValue::Empty);
        h.undo(&mut g, &mut v);
        assert_eq!(values(&g), "ABCDE");
        g.clear_column_validation(0);
        g.column_configs[0].data_type = DataType::Number;
        assert!(g.edit(0, 0, "NaN").is_none());
        assert!(g.edit(0, 0, "42").is_some());
        assert_eq!(g.get_value(0, 0), CellValue::Number(42.));
        g.get_cell_mut(0, 0).unwrap().editable = false;
        assert!(g.edit(0, 0, "").is_none());
        g.readonly = true;
        assert!(g.edit(1, 0, "1").is_none());
    }

    #[test]
    fn history_evicts_oldest_and_releases_redo() {
        let (mut g, mut h, mut v) = sample();
        for i in 0..120 {
            h.record_action(EditAction::SetMultipleCells {
                cells: vec![g.edit(0, 0, &i.to_string()).unwrap()],
            });
        }
        assert_eq!(h.get_undo_count(), 100);
        while h.undo(&mut g, &mut v) {}
        assert_eq!(g.get_value_string(0, 0), "19");
        h.clear_redo_history();
        assert_eq!(h.bytes(), 0);
    }

    #[test]
    fn large_sparse_delete() {
        let mut g = Grid::sparse(100_000, 10);
        for i in (0..100_000).step_by(10) {
            g.set_value(i, 0, CellValue::Number(i as f64));
        }
        let rows = g.delete_rows(&(0..100_000).step_by(2).collect::<Vec<_>>());
        assert_eq!(g.row_count(), 50_000);
        g.restore_rows(&rows);
        assert_eq!(g.get_value(99990, 0), CellValue::Number(99990.));
    }

    #[test]
    fn byte_limit_evicts_and_invalidates_oversized_edits() {
        let (mut g, mut h, mut v) = sample();
        let action = || EditAction::SetMultipleCells {
            cells: vec![(0, 0, CellValue::Empty, CellValue::Text("abc".into()))],
        };
        let limit = action().bytes();
        h.record_with_limit(action(), limit);
        h.record_with_limit(action(), limit);
        assert_eq!(h.get_undo_count(), 1);
        assert_eq!(h.bytes(), limit);
        h.undo(&mut g, &mut v);
        assert_eq!(h.bytes(), limit);
        h.record_with_limit(action(), limit - 1);
        assert!(!h.can_undo() && !h.can_redo());
        assert_eq!(h.bytes(), 0);
    }

    #[test]
    fn restore_column_after_sort() {
        let (mut g, mut h, mut v) = sample();
        g.set_column_editable(0, false);
        g.set_col_width(0, 177.);
        g.set_cell_borders_at(0, 0, CellBorders::default());
        h.record_action(EditAction::DeleteColumn {
            filter: None,
            index: 0,
            config: g.column_configs[0].clone().into(),
            width: g.col_width(0),
            cells: g.get_column_cells(0),
            borders: g.column_borders(0),
        });
        g.delete_column(0);
        assert!(g.reorder(&[4, 3, 2, 1, 0]));
        h.undo(&mut g, &mut v);
        assert_eq!(values(&g), "EDCBA");
        assert_eq!(g.col_width(0), 177.);
        assert!(!g.is_column_editable(0));
        assert!(g.get_cell_borders(4, 0).is_some());
        h.redo(&mut g, &mut v);
        assert_eq!(g.col_count(), 1);
        assert!(g.is_column_editable(0));
    }
}
