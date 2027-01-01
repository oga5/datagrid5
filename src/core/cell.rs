use chrono::{NaiveDate, NaiveTime};
use rust_decimal::Decimal;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DataType {
    Text,
    Multiline,
    Html,
    Number,
    Integer,
    Decimal,
    Date,
    Time,
    DateTime,
    Boolean,
    Enum,
    Formula,
}
impl DataType {
    pub fn name(self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Text => "text",
            Self::Multiline => "multiline",
            Self::Number => "number",
            Self::Integer => "integer",
            Self::Decimal => "decimal",
            Self::Date => "date",
            Self::Time => "time",
            Self::DateTime => "datetime",
            Self::Boolean => "boolean",
            Self::Enum => "enum",
            Self::Formula => "formula",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum CellValue {
    #[default]
    Empty,
    Text(String),
    Number(f64),
    Integer(i64),
    Decimal(Decimal),
    Boolean(bool),
    Date(String),
    Time(String),
    DateTime(String),
    Enum(String),
    Formula(String),
}

fn date(s: &str) -> Option<String> {
    let date = NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()?;
    (date.to_string() == s && !s.starts_with("0000") && s.len() == 10).then(|| s.to_string())
}
fn time(s: &str) -> Option<String> {
    let fmt = match s.len() {
        5 => "%H:%M",
        8 => "%H:%M:%S",
        _ => return None,
    };
    let t = NaiveTime::parse_from_str(s, fmt).ok()?;
    (t.format(fmt).to_string() == s && !s.ends_with(":60")).then(|| t.to_string())
}
impl CellValue {
    pub fn parse(kind: DataType, s: &str, choices: &[String], scale: u32) -> Option<Self> {
        if s.is_empty() {
            return Some(Self::Empty);
        }
        Some(match kind {
            DataType::Text | DataType::Html => Self::Text(s.into()),
            DataType::Multiline => Self::Text(s.replace("\r\n", "\n").replace('\r', "\n")),
            DataType::Number => Self::Number(s.parse::<f64>().ok().filter(|n| n.is_finite())?),
            DataType::Integer => Self::Integer(s.parse().ok()?),
            DataType::Decimal => {
                let body = s.strip_prefix(['+', '-']).unwrap_or(s);
                if !body.bytes().all(|b| b.is_ascii_digit() || b == b'.')
                    || body.ends_with('.')
                    || body.starts_with('.')
                    || body
                        .split_once('.')
                        .is_some_and(|(_, fraction)| fraction.len() > scale as usize)
                {
                    return None;
                }
                let mut value = Decimal::from_str_exact(s).ok()?;
                value.rescale(scale);
                if value.scale() != scale {
                    return None;
                }
                Self::Decimal(value)
            }
            DataType::Boolean => match s.to_ascii_lowercase().as_str() {
                "true" | "1" => Self::Boolean(true),
                "false" | "0" => Self::Boolean(false),
                _ => return None,
            },
            DataType::Date => {
                // Keep ISO storage for chronological sorting and cross-column paste.
                let iso = match s.as_bytes() {
                    [_, _, _, _, sep @ (b'/' | b'.'), _, _, end, _, _] if sep == end => {
                        date(&s.replace(*sep as char, "-"))?
                    }
                    bytes if bytes.len() == 8 && bytes.iter().all(u8::is_ascii_digit) => {
                        date(&format!("{}-{}-{}", &s[..4], &s[4..6], &s[6..]))?
                    }
                    _ => date(s)?,
                };
                Self::Date(iso)
            }
            DataType::Time => Self::Time(time(s)?),
            DataType::DateTime => {
                let (d, t) = s.split_once(['T', ' '])?;
                Self::DateTime(format!("{}T{}", date(d)?, time(t)?))
            }
            DataType::Enum => Self::Enum(choices.iter().find(|v| v.as_str() == s)?.clone()),
            DataType::Formula => Self::Formula(s.to_string()),
        })
    }
    pub fn text(&self) -> std::borrow::Cow<'_, str> {
        use std::borrow::Cow;
        match self {
            Self::Empty => Cow::Borrowed(""),
            Self::Text(s)
            | Self::Date(s)
            | Self::Time(s)
            | Self::DateTime(s)
            | Self::Enum(s)
            | Self::Formula(s) => Cow::Borrowed(s),
            _ => Cow::Owned(self.to_string()),
        }
    }
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }
    pub fn kind(&self) -> Option<DataType> {
        Some(match self {
            Self::Empty => return None,
            Self::Text(_) => DataType::Text,
            Self::Number(_) => DataType::Number,
            Self::Integer(_) => DataType::Integer,
            Self::Decimal(_) => DataType::Decimal,
            Self::Boolean(_) => DataType::Boolean,
            Self::Date(_) => DataType::Date,
            Self::Time(_) => DataType::Time,
            Self::DateTime(_) => DataType::DateTime,
            Self::Enum(_) => DataType::Enum,
            Self::Formula(_) => DataType::Formula,
        })
    }
    pub fn number(&self) -> Option<f64> {
        use rust_decimal::prelude::ToPrimitive;
        match self {
            Self::Number(n) => Some(*n),
            Self::Integer(n) => Some(*n as f64),
            Self::Decimal(n) => n.to_f64(),
            _ => None,
        }
    }
    pub fn compare(&self, b: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        match (self, b) {
            (Self::Empty, Self::Empty) => Ordering::Equal,
            (Self::Empty, _) => Ordering::Greater,
            (_, Self::Empty) => Ordering::Less,
            (Self::Integer(a), Self::Integer(b)) => a.cmp(b),
            (Self::Decimal(a), Self::Decimal(b)) => a.cmp(b),
            (Self::Text(a), Self::Text(b))
            | (Self::Enum(a), Self::Enum(b))
            | (Self::Date(a), Self::Date(b))
            | (Self::DateTime(a), Self::DateTime(b))
            | (Self::Time(a), Self::Time(b)) => a.cmp(b),
            _ => match (self.number(), b.number()) {
                (Some(x), Some(y)) => x.total_cmp(&y),
                (Some(_), _) => Ordering::Less,
                (_, Some(_)) => Ordering::Greater,
                _ => self.to_string().cmp(&b.to_string()),
            },
        }
    }
}
impl fmt::Display for CellValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => Ok(()),
            Self::Text(s)
            | Self::Date(s)
            | Self::Time(s)
            | Self::DateTime(s)
            | Self::Enum(s)
            | Self::Formula(s) => f.write_str(s),
            Self::Number(n) => write!(f, "{n}"),
            Self::Integer(n) => write!(f, "{n}"),
            Self::Decimal(n) => write!(f, "{n}"),
            Self::Boolean(b) => write!(f, "{b}"),
        }
    }
}

