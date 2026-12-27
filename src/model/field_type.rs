//! What a field of a table holds.

use serde::{Deserialize, Serialize};

/// What a field of a table holds: a type of `PostgreSQL`, the database where the `DataStore` keeps its tables.
///
/// The enum is `#[non_exhaustive]` because the database has many more types and a plugin can add its own. Those end up
/// in [`Other`](Self::Other).
#[derive(Debug, Clone, PartialEq, Eq, Hash, derive_more::Display, Serialize, Deserialize)]
#[non_exhaustive]
pub enum FieldType {
    /// Text of any length.
    #[display("text")]
    #[serde(rename = "text")]
    Text,
    /// A 32-bit whole number.
    #[display("int4")]
    #[serde(rename = "int4", alias = "int")]
    Integer,
    /// A 64-bit whole number.
    #[display("int8")]
    #[serde(rename = "int8")]
    BigInteger,
    /// A number with as many digits as it needs.
    #[display("numeric")]
    #[serde(rename = "numeric")]
    Numeric,
    /// A 64-bit floating point number.
    #[display("float8")]
    #[serde(rename = "float8", alias = "float")]
    Float,
    /// A yes or no.
    #[display("bool")]
    #[serde(rename = "bool")]
    Boolean,
    /// A date.
    #[display("date")]
    #[serde(rename = "date")]
    Date,
    /// A time of day. If you ask CKAN 2.12.2 to return the records it changed and one of them has such a field, it
    /// changes them but answers with an error.
    #[display("time")]
    #[serde(rename = "time")]
    Time,
    /// A date and a time without an offset.
    #[display("timestamp")]
    #[serde(rename = "timestamp")]
    Timestamp,
    /// A date and a time with an offset, which the site returns in its database's time zone.
    #[display("timestamptz")]
    #[serde(rename = "timestamptz")]
    TimestampWithOffset,
    /// Any JSON. No filter can compare it. Some of CKAN's answers call this type `nested`.
    #[display("json")]
    #[serde(rename = "json", alias = "nested")]
    Json,
    /// A list of texts.
    #[display("_text")]
    #[serde(rename = "_text")]
    TextArray,
    /// Any other type, as the database names it. The name of a list type starts with `_`, such as `_int4`.
    #[display("{_0}")]
    #[serde(untagged)]
    Other(String),
}

#[cfg(test)]
mod tests {
    use crate::model::{FieldType, RawJson};

    #[test]
    fn a_type_is_written_and_shown_as_the_database_names_it() {
        for (field_type, name) in [
            (FieldType::Text, "text"),
            (FieldType::Integer, "int4"),
            (FieldType::BigInteger, "int8"),
            (FieldType::Numeric, "numeric"),
            (FieldType::Float, "float8"),
            (FieldType::Boolean, "bool"),
            (FieldType::Date, "date"),
            (FieldType::Time, "time"),
            (FieldType::Timestamp, "timestamp"),
            (FieldType::TimestampWithOffset, "timestamptz"),
            (FieldType::Json, "json"),
            (FieldType::TextArray, "_text"),
            (FieldType::Other("_int4".to_owned()), "_int4"),
        ] {
            assert_eq!(serde_json::to_value(&field_type).unwrap(), name);
            assert_eq!(RawJson::from(name).read_exactly::<FieldType>().unwrap(), field_type);
            assert_eq!(field_type.to_string(), name);
        }
    }

    #[test]
    fn a_type_is_read_by_the_other_names_ckan_has_for_it() {
        for (name, field_type) in [("int", FieldType::Integer), ("float", FieldType::Float), ("nested", FieldType::Json)] {
            assert_eq!(RawJson::from(name).read_exactly::<FieldType>().unwrap(), field_type);
        }
    }
}
