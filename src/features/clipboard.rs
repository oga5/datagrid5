/// Iterate only over the part of the TSV that fits inside the grid.
pub fn paste_entries(
    text: &str,
    row: usize,
    col: usize,
    rows: usize,
    cols: usize,
) -> impl Iterator<Item = (usize, usize, &str)> {
    text.lines()
        .take(rows.saturating_sub(row))
        .enumerate()
        .flat_map(move |(r, line)| {
            line.split('\t')
                .take(cols.saturating_sub(col))
                .enumerate()
                .map(move |(c, v)| (row + r, col + c, v))
        })
}
