use wasm_bindgen::prelude::*;

/// Type-safe wrapper for RGBA colors (0xRRGGBBAA format)
#[wasm_bindgen]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color(u32);

impl Color {
    /// Create a new color from RGBA components (0-255)
    pub fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        let value = ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | (a as u32);
        Color(value)
    }

    /// Create a new color from RGB components with full opacity
    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self::from_rgba(r, g, b, 255)
    }

    /// Create a color from u32 value (0xRRGGBBAA)
    pub fn from_u32(value: u32) -> Self {
        Color(value)
    }

    /// Get the raw u32 value
    pub fn as_u32(&self) -> u32 {
        self.0
    }

    /// Extract red component (0-255)
    pub fn red(&self) -> u8 {
        ((self.0 >> 24) & 0xFF) as u8
    }

    /// Extract green component (0-255)
    pub fn green(&self) -> u8 {
        ((self.0 >> 16) & 0xFF) as u8
    }

    /// Extract blue component (0-255)
    pub fn blue(&self) -> u8 {
        ((self.0 >> 8) & 0xFF) as u8
    }

    /// Extract alpha component (0-255)
    pub fn alpha(&self) -> u8 {
        (self.0 & 0xFF) as u8
    }

    /// Convert to CSS rgba() string
    pub fn to_rgba_string(self) -> String {
        let a = self.alpha() as f32 / 255.0;
        format!(
            "rgba({}, {}, {}, {})",
            self.red(),
            self.green(),
            self.blue(),
            a
        )
    }
}

impl From<u32> for Color {
    fn from(value: u32) -> Self {
        Color(value)
    }
}

impl From<Color> for u32 {
    fn from(color: Color) -> Self {
        color.0
    }
}

impl Default for Color {
    fn default() -> Self {
        Color::from_rgba(0, 0, 0, 255) // Black, fully opaque
    }
}

/// Type-safe cell coordinate
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CellCoordinate {
    pub row: usize,
    pub col: usize,
}

impl CellCoordinate {
    /// Create a new cell coordinate
    pub fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }

    /// Convert to tuple
    pub fn to_tuple(self) -> (usize, usize) {
        (self.row, self.col)
    }

    /// Check if this coordinate is within bounds
    pub fn is_within(&self, bounds: &GridBounds) -> bool {
        self.row < bounds.rows && self.col < bounds.cols
    }
}

impl From<(usize, usize)> for CellCoordinate {
    fn from(tuple: (usize, usize)) -> Self {
        Self {
            row: tuple.0,
            col: tuple.1,
        }
    }
}

impl From<CellCoordinate> for (usize, usize) {
    fn from(coord: CellCoordinate) -> Self {
        (coord.row, coord.col)
    }
}

/// Grid bounds for boundary checking
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridBounds {
    pub rows: usize,
    pub cols: usize,
}

impl GridBounds {
    /// Create new grid bounds
    pub fn new(rows: usize, cols: usize) -> Self {
        Self { rows, cols }
    }

    /// Check if a coordinate is within bounds
    pub fn contains(&self, row: usize, col: usize) -> bool {
        row < self.rows && col < self.cols
    }

    /// Check if a CellCoordinate is within bounds
    pub fn contains_coord(&self, coord: &CellCoordinate) -> bool {
        coord.is_within(self)
    }

    /// Get total cell count
    pub fn total_cells(&self) -> usize {
        self.rows * self.cols
    }

    /// Clamp a coordinate to be within bounds
    pub fn clamp(&self, row: usize, col: usize) -> (usize, usize) {
        let clamped_row = row.min(self.rows.saturating_sub(1));
        let clamped_col = col.min(self.cols.saturating_sub(1));
        (clamped_row, clamped_col)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_rgba() {
        let color = Color::from_rgba(255, 128, 64, 200);
        assert_eq!(color.red(), 255);
        assert_eq!(color.green(), 128);
        assert_eq!(color.blue(), 64);
        assert_eq!(color.alpha(), 200);
    }

    #[test]
    fn test_color_u32() {
        let color = Color::from_u32(0xFF8040C8);
        assert_eq!(color.as_u32(), 0xFF8040C8);
        assert_eq!(color.red(), 255);
        assert_eq!(color.green(), 128);
        assert_eq!(color.blue(), 64);
        assert_eq!(color.alpha(), 200);
    }

    #[test]
    fn test_cell_coordinate() {
        let coord = CellCoordinate::new(5, 10);
        assert_eq!(coord.row, 5);
        assert_eq!(coord.col, 10);
        assert_eq!(coord.to_tuple(), (5, 10));
    }

    #[test]
    fn test_grid_bounds() {
        let bounds = GridBounds::new(100, 50);
        assert!(bounds.contains(0, 0));
        assert!(bounds.contains(99, 49));
        assert!(!bounds.contains(100, 0));
        assert!(!bounds.contains(0, 50));

        let coord = CellCoordinate::new(50, 25);
        assert!(bounds.contains_coord(&coord));

        let coord_out = CellCoordinate::new(100, 25);
        assert!(!bounds.contains_coord(&coord_out));
    }

    #[test]
    fn test_bounds_clamp() {
        let bounds = GridBounds::new(10, 20);
        assert_eq!(bounds.clamp(5, 15), (5, 15));
        assert_eq!(bounds.clamp(15, 25), (9, 19));
        assert_eq!(bounds.clamp(0, 0), (0, 0));
    }
}
