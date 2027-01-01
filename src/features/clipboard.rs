use std::borrow::Cow;

pub fn write_field(out: &mut String, value: &str) {
    if value.is_empty() || value.contains(['"', '\n', '\r', '\t']) {
        out.push('"');
        out.push_str(&value.replace('"', "\"\""));
        out.push('"');
    } else {
        out.push_str(value);
    }
}

pub const MAX_FIELDS: usize = 1_200_000;
pub const MAX_BYTES: usize = 32 * 1024 * 1024;
pub fn check_fill(count: usize, value: &str) -> Result<(), &'static str> {
    if count > MAX_FIELDS || count.saturating_mul(value.len()) > MAX_BYTES {
        Err("Paste exceeds size limit")
    } else {
        Ok(())
    }
}

// Parse before writing anything. Borrow ordinary fields, allocating only for escaped quotes.
#[cfg(test)]
pub fn parse_tsv(text: &str) -> Result<Vec<Vec<Cow<'_, str>>>, &'static str> {
    parse_bounded(text, MAX_FIELDS, MAX_FIELDS)
}
pub const OUT_OF_BOUNDS: &str = "Paste exceeds grid bounds";
pub fn parse_bounded(
    text: &str,
    max_rows: usize,
    max_cols: usize,
) -> Result<Vec<Vec<Cow<'_, str>>>, &'static str> {
    check_fill(1, text)?;
    let mut remaining = MAX_FIELDS;
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut rest = text;
    loop {
        if rows.len() >= max_rows || row.len() >= max_cols {
            return Err(OUT_OF_BOUNDS);
        }
        remaining = remaining.checked_sub(1).ok_or("Too many fields")?;
        if let Some(mut field) = rest.strip_prefix('"') {
            let start = field;
            loop {
                let pos = field.find('"').ok_or("Unclosed quoted field")?;
                let tail = &field[pos + 1..];
                if let Some(next) = tail.strip_prefix('"') {
                    field = next;
                    continue;
                }
                let raw = &start[..start.len() - tail.len() - 1];
                row.push(if raw.contains('"') {
                    Cow::Owned(raw.replace("\"\"", "\""))
                } else {
                    Cow::Borrowed(raw)
                });
                rest = tail;
                break;
            }
        } else {
            let end = rest.find(['\r', '\n', '\t']).unwrap_or(rest.len());
            row.push(Cow::Borrowed(&rest[..end]));
            rest = &rest[end..];
        }
        if let Some(next) = rest.strip_prefix('\t') {
            rest = next;
            continue;
        }
        rows.push(std::mem::take(&mut row));
        if rest.is_empty() {
            break;
        }
        rest = rest
            .strip_prefix("\r\n")
            .or_else(|| rest.strip_prefix(['\n', '\r']))
            .ok_or("Invalid quoted field")?;
        if rest.is_empty() {
            break;
        }
    }
    Ok(rows)
}

pub fn paste_entries<'a>(
    data: &'a [Vec<Cow<'_, str>>],
    row: usize,
    col: usize,
    rows: usize,
    cols: usize,
) -> impl Iterator<Item = (usize, usize, &'a str)> {
    data.iter()
        .take(rows.saturating_sub(row))
        .enumerate()
        .flat_map(move |(r, line)| {
            line.iter()
                .take(cols.saturating_sub(col))
                .enumerate()
                .map(move |(c, v)| (row + r, col + c, v.as_ref()))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits() {
        assert_eq!(parse_bounded("a\tb", 1, 1), Err(OUT_OF_BOUNDS));
        assert_eq!(parse_bounded("a\nb", 1, 1), Err(OUT_OF_BOUNDS));
        assert!(parse_tsv(&"\t".repeat(MAX_FIELDS)).is_err());
        assert!(check_fill(MAX_FIELDS, "1234567890").is_ok());
        assert!(check_fill(50000, &"a".repeat(1024)).is_err());
    }
    #[test]
    fn roundtrip() {
        for field in ["", "a\tb", "企業\r\n名", "a\"b", "\""] {
            let mut encoded = String::new();
            write_field(&mut encoded, field);
            assert_eq!(parse_tsv(&encoded).unwrap(), vec![vec![field]]);
        }
        assert_eq!(
            parse_tsv("a\tb\r\nc\t\r\n").unwrap(),
            vec![vec!["a", "b"], vec!["c", ""]]
        );
        assert!(parse_tsv("\"bad\nrow").is_err());
    }
}
