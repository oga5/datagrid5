use super::grid::Grid;

/// Viewport manages the visible area of the grid for virtual scrolling
#[derive(Debug, Clone)]
pub struct Viewport {
    /// Canvas width in pixels
    pub canvas_width: f32,

    /// Canvas height in pixels
    pub canvas_height: f32,

    /// Horizontal scroll offset in pixels
    pub scroll_x: f32,

    /// Vertical scroll offset in pixels
    pub scroll_y: f32,

    /// First visible row index
    pub first_visible_row: usize,

    /// Last visible row index
    pub last_visible_row: usize,

    /// First visible column index
    pub first_visible_col: usize,

    /// Last visible column index
    pub last_visible_col: usize,
}

// A coordinate on a row boundary belongs to the next row.
fn row_index(offsets: &[f32], y: f32) -> usize {
    offsets[1..].partition_point(|&bottom| bottom <= y)
}

impl Viewport {
    /// Create a new viewport
    pub fn new(canvas_width: f32, canvas_height: f32) -> Self {
        Self {
            canvas_width,
            canvas_height,
            scroll_x: 0.0,
            scroll_y: 0.0,
            first_visible_row: 0,
            last_visible_row: 0,
            first_visible_col: 0,
            last_visible_col: 0,
        }
    }

    /// Update viewport dimensions
    pub fn resize(&mut self, width: f32, height: f32) {
        self.canvas_width = width;
        self.canvas_height = height;
    }

    /// Set scroll position
    pub fn set_scroll(&mut self, x: f32, y: f32, grid: &Grid) {
        // Calculate the actual viewport area (excluding headers)
        let header_offset_x = if grid.show_headers {
            grid.row_header_width
        } else {
            0.0
        };
        let header_offset_y = if grid.show_headers {
            grid.col_header_height
        } else {
            0.0
        };

        let viewport_width = self.canvas_width - header_offset_x;
        let viewport_height = self.canvas_height - header_offset_y;

        let max_scroll_x = (grid.total_width() - viewport_width).max(0.0);
        let max_scroll_y = (grid.total_height() - viewport_height).max(0.0);

        self.scroll_x = x.max(0.0).min(max_scroll_x);
        self.scroll_y = y.max(0.0).min(max_scroll_y);
    }

    /// Scroll by delta
    pub fn scroll_by(&mut self, dx: f32, dy: f32, grid: &Grid) {
        self.set_scroll(self.scroll_x + dx, self.scroll_y + dy, grid);
    }

    /// Update visible range based on current scroll position
    pub fn update_visible_range(&mut self, grid: &Grid) {
        // Offsets include the bottom edge of the final row. Keep a row
        // starting exactly at the lower viewport edge for the renderers.
        let offsets = grid.offsets();
        let last = grid.row_count().saturating_sub(1);
        self.first_visible_row = row_index(offsets, self.scroll_y).min(last);
        self.last_visible_row = row_index(offsets, self.scroll_y + self.canvas_height).min(last);

        // Calculate visible column range
        let mut x = 0.0;
        let mut found_first_col = false;
        self.first_visible_col = 0;
        self.last_visible_col = grid.col_count().saturating_sub(1);

        for col in 0..grid.col_count() {
            let col_width = grid.col_width(col);

            if !found_first_col && x + col_width > self.scroll_x {
                self.first_visible_col = col;
                found_first_col = true;
            }

            if x > self.scroll_x + self.canvas_width {
                self.last_visible_col = col.saturating_sub(1);
                break;
            }

            x += col_width;
        }
    }

    /// Get visible row count
    pub fn visible_row_count(&self) -> usize {
        if self.last_visible_row >= self.first_visible_row {
            self.last_visible_row - self.first_visible_row + 1
        } else {
            0
        }
    }

    /// Get visible column count
    #[allow(dead_code)]
    pub fn visible_col_count(&self) -> usize {
        if self.last_visible_col >= self.first_visible_col {
            self.last_visible_col - self.first_visible_col + 1
        } else {
            0
        }
    }

    /// Return the first pinned row and top of the lower pane in canvas pixels.
    pub fn bottom_boundary(&self, grid: &Grid) -> (usize, f32) {
        let mut start = grid.row_count();
        let mut top = self.canvas_height;
        if grid.frozen_bottom_rows > 0 {
            let header = if grid.show_headers {
                grid.col_header_height
            } else {
                0.
            };
            let limit = header + grid.frozen_row_bounds().1;
            let end = grid
                .row_count()
                .saturating_sub(grid.frozen_bottom_rows)
                .max(grid.frozen_rows);
            while start > end && top - grid.row_height(start - 1) >= limit {
                start -= 1;
                top -= grid.row_height(start);
            }
        }
        (start, top)
    }

