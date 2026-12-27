//! What a field is compared with.

use crate::model::RawJson;
use jiff::civil::{Date, DateTime};
use jstrict::Value as Json;
use serde::Serialize;

/// A value to compare a field with: a text, a number, a yes or no, or a time.
///
/// A text works for a field of any type, because the database reads it the way the field needs it. So if a number has
/// more digits than an `f64` can hold, give it as a text.
///
/// ```
/// use ckan::query::filter::{Value, field};
/// use jiff::civil::date;
///
/// assert_eq!(
///     field("price").is("1234567890123456789.99").to_string(),
///     r#"{"price":"1234567890123456789.99"}"#
/// );
/// assert_eq!(
///     field("measured")
///         .is(date(2025, 1, 31).at(12, 0, 0, 0))
///         .to_string(),
///     r#"{"measured":"2025-01-31T12:00:00"}"#
/// );
/// assert_eq!(
///     field("labels").is(Value::array(["a", "b"])).to_string(),
///     r#"{"labels":"{\"a\",\"b\"}"}"#
/// );
/// ```
///
/// CKAN 2.10 refuses a number for a text field. There's no value for an empty field, because CKAN doesn't find any
/// record by `null`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct Value(RawJson);

impl Value {
    /// A list, for a field that holds one. It matches a field with the same values in the same order.
    ///
    /// It's written the way the database writes a list, which every release takes.
    #[must_use]
    pub fn array(items: impl IntoIterator<Item = impl Into<Value>>) -> Value {
        let items: Vec<String> = items.into_iter().map(|item| quoted(&item.into().text())).collect();
        Value(RawJson::from(format!("{{{}}}", items.join(","))))
    }

    /// A value that a site sent.
    pub(super) const fn sent(json: RawJson) -> Value {
        Value(json)
    }

    /// The text the database reads the value from.
    fn text(self) -> String {
        match self.0.into_json() {
            Json::String(text) => text.into(),
            other @ (Json::Null | Json::Bool(_) | Json::Number(_) | Json::Array(_) | Json::Object(_)) => RawJson::from_json(other).to_string(),
        }
    }

    /// The value as JSON.
    pub(super) fn json(&self) -> Json {
        // Cloned because a filter is written for each call, and keeps its values.
        self.0.clone().into_json()
    }
}

/// An item of a list the way the database writes it: in quotation marks, so nothing in it has a special meaning.
fn quoted(item: &str) -> String {
    let escaped: String = item
        .chars()
        .flat_map(|character| matches!(character, '"' | '\\').then_some('\\').into_iter().chain([character]))
        .collect();
    format!(r#""{escaped}""#)
}

/// Generates the conversion from each type that JSON has a value for.
macro_rules! from_json {
    ($($plain:ty),*) => {
        $(
            // No derive can go through JSON.
            impl From<$plain> for Value {
                fn from(value: $plain) -> Value {
                    Value(RawJson::from(value))
                }
            }
        )*
    };
}

from_json!(&str, &String, String, bool, i32, i64, u32, u64, DateTime);

// There's no derive for this: JSON has no infinity and no value for what isn't a number, but the database reads both
// from a text.
impl From<f64> for Value {
    fn from(value: f64) -> Value {
        Value(if value.is_finite() {
            RawJson::from(value)
        } else {
            RawJson::from(value.to_string())
        })
    }
}

// No derive can take the text of the value.
impl From<Date> for Value {
    fn from(value: Date) -> Value {
        Value(RawJson::from(value.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use crate::query::filter::Value;
    use jiff::civil::date;

    #[test]
    fn a_value_is_written_as_the_database_reads_it() {
        let written = |value: Value| serde_json::to_string(&value).unwrap();
        assert_eq!(written(Value::from(1.5)), "1.5");
        assert_eq!(written(Value::from(f64::NAN)), r#""NaN""#);
        assert_eq!(written(Value::from(f64::NEG_INFINITY)), r#""-inf""#);
        assert_eq!(written(Value::from(date(2025, 1, 31))), r#""2025-01-31""#);
        assert_eq!(written(Value::from(9_007_199_254_740_993_i64)), "9007199254740993");
    }

    #[test]
    fn an_item_of_a_list_cannot_leave_its_quotation_marks() {
        let items = Value::array(["a,b", r#"say "hi""#, r"back\slash", "{", "", "NULL"]);
        assert_eq!(items.text(), r#"{"a,b","say \"hi\"","back\\slash","{","","NULL"}"#);
        assert_eq!(Value::array([1, 2]).text(), r#"{"1","2"}"#);
        assert_eq!(Value::array([""; 0]).text(), "{}");
    }
}
