// Arithmetic only. Bounded nesting and numeric references, never executable code.
use rust_decimal::Decimal;
pub fn evaluate(
    text: &str,
    current_row: usize,
    validate_only: bool,
    lookup: impl Fn(usize, usize) -> Option<Decimal>,
) -> Option<Decimal> {
    if text.len() > 2048 {
        return None;
    }
    let mut parser = Parser {
        rest: text.strip_prefix('=')?,
        lookup,
        current_row,
        validate_only,
    };
    let result = parser.expr(0, 0)?;
    parser.rest.trim().is_empty().then_some(result)
}
struct Parser<'a, F> {
    rest: &'a str,
    lookup: F,
    current_row: usize,
    validate_only: bool,
}
impl<F: Fn(usize, usize) -> Option<Decimal>> Parser<'_, F> {
    fn expr(&mut self, min: u8, depth: u8) -> Option<Decimal> {
        if depth > 32 {
            return None;
        }
        self.rest = self.rest.trim_start();
        let mut value = match self.rest.as_bytes().first()? {
            b'(' => {
                self.rest = &self.rest[1..];
                let n = self.expr(0, depth + 1)?;
                self.rest = self.rest.trim_start().strip_prefix(')')?;
                n
            }
            b'-' => {
                self.rest = &self.rest[1..];
                -self.expr(3, depth + 1)?
            }
            b if b.is_ascii_alphabetic() || *b == b'@' => {
                let local = *b == b'@';
                if local {
                    self.rest = &self.rest[1..];
                }
                let mut col = 0usize;
                while let Some(c) = self.rest.bytes().next().filter(u8::is_ascii_alphabetic) {
                    col = col
                        .checked_mul(26)?
                        .checked_add((c.to_ascii_uppercase() - b'A' + 1) as usize)?;
                    self.rest = &self.rest[1..];
                }
                let len = self.rest.bytes().take_while(u8::is_ascii_digit).count();
                let row = if local && len == 0 {
                    self.current_row
                } else if local {
                    return None;
                } else {
                    self.rest[..len].parse::<usize>().ok()?.checked_sub(1)?
                };
                self.rest = &self.rest[len..];
                (self.lookup)(row, col.checked_sub(1)?)?
            }
            _ => {
                let len = self
                    .rest
                    .bytes()
                    .take_while(|c| c.is_ascii_digit() || *c == b'.')
                    .count();
                let n = Decimal::from_str_exact(&self.rest[..len]).ok()?;
                self.rest = &self.rest[len..];
                n
            }
        };
        loop {
            self.rest = self.rest.trim_start();
            let Some(op) = self.rest.bytes().next() else {
                break;
            };
            let prec = match op {
                b'+' | b'-' => 1,
                b'*' | b'/' => 2,
                _ => break,
            };
            if prec < min {
                break;
            }
            self.rest = &self.rest[1..];
            let rhs = self.expr(prec + 1, depth + 1)?;
            // Validation checks syntax and reference types before the pasted operands exist.
            if self.validate_only {
                continue;
            }
            value = match op {
                b'+' => value.checked_add(rhs),
                b'-' => value.checked_sub(rhs),
                b'*' => value.checked_mul(rhs),
                _ => value.checked_div(rhs),
            }?;
        }
        Some(value)
    }
}
