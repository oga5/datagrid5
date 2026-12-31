//! Stable row IDs address cells independently of the display order.
use super::Cell;
use std::collections::HashMap;

type SparseCells = HashMap<(usize, usize), Cell>;

pub(super) enum Storage {
    Sparse(SparseCells),
    Dense {
        stride: usize,
        cells: Vec<Option<Cell>>,
    },
}

impl Storage {
    pub fn dense(rows: usize, cols: usize) -> Self {
        Self::Dense {
            stride: cols,
            cells: vec![None; rows.checked_mul(cols).expect("grid dimensions overflow")],
        }
    }

    pub fn get(&self, id: usize, col: usize) -> Option<&Cell> {
        match self {
            Self::Sparse(map) => map.get(&(id, col)),
            Self::Dense { stride, cells } if col < *stride => {
                cells.get(id * stride + col)?.as_ref()
            }
            _ => None,
        }
    }

    pub fn get_mut(&mut self, id: usize, col: usize) -> Option<&mut Cell> {
        match self {
            Self::Sparse(map) => map.get_mut(&(id, col)),
            Self::Dense { stride, cells } if col < *stride => {
                cells.get_mut(id * *stride + col)?.as_mut()
            }
            _ => None,
        }
    }

    pub fn entry(&mut self, id: usize, col: usize) -> &mut Cell {
        match self {
            Self::Sparse(map) => map.entry((id, col)).or_default(),
            Self::Dense { stride, cells } => {
                assert!(col < *stride);
                cells[id * *stride + col].get_or_insert_default()
            }
        }
    }

    // Structural edits can create gaps in the row IDs or change the stride.
    // Switch once, before changing dimensions. Sorting only changes display order.
    pub fn sparse_mut(&mut self) -> &mut SparseCells {
        if let Self::Dense { stride, cells } = self {
            let width = *stride;
            let map = cells
                .drain(..)
                .enumerate()
                .filter_map(|(i, slot)| slot.map(|cell| ((i / width, i % width), cell)))
                .collect();
            *self = Self::Sparse(map);
        }
        match self {
            Self::Sparse(map) => map,
            _ => unreachable!(),
        }
    }

    pub fn column(&self, col: usize) -> Vec<(usize, Cell)> {
        match self {
            Self::Sparse(map) => map
                .iter()
                .filter(|((_, c), _)| *c == col)
                .map(|(&(id, _), cell)| (id, cell.clone()))
                .collect(),
            Self::Dense { stride, cells } if col < *stride => cells
                .chunks_exact(*stride)
                .enumerate()
                .filter_map(|(id, row)| row[col].clone().map(|v| (id, v)))
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        match self {
            Self::Sparse(map) => map.clear(),
            Self::Dense { cells, .. } => cells.fill(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{CellValue, Grid};

    #[test]
    fn dense_and_sparse_preserve_cells_across_structural_edits() {
        for mut grid in [Grid::new(3, 2), Grid::sparse(3, 2)] {
            for (row, value) in [3, 1, 1].into_iter().enumerate() {
                grid.set_value(row, 0, CellValue::Integer(value));
                grid.set_value(row, 1, CellValue::Text(format!("row {row}")));
            }
            grid.sort_by_column(0, true);
            assert_eq!(grid.get_value_string(0, 1), "row 1");
            assert_eq!(grid.get_value_string(1, 1), "row 2");
            assert!(grid.get_cell(0, 2).is_none());
            grid.get_cell_mut(1, 1).unwrap().editable = false;
            let removed = grid.delete_rows(&[1]);
            assert_eq!(grid.get_value_string(1, 1), "row 0");
            grid.restore_rows(&removed);
            assert!(!grid.get_cell(1, 1).unwrap().editable);
            grid.insert_column(1);
            assert_eq!(grid.get_value_string(1, 2), "row 2");
            grid.delete_column(1);
            assert_eq!(grid.get_value_string(1, 1), "row 2");
        }
    }
}