    /// Both renderers use the same clipped panes, even for nonuniform row heights.
    pub fn render_panes(&self, grid: &Grid, mut draw: impl FnMut(&Viewport, f32, f32)) {
        let (start, top) = self.bottom_boundary(grid);
        if start == grid.row_count() {
            draw(self, 0., self.canvas_height);
            return;
        }
        let mut pane = self.clone();
        if start == 0 {
            pane.first_visible_row = grid.row_count();
        }
        pane.last_visible_row = self.last_visible_row.min(start.saturating_sub(1));
        draw(&pane, 0., top);
        pane.first_visible_row = start;
        pane.last_visible_row = grid.row_count() - 1;
        let header = if grid.show_headers {
            grid.col_header_height
        } else {
            0.
        };
        pane.scroll_y = grid.total_height() + header - self.canvas_height;
        draw(&pane, top, self.canvas_height - top);
    }

    pub fn row_canvas_y(&self, row: usize, grid: &Grid) -> f32 {
        if row >= self.bottom_boundary(grid).0 {
            return self.canvas_height
                - (row..grid.row_count())
                    .map(|r| grid.row_height(r))
                    .sum::<f32>();
        }
        let header = if grid.show_headers {
            grid.col_header_height
        } else {
            0.
        };
        header + grid.row_y_position(row)
            - if row < grid.frozen_rows {
                0.
            } else {
                self.scroll_y
            }
    }

    fn row_at(&self, canvas_y: f32, grid: &Grid) -> Option<usize> {
        let header = if grid.show_headers {
            grid.col_header_height
        } else {
            0.
        };
        if canvas_y < header || canvas_y >= self.canvas_height {
            return None;
        }
        let (start, top) = self.bottom_boundary(grid);
        if canvas_y >= top {
            let mut y = top;
            return (start..grid.row_count()).find(|&r| {
                y += grid.row_height(r);
                canvas_y < y
            });
        }
        let offset = canvas_y - header;
        let target = if offset < grid.frozen_row_bounds().1 {
            offset
        } else {
            offset + self.scroll_y
        };
        let row = row_index(grid.offsets(), target);
        (row < start).then_some(row)
    }

    /// Convert canvas coordinates to grid cell position
    pub fn canvas_to_cell(
        &self,
        canvas_x: f32,
        canvas_y: f32,
        grid: &Grid,
    ) -> Option<(usize, usize)> {
        // Subtract header offset if headers are shown
        let header_offset_x = if grid.show_headers {
            grid.row_header_width
        } else {
            0.0
        };
        let offset = canvas_x - header_offset_x;
        let grid_x = offset
            + if offset < grid.frozen_col_bounds().1 {
                0.
            } else {
                self.scroll_x
            };
        let row = self.row_at(canvas_y, grid);

        // Find column
        let mut x = 0.0;
        let mut col = None;
        for c in 0..grid.col_count() {
            let width = grid.col_width(c);
            if grid_x >= x && grid_x < x + width {
                col = Some(c);
                break;
            }
            x += width;
        }

        match (row, col) {
            (Some(r), Some(c)) => Some((r, c)),
            _ => None,
        }
    }

    /// Convert grid cell position to canvas coordinates
    #[allow(dead_code)]
    pub fn cell_to_canvas(&self, row: usize, col: usize, grid: &Grid) -> (f32, f32) {
        let x = (if grid.show_headers {
            grid.row_header_width
        } else {
            0.
        }) + grid.col_x_position(col)
            - if col < grid.frozen_cols {
                0.
            } else {
                self.scroll_x
            };
        let y = self.row_canvas_y(row, grid);
        (x, y)
    }

    /// Check if cell is visible
    #[allow(dead_code)]
    pub fn is_cell_visible(&self, row: usize, col: usize) -> bool {
        row >= self.first_visible_row
            && row <= self.last_visible_row
            && col >= self.first_visible_col
            && col <= self.last_visible_col
    }

    /// Check if click is on column header and return column index
    pub fn canvas_to_column_header(
        &self,
        canvas_x: f32,
        canvas_y: f32,
        grid: &Grid,
    ) -> Option<usize> {
        if !grid.show_headers {
            return None;
        }

        // Check if click is in column header area
        if canvas_y < grid.col_header_height {
            // Find which column was clicked
            let grid_x = canvas_x - grid.row_header_width + self.scroll_x;

            let mut x = 0.0;
            for c in 0..grid.col_count() {
                let width = grid.col_width(c);
                if grid_x >= x && grid_x < x + width {
                    return Some(c);
                }
                x += width;
            }
        }

        None
    }