/// Cell border configuration for individual borders
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct CellBorder {
    pub color: u32, // RGBA color as u32
    pub width: f32, // Border width in pixels
}

/// Collection of borders for a cell (stored separately from Cell for memory efficiency)
#[derive(Clone, Debug, Default)]
pub struct CellBorders {
    pub top: Option<CellBorder>,
    pub right: Option<CellBorder>,
    pub bottom: Option<CellBorder>,
    pub left: Option<CellBorder>,
}

/// Represents a single cell in the grid
#[derive(Clone, Debug)]
pub struct Cell {
    pub settings: Option<Box<super::format::CellSettings>>,
    pub value: CellValue,
    pub editable: bool,
    pub(crate) original: Option<Box<CellValue>>,
    pub bg_color: Option<u32>, // RGBA color as u32
    pub fg_color: Option<u32>,
    pub font_bold: bool,
    pub font_italic: bool,
}

impl Cell {
    pub fn is_modified(&self) -> bool {
        self.original.is_some()
    }

    pub fn original_value(&self) -> &CellValue {
        self.original.as_deref().unwrap_or(&self.value)
    }

    pub fn edit_value(&mut self, value: CellValue) {
        if self.value == value {
            return;
        }
        let old = std::mem::replace(&mut self.value, value);
        if self.original.is_none() {
            self.original = Some(Box::new(old));
        } else if self.original.as_deref() == Some(&self.value) {
            self.original = None;
        }
    }

    pub fn display_background(&self) -> Option<u32> {
        if self.is_modified() {
            Some(0xfff1b8ff)
        } else {
            self.bg_color
        }
    }

    pub fn new(value: CellValue) -> Self {
        Self {
            value,
            settings: None,
            editable: true,
            original: None,
            bg_color: None,
            fg_color: None,
            font_bold: false,
            font_italic: false,
        }
    }

    #[allow(dead_code)]
    pub fn with_text(text: impl Into<String>) -> Self {
        Self::new(CellValue::Text(text.into()))
    }

    #[allow(dead_code)]
    pub fn with_number(num: f64) -> Self {
        Self::new(CellValue::Number(num))
    }

    pub fn empty() -> Self {
        Self::new(CellValue::Empty)
    }
}

impl Default for Cell {
    fn default() -> Self {
        Self::empty()
    }
}
