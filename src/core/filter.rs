use super::{CellValue, Grid};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Rule {
    Values(BTreeSet<String>),
    Contains(String),
    StartsWith(String),
    EndsWith(String),
    NonEmpty,
    Equal(f64),
    Above(f64),
    Below(f64),
    AtLeast(f64),
    AtMost(f64),
    Between([f64; 2]),
}

// ASCII comparisons avoid allocating lowercase copies. Unicode case mappings
// may change length, so keep the original lowercase semantics for that path.
pub(crate) fn contains_ignore_case(query: &str) -> impl Fn(&str) -> bool + '_ {
    // Bound the work per starting position for long pasted queries.
    let short_ascii = query.len() <= 32 && query.is_ascii();
    let lower = std::cell::OnceCell::new();
    move |value| {
        if query.is_empty() {
            return true;
        }
        if short_ascii && value.is_ascii() {
            return value
                .as_bytes()
                .windows(query.len())
                .any(|s| s.eq_ignore_ascii_case(query.as_bytes()));
        }
        value
            .to_lowercase()
            .contains(lower.get_or_init(|| query.to_lowercase()))
    }
}

impl Rule {
    fn matches(&self, cell: &CellValue) -> bool {
        let number = || match cell {
            CellValue::Number(n) => Some(*n),
            CellValue::Integer(n) => Some(*n as f64),
            _ => cell.text().parse::<f64>().ok(),
        };
        match self {
            Self::Values(set) => set.contains(cell.text().as_ref()),
            Self::NonEmpty => !cell.text().is_empty(),
            Self::Contains(s) => contains_ignore_case(s)(&cell.text()),
            Self::StartsWith(s) => cell.text().to_lowercase().starts_with(&s.to_lowercase()),
            Self::EndsWith(s) => cell.text().to_lowercase().ends_with(&s.to_lowercase()),
            Self::Equal(x) => number() == Some(*x),
            Self::Above(x) => number().is_some_and(|n| n > *x),
            Self::Below(x) => number().is_some_and(|n| n < *x),
            Self::AtLeast(x) => number().is_some_and(|n| n >= *x),
            Self::AtMost(x) => number().is_some_and(|n| n <= *x),
            Self::Between([low, high]) => number().is_some_and(|n| (*low..=*high).contains(&n)),
        }
    }
    pub fn bytes(&self) -> usize {
        match self {
            Self::Values(set) => set
                .iter()
                .map(|v| v.capacity() + std::mem::size_of::<String>() * 2)
                .sum(),
            Self::Contains(s) | Self::StartsWith(s) | Self::EndsWith(s) => s.capacity(),
            _ => 0,
        }
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Filters {
    pub enabled: bool,
    pub columns: BTreeMap<usize, Rule>,
}
impl Filters {
    pub fn bytes(&self) -> usize {
        self.columns
            .values()
            .map(|r| r.bytes() + std::mem::size_of::<Rule>() * 2)
            .sum()
    }
    pub fn matches(&self, grid: &Grid, row: usize, except: Option<usize>) -> bool {
        !self.enabled
            || self
                .columns
                .iter()
                .all(|(&col, rule)| Some(col) == except || rule.matches(&grid.resolved(row, col)))
    }
}

impl Grid {
    pub fn replace_filters(&mut self, next: Filters) -> Option<crate::EditAction> {
        if self.filters == next {
            return None;
        }
        let previous = std::mem::replace(&mut self.filters, next.clone());
        Some(crate::EditAction::Filter(Box::new((previous, next))))
    }
}

#[cfg(test)]
#[test]
fn case_matching_preserves_unicode_and_empty_queries() {
    for value in ["Nova Labs", "LAB", "東京都", "İstanbul", "Kelvin", ""] {
        for query in ["lab", "LABS", "", "京", "i", "k", "longer than the value"] {
            assert_eq!(
                contains_ignore_case(query)(value),
                value.to_lowercase().contains(&query.to_lowercase())
            );
        }
    }
}
