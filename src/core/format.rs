use super::{CellValue, Grid};
use rust_decimal::Decimal;
use std::borrow::Cow;

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct DisplayFormat {
    pub date: DateFormat,
    pub currency: String,
    pub grouping: bool,
    pub decimals: Option<u8>,
    pub percent: bool,
}
#[derive(Clone, Copy, Debug, Default, serde::Deserialize)]
pub enum DateFormat {
    #[default]
    #[serde(rename = "YYYY-MM-DD")]
    Iso,
    #[serde(rename = "YYYY/MM/DD")]
    Slash,
    #[serde(rename = "YYYY.MM.DD")]
    Dot,
    #[serde(rename = "YYYYMMDD")]
    Compact,
}

impl DisplayFormat {
    pub fn render(&self, value: &CellValue) -> String {
        if let CellValue::Date(iso) = value {
            return match self.date {
                DateFormat::Iso => iso.clone(),
                DateFormat::Slash => iso.replace('-', "/"),
                DateFormat::Dot => iso.replace('-', "."),
                DateFormat::Compact => iso.replace('-', ""),
            };
        }
        if value.number().is_none() {
            return value.to_string();
        }
        let raw = value.to_string();
        let Ok(mut n) = raw.parse::<Decimal>() else {
            return raw;
        };
        if self.percent {
            let Some(scaled) = n.checked_mul(Decimal::ONE_HUNDRED) else {
                return raw;
            };
            n = scaled;
        }
        let text = match self.decimals {
            Some(d) => {
                let d = d.min(28);
                format!("{:.*}", d as usize, n.round_dp(d.into()))
            }
            None => n.to_string(),
        };
        let digits = text.trim_start_matches('-');
        let len = digits.find('.').unwrap_or(digits.len());
        let mut out = String::new();
        if text.starts_with('-') {
            out.push('-');
        }
        out.push_str(&self.currency);
        for (i, c) in digits.chars().enumerate() {
            if self.grouping && i > 0 && i < len && (len - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(c);
        }
        if self.percent {
            out.push('%');
        }
        out
    }
}
impl Grid {
    pub fn resolved(&self, row: usize, col: usize) -> Cow<'_, CellValue> {
        match self
            .get_cell(row, col)
            .map_or(&CellValue::Empty, |cell| &cell.value)
        {
            CellValue::Formula(s) => Cow::Owned(
                super::formula::evaluate(s, Some(row), |r, c| match self.get_value(r, c) {
                    CellValue::Empty => Some(Decimal::ZERO),
                    CellValue::Decimal(n) => Some(n),
                    CellValue::Integer(n) => Some(n.into()),
                    CellValue::Number(n) => n.to_string().parse().ok(),
                    _ => None,
                })
                .map(CellValue::Decimal)
                .unwrap_or_else(|| CellValue::Text("#ERROR!".into())),
            ),
            value => Cow::Borrowed(value),
        }
    }
    pub fn display_text(&self, row: usize, col: usize) -> String {
        self.column_configs
            .get(col)
            .map(|config| config.format.render(&self.resolved(row, col)))
            .unwrap_or_default()
    }
}

#[derive(serde::Deserialize)]
struct ColumnOptions {
    data_type: Option<super::DataType>,
    choices: Option<Vec<String>>,
    scale: Option<u32>,
    format: Option<DisplayFormat>,
}

impl Grid {
    pub fn configure_column(&mut self, col: usize, json: &str) -> bool {
        let Ok(options) = serde_json::from_str::<ColumnOptions>(json) else {
            return false;
        };
        let Some(config) = self.get_column_config(col) else {
            return false;
        };
        let kind = options.data_type.unwrap_or(config.data_type);
        if options.scale.is_some_and(|s| s > 28) {
            return false;
        }
        if (kind != config.data_type || options.choices.is_some() || options.scale.is_some())
            && (0..self.row_count())
                .any(|r| self.get_cell(r, col).is_some_and(|c| !c.value.is_empty()))
        {
            return false;
        }
        let config = &mut self.column_configs[col];
        if kind != config.data_type || options.choices.is_some() {
            config.choice_provider = None;
        }
        config.data_type = kind;
        if let Some(choices) = options.choices {
            config.choices = choices;
        }
        if let Some(scale) = options.scale {
            config.scale = scale;
        }
        if let Some(format) = options.format {
            config.format = format;
        }
        true
    }
}
