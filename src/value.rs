//! The claim value type (Canonical Form 1). Mirrors the
//! values Python's json produces: integers of any size
//! held exactly as their decimal digits, floats as f64,
//! and text as UTF-16 code units, the units the spec's
//! own rules are stated in.

use std::cmp::Ordering;

/// Text as UTF-16 code units. A string carrying an
/// unpaired surrogate is representable here, as it is
/// in Python; `as_str` returns None for such text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Text(Vec<u16>);

impl Text {
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(value: &str) -> Text {
        Text(value.encode_utf16().collect())
    }

    pub fn from_units(units: Vec<u16>) -> Text {
        Text(units)
    }

    pub fn units(&self) -> &[u16] {
        &self.0
    }

    /// The Rust string, when the units form valid text.
    pub fn as_str(&self) -> Option<String> {
        String::from_utf16(&self.0).ok()
    }

    /// Render as Python's json.dumps with ensure_ascii=False.
    pub fn render_json(&self, out: &mut Vec<u16>) {
        out.push(b'"' as u16);
        for &unit in &self.0 {
            match unit {
                0x22 => out.extend_from_slice(&[b'\\' as u16, b'"' as u16]),
                0x5C => out.extend_from_slice(&[b'\\' as u16, b'\\' as u16]),
                0x08 => out.extend_from_slice(&[b'\\' as u16, b'b' as u16]),
                0x09 => out.extend_from_slice(&[b'\\' as u16, b't' as u16]),
                0x0A => out.extend_from_slice(&[b'\\' as u16, b'n' as u16]),
                0x0C => out.extend_from_slice(&[b'\\' as u16, b'f' as u16]),
                0x0D => out.extend_from_slice(&[b'\\' as u16, b'r' as u16]),
                0x00..=0x1F => {
                    let escape = format!("\\u{:04x}", unit);
                    out.extend(escape.encode_utf16());
                }
                _ => out.push(unit),
            }
        }
        out.push(b'"' as u16);
    }
}

impl PartialEq<&str> for Text {
    fn eq(&self, other: &&str) -> bool {
        match self.as_str() {
            Some(text) => text == *other,
            None => false,
        }
    }
}

impl PartialOrd for Text {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Text {
    /// UTF-16 code unit order, the canonical key order.
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

/// A JSON value mirroring Python's json values.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    /// Exact integer, canonical decimal digits (a
    /// leading minus allowed, no leading zeros, "0"
    /// for zero, never "-0").
    Int(String),
    Float(f64),
    Str(Text),
    Array(Vec<Value>),
    /// Document order. A repeated key keeps its first
    /// position with its last value, as a Python dict
    /// built by json.loads does.
    Object(Vec<(Text, Value)>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(pairs) => pairs
                .iter()
                .find(|(name, _)| name == &key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        match self {
            Value::Object(pairs) => pairs
                .iter_mut()
                .find(|(name, _)| name == &key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&Vec<(Text, Value)>> {
        match self {
            Value::Object(pairs) => Some(pairs),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&Vec<Value>> {
        match self {
            Value::Array(items) => Some(items),
            _ => None,
        }
    }

    /// True for an int or float that is not a bool.
    pub fn is_number(&self) -> bool {
        matches!(self, Value::Int(_) | Value::Float(_))
    }

    pub fn is_int(&self) -> bool {
        matches!(self, Value::Int(_))
    }
}

/// Compare two canonical digit strings as integers.
#[allow(dead_code)]
pub fn int_cmp(a: &str, b: &str) -> Ordering {
    let (a_neg, a_digits) = split_sign(a);
    let (b_neg, b_digits) = split_sign(b);
    match (a_neg, b_neg) {
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => cmp_digits(a_digits, b_digits),
        (true, true) => cmp_digits(b_digits, a_digits),
    }
}

#[allow(dead_code)]
fn split_sign(value: &str) -> (bool, &str) {
    match value.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, value),
    }
}

#[allow(dead_code)]
fn cmp_digits(a: &str, b: &str) -> Ordering {
    let a = a.trim_start_matches('0');
    let b = b.trim_start_matches('0');
    if a.len() != b.len() {
        return a.len().cmp(&b.len());
    }
    a.cmp(b)
}

/// Python's str() of a JSON value, as text.
#[allow(dead_code)]
pub fn py_str(value: &Value) -> Text {
    match value {
        Value::Str(text) => text.clone(),
        Value::Null => Text::from_str("None"),
        Value::Bool(true) => Text::from_str("True"),
        Value::Bool(false) => Text::from_str("False"),
        Value::Int(digits) => Text::from_str(digits),
        Value::Float(number) => Text::from_str(&crate::emit::py_float(*number)),
        Value::Array(_) | Value::Object(_) => Text::from_str(&crate::pyrepr::repr_value(value)),
    }
}

/// The deepest container nesting in a value, counted iteratively.
pub fn container_depth(value: &Value) -> usize {
    let mut deepest = 0usize;
    let mut stack: Vec<(&Value, usize)> = vec![(value, 0)];
    while let Some((item, depth)) = stack.pop() {
        match item {
            Value::Array(items) => {
                deepest = deepest.max(depth + 1);
                for child in items {
                    stack.push((child, depth + 1));
                }
            }
            Value::Object(pairs) => {
                deepest = deepest.max(depth + 1);
                for (_, child) in pairs {
                    stack.push((child, depth + 1));
                }
            }
            _ => {}
        }
    }
    deepest
}

#[allow(dead_code)]
pub fn object(pairs: Vec<(&str, Value)>) -> Value {
    Value::Object(
        pairs
            .into_iter()
            .map(|(key, value)| (Text::from_str(key), value))
            .collect(),
    )
}
