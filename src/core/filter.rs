use super::Grid;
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

impl Rule {
    fn matches(&self, value: &str) -> bool {
        match self {
            Self::Values(set) => set.contains(value),
            Self::NonEmpty => !value.is_empty(),
            Self::Contains(s) => value.to_lowercase().contains(&s.to_lowercase()),
            Self::StartsWith(s) => value.to_lowercase().starts_with(&s.to_lowercase()),
            Self::EndsWith(s) => value.to_lowercase().ends_with(&s.to_lowercase()),
            _ => value.parse::<f64>().is_ok_and(|n| match self {
                Self::Equal(x) => n == *x,
                Self::Above(x) => n > *x,
                Self::Below(x) => n < *x,
                Self::AtLeast(x) => n >= *x,
                Self::AtMost(x) => n <= *x,
                Self::Between([low, high]) => (*low..=*high).contains(&n),
                _ => false,
            }),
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
            || self.columns.iter().all(|(&col, rule)| {
                Some(col) == except || rule.matches(&grid.resolved(row, col).to_string())
            })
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