    /// Check if click is on row header and return row index
    pub fn canvas_to_row_header(&self, canvas_x: f32, canvas_y: f32, grid: &Grid) -> Option<usize> {
        if !grid.show_headers {
            return None;
        }

        // Check if click is in row header area
        if canvas_x < grid.row_header_width {
            return self.row_at(canvas_y, grid);
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bottom_rows_share_render_hit_and_edit_coordinates() {
        let mut grid = Grid::new(100, 4);
        grid.show_headers = true;
        grid.frozen_rows = 1;
        grid.frozen_bottom_rows = 2;
        grid.set_row_height(98, 35.);
        grid.set_row_height(99, 40.);
        let mut v = Viewport::new(400., 300.);
        for scroll in [0., 350., 99999.] {
            v.set_scroll(0., scroll, &grid);
            v.update_visible_range(&grid);
            assert_eq!(v.bottom_boundary(&grid), (98, 225.));
            assert_eq!(v.row_canvas_y(99, &grid), 260.);
            assert_eq!(
                v.canvas_to_cell(grid.row_header_width + 5., 225., &grid),
                Some((98, 0))
            );
            assert_eq!(v.canvas_to_row_header(5., 299., &grid), Some(99));
            assert_eq!(
                v.canvas_to_row_header(5., grid.col_header_height + 1., &grid),
                Some(0)
            );
            let mut regions = Vec::new();
            v.render_panes(&grid, |pane, y, h| {
                regions.push((y, h));
                if y > 0. {
                    assert_eq!(pane.first_visible_row, 98);
                    assert_eq!(
                        grid.row_y_position(98) + grid.col_header_height - pane.scroll_y,
                        y
                    );
                } else {
                    assert!(pane.last_visible_row < 98);
                }
            });
            assert_eq!(regions, [(0., 225.), (225., 75.)]);
        }
        assert_eq!(v.canvas_to_row_header(5., 224., &grid), Some(97));
        grid.frozen_bottom_rows = 0;
        assert_eq!(v.bottom_boundary(&grid), (100, 300.));
    }

    #[test]
    fn cached_offsets_follow_edits_and_exact_boundaries() {
        let mut grid = Grid::new(4, 2);
        grid.show_headers = false;
        let mut v = Viewport::new(80., 25.);
        for (y, first, last) in [(0., 0, 1), (24.5, 0, 1), (25., 1, 2), (75., 3, 3)] {
            v.set_scroll(0., y, &grid);
            v.update_visible_range(&grid);
            assert_eq!((v.first_visible_row, v.last_visible_row), (first, last));
            assert_eq!(v.row_at(0., &grid), Some(first));
        }
        grid.set_row_height(0, 50.);
        assert_eq!(grid.row_y_position(1), 50.);
        assert!(grid.configure_column(1, r#"{"data_type":"multiline"}"#));
        grid.edit(1, 1, "one\ntwo").unwrap();
        assert_eq!(grid.row_y_position(2), 95.);
        grid.set_col_width(1, 0.);
        assert_eq!(grid.row_y_position(2), 75.);
        grid.set_col_width(1, 100.);
        grid.insert_batch(0, 1).unwrap();
        assert_eq!(grid.row_y_position(3), 120.);
        grid.delete_rows(&[0]);
        assert_eq!(grid.row_y_position(2), 95.);
        grid.resize(0, 2);
        v.update_visible_range(&grid);
        assert_eq!(v.row_at(0., &grid), None);
        assert_eq!((v.first_visible_row, v.last_visible_row), (0, 0));
    }

    #[test]
    fn test_viewport_creation() {
        let viewport = Viewport::new(800.0, 600.0);
        assert_eq!(viewport.canvas_width, 800.0);
        assert_eq!(viewport.canvas_height, 600.0);
    }

    #[test]
    fn test_scroll_bounds() {
        let mut viewport = Viewport::new(800.0, 600.0);
        let grid = Grid::new(100, 50);

        // Try to scroll beyond bounds
        viewport.set_scroll(-100.0, -100.0, &grid);
        assert_eq!(viewport.scroll_x, 0.0);
        assert_eq!(viewport.scroll_y, 0.0);
    }
}
