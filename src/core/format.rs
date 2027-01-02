use super::{CellValue, DataType, Grid};
use rust_decimal::Decimal;
use std::borrow::Cow;

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct DisplayFormat {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<bool>,
    pub date: DateFormat,
    pub currency: String,
    pub grouping: bool,
    pub decimals: Option<u8>,
    pub percent: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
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
                super::formula::evaluate(s, row, false, |r, c| match self.get_value(r, c) {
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
        self.cell_format(row, col)
            .map(|format| format.render(&self.resolved(row, col)))
            .unwrap_or_default()
    }
}

#[derive(serde::Deserialize)]
struct ColumnOptions {
    readonly: Option<bool>,
    #[serde(default, deserialize_with = "read_default")]
    default_value: Option<serde_json::Value>,
    editable: Option<bool>,
    data_type: Option<super::DataType>,
    choices: Option<Vec<String>>,
    scale: Option<u32>,
    format: Option<DisplayFormat>,
}

// Missing leaves the current default intact. An explicit null clears it.
fn read_default<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<serde_json::Value>, D::Error> {
    serde::Deserialize::deserialize(d).map(Some)
}

impl Grid {
    fn parse_default(
        &self,
        cfg: &super::ColumnConfig,
        raw: &serde_json::Value,
    ) -> Option<CellValue> {
        let text = match raw {
            serde_json::Value::Null => return Some(CellValue::Empty),
            serde_json::Value::String(s) => s.to_owned(),
            v if v.is_boolean() || v.is_number() => v.to_string(),
            _ => return None,
        };
        if text.is_empty() {
            return Some(CellValue::Empty);
        }
        if !cfg.accepts_pattern(&text) {
            return None;
        }
        if cfg.data_type == DataType::Enum && cfg.choice_provider.is_some() {
            return Some(CellValue::Enum(text));
        }
        let value = CellValue::parse(cfg.data_type, &text, &cfg.choices, cfg.scale)?;
        if let CellValue::Formula(source) = &value {
            super::formula::evaluate(source, 0, true, |r, c| {
                let kind = self.column_configs.get(c)?.data_type;
                (r <= self.row_count()
                    && matches!(
                        kind,
                        DataType::Number | DataType::Integer | DataType::Decimal
                    ))
                .then_some(Decimal::ONE)
            })?;
        }
        Some(value)
    }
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
        let mut config = config.clone();
        if kind != config.data_type || options.choices.is_some() {
            config.choice_provider = None;
        }
        if let Some(editable) = options.readonly.map(|v| !v).or(options.editable) {
            config.editable = editable;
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
        let raw = options
            .default_value
            .unwrap_or_else(|| config.default_value.to_string().into());
        let Some(default) = self.parse_default(&config, &raw) else {
            return false;
        };
        config.default_value = default;
        if kind == DataType::Multiline {
            self.multiline_cols.insert(col);
        }
        self.row_offsets.take();
        self.column_configs[col] = config;
        true
    }
}

/// Only exceptional cells allocate settings. Each absent property follows the column.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CellSettings {
    pub data_type: Option<DataType>,
    pub format: Option<DisplayFormat>,
    pub readonly: Option<bool>,
    pub choices: Option<Vec<String>>,
    pub scale: Option<u32>,
}

impl CellSettings {
    pub fn bytes(&self) -> usize {
        size_of::<Self>()
            + self.format.as_ref().map_or(0, |f| f.currency.capacity())
            + self.choices.as_ref().map_or(0, |v| {
                v.capacity() * size_of::<String>() + v.iter().map(String::capacity).sum::<usize>()
            })
    }
}

impl Grid {
    pub fn cell_settings(&self, row: usize, col: usize) -> Option<&CellSettings> {
        self.get_cell(row, col)?.settings.as_deref()
    }
    pub fn cell_type(&self, row: usize, col: usize) -> Option<DataType> {
        let column = self.column_configs.get(col)?;
        (row < self.row_count()).then(|| {
            self.cell_settings(row, col)
                .and_then(|s| s.data_type)
                .unwrap_or(column.data_type)
        })
    }
    pub fn cell_format(&self, row: usize, col: usize) -> Option<&DisplayFormat> {
        let column = self.column_configs.get(col)?;
        Some(
            self.cell_settings(row, col)
                .and_then(|s| s.format.as_ref())
                .unwrap_or(&column.format),
        )
    }
    // Validate both the replacement value and the settings before touching storage.
    pub fn configure_cell(
        &mut self,
        row: usize,
        col: usize,
        json: &str,
    ) -> Option<crate::EditAction> {
        let id = self.row_id(row)?;
        let column = self.column_configs.get(col)?;
        let mut patch =
            serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(json).ok()?;
        let value = patch.remove("value");
        if let Some(editable) = patch.remove("editable") {
            if patch.contains_key("readonly") {
                return None;
            }
            let readonly = if editable.is_null() {
                editable
            } else {
                (!editable.as_bool()?).into()
            };
            patch.insert("readonly".into(), readonly);
        }
        let before = self.get_cell(row, col).cloned().unwrap_or_default();
        let old = before.settings.as_deref().cloned().unwrap_or_default();
        let mut merged = serde_json::to_value(&old).ok()?;
        merged.as_object_mut()?.extend(patch);
        let settings: CellSettings = serde_json::from_value(merged).ok()?;
        if settings.scale.is_some_and(|n| n > 28) {
            return None;
        }
        let kind = settings.data_type.unwrap_or(column.data_type);
        let mut after = before.clone();
        let reparse = kind != old.data_type.unwrap_or(column.data_type)
            || settings.choices != old.choices
            || settings.scale != old.scale;
        if value.is_some() || reparse {
            let text = match value {
                None => before.value.to_string(),
                Some(serde_json::Value::Null) => String::new(),
                Some(serde_json::Value::String(s)) => s,
                Some(v) if v.is_number() || v.is_boolean() => v.to_string(),
                _ => return None,
            };
            if text != before.value.to_string() && !self.valid_input(row, col, &text) {
                return None;
            }
            after.edit_value(self.parse_with_settings(row, col, &text, Some(&settings))?);
        }
        if kind == DataType::Multiline {
            self.multiline_cols.insert(col);
        }
        self.has_formula_overrides |= settings.data_type == Some(DataType::Formula);
        after.settings = (settings != CellSettings::default()).then(|| Box::new(settings));
        let action = crate::EditAction::ConfigureCell {
            id,
            col,
            cells: Box::new((before, after.clone())),
        };
        self.set_cell(row, col, after);
        Some(action)
    }
}
