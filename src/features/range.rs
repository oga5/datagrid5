//! Operations on visible rows. Indices can be sparse after filtering.
use super::clipboard::write_field;
use crate::{CellValue, Grid};

impl Grid {
    /// Expand each source lane towards an adjacent destination. Negative steps
    /// fill up or left. The caller applies the result as one paste operation.
    pub fn fill_text(
        &self,
        rows: &[u32],
        col: usize,
        width: usize,
        vertical: bool,
        steps: i32,
    ) -> String {
        let n = steps.unsigned_abs() as usize;
        let max = if vertical {
            self.row_count()
        } else {
            self.col_count()
        };
        if n == 0
            || n > max
            || rows.is_empty()
            || rows.len() > self.row_count()
            || width == 0
            || width > self.col_count().saturating_sub(col)
        {
            return String::new();
        }
        let (lanes, len) = if vertical {
            (width, rows.len())
        } else {
            (rows.len(), width)
        };
        let source = |lane: usize, k: usize| {
            let (r, c) = if vertical { (k, lane) } else { (lane, k) };
            self.get_value(rows[r] as usize, col + c)
        };
        let series: Vec<_> = (0..lanes)
            .map(|lane| {
                if len < 2 {
                    return None;
                }
                let number = |k| source(lane, k).number();
                let a = number(0)?;
                let step = number(1)? - a;
                (2..len)
                    .all(|k| number(k).is_some_and(|v| (v - a - step * k as f64).abs() <= 1e-9))
                    .then_some((a, step))
            })
            .collect();
        let mut text = String::new();
        let (height, cols) = if vertical {
            (n, width)
        } else {
            (rows.len(), n)
        };
        for r in 0..height {
            if r > 0 {
                text.push('\n');
            }
            for c in 0..cols {
                if c > 0 {
                    text.push('\t');
                }
                let (lane, k) = if vertical { (c, r) } else { (r, c) };
                let pos = if steps < 0 {
                    k as i64 - n as i64
                } else {
                    len as i64 + k as i64
                };
                if let Some((a, step)) = series[lane] {
                    text.push_str(&(a + step * pos as f64).to_string());
                } else {
                    write_field(
                        &mut text,
                        &source(lane, pos.rem_euclid(len as i64) as usize).to_string(),
                    );
                }
            }
        }
        text
    }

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
                use std::fmt::Write;
                match self.get_cell(r as usize, c).map(|cell| &cell.value) {
                    Some(
                        v @ (CellValue::Number(_)
                        | CellValue::Integer(_)
                        | CellValue::Decimal(_)
                        | CellValue::Boolean(_)),
                    ) => write!(text, "{v}").unwrap(),
                    Some(v @ CellValue::Date(_)) => {
                        text.push_str(&self.cell_format(r as usize, c).unwrap().render(v))
                    }
                    Some(v) => write_field(&mut text, &v.text()),
                    None => write_field(&mut text, ""),
                }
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
                    if cell.value.is_empty() {
                        continue;
                    }
                    let number = if matches!(cell.value, CellValue::Formula(_)) {
                        self.resolved(r as usize, c).number()
                    } else {
                        cell.value.number()
                    };
                    if let Some(n) = number {
                        sum += n;
                        numbers += 1.;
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
    fn fill_in_both_directions() {
        let mut grid = Grid::new(6, 5);
        grid.set_value(0, 0, CellValue::Number(2.));
        grid.set_value(0, 1, CellValue::Number(4.));
        grid.set_value(1, 0, CellValue::Number(5.));
        assert_eq!(grid.fill_text(&[0], 0, 2, false, 2), "6\t8");
        assert_eq!(grid.fill_text(&[0, 1], 0, 1, true, -2), "-4\n-1");
        assert_eq!(grid.fill_text(&[0], 0, 1, true, 2), "2\n2");
    }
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
