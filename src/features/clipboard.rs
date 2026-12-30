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

// Parse before writing anything. Borrow ordinary fields, allocating only for escaped quotes.
pub fn parse_tsv(text: &str) -> Result<Vec<Vec<Cow<'_, str>>>, &'static str> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut rest = text;
    loop {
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
) -> impl Iterator<Item = (usize, usize, &'a str)> + Clone {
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
