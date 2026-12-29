//! Operations on visible rows. Indices can be sparse after filtering.
use super::clipboard::write_field;
use crate::{CellValue, Grid};

impl Grid {
    pub fn copy_range(&self, rows: &[u32], col: usize, width: usize) -> String {
        let mut text = String::new();
        for (i, &r) in rows.iter().enumerate() {
            if i > 0 {
                text.push_str("\r\n");
            }
            for c in col..col.saturating_add(width).min(self.col_count()) {
                if c > col {
                    text.push('\t');
                }
                write_field(&mut text, &self.get_value_string(r as usize, c));
            }
        }
        text
    }

    /// Nonempty count, numeric count, sum, average.
    pub fn range_stats(&self, rows: &[u32], col: usize, width: usize) -> Vec<f64> {
        let (mut count, mut numbers, mut sum) = (0., 0., 0.);
        for &r in rows {
            for c in col..col.saturating_add(width).min(self.col_count()) {
                if let Some(cell) = self.get_cell(r as usize, c) {
                    match &cell.value {
                        CellValue::Empty => continue,
                        CellValue::Number(n) => {
                            sum += n;
                            numbers += 1.;
                        }
                        _ => {}
                    }
                    count += 1.;
                }
            }
        }
        vec![
            count,
            numbers,
            sum,
            if numbers > 0. { sum / numbers } else { 0. },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filtered_range_uses_view_order() {
        let mut grid = Grid::new(3, 2);
        grid.set_value(0, 0, CellValue::Number(3.));
        grid.set_value(1, 0, CellValue::Number(100.));
        grid.set_value(2, 0, CellValue::Number(5.));
        grid.set_value(2, 1, CellValue::Text("x".into()));
        assert_eq!(grid.range_stats(&[2, 0], 0, 2), vec![3., 2., 8., 4.]);
        assert_eq!(grid.copy_range(&[2, 0], 0, 2), "5\tx\r\n3\t\"\"");
    }
}
