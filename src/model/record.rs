//! The records of a table.

use crate::model::{FieldRef, FieldsError, OtherFields, RawJson, ShapeError};
use indexmap::IndexMap;
use jstrict::Value as Json;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

/// A record of a table: the value of each field, in the order of the table.
///
/// To write one, make it from a type of your own or field by field. Any field you leave out is empty.
///
/// ```
/// use ckan::model::{FieldRef, Record};
/// use serde::Serialize;
///
/// #[derive(Serialize)]
/// struct Reading {
///     station: &'static str,
///     no2: f64,
/// }
///
/// let east = Record::try_new(&Reading {
///     station: "East",
///     no2: 21.5,
/// })?;
/// let west = Record::default().with("station", "West").with("no2", 18.0);
/// assert_eq!(west.get("station"), Some(&"West".into()));
/// assert!(
///     east.iter()
///         .map(|(field, _)| field.as_str())
///         .eq(["station", "no2"])
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// Every number in a record that a site returns is kept as it was received, however long it is. [`read`](Self::read)
/// turns the record into a type of your own, whose fields may hold less than that.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Record(IndexMap<FieldRef, RawJson>);

impl Record {
    /// Makes a field of each member that `record` is written with, under the same name.
    ///
    /// # Errors
    ///
    /// Returns [`FieldsError`] when the value isn't written as a JSON object, or has a member with two values.
    pub fn try_new<T: Serialize + ?Sized>(record: &T) -> Result<Record, FieldsError> {
        let members = OtherFields::try_new(record)?.into_members();
        Ok(Record(members.map(|(name, value)| (name.into(), value)).collect()))
    }

    /// Sets `field` to `value`, replacing any value it already has.
    #[must_use]
    pub fn with(mut self, field: impl Into<FieldRef>, value: impl Into<RawJson>) -> Record {
        self.0.insert(field.into(), value.into());
        self
    }

    /// Returns the value of `field`, or `None` if the record doesn't have the field. An empty field is JSON `null`.
    #[must_use]
    pub fn get(&self, field: &str) -> Option<&RawJson> {
        self.0.get(field)
    }

    /// Returns each field with its value, in the order of the table.
    pub fn iter(&self) -> impl Iterator<Item = (&FieldRef, &RawJson)> {
        self.0.iter()
    }

    /// Reads the record into a type of your own, which takes the fields it names and ignores the rest.
    ///
    /// ```
    /// use ckan::model::Record;
    /// use serde::Deserialize;
    ///
    /// #[derive(Deserialize)]
    /// struct Reading {
    ///     station: String,
    ///     no2: Option<f64>,
    /// }
    ///
    /// let record = Record::default().with("_id", 7).with("station", "East");
    /// let reading: Reading = record.read()?;
    /// assert_eq!((reading.station.as_str(), reading.no2), ("East", None));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// A number too long for its field in `T` is rounded, as with any JSON library.
    ///
    /// # Errors
    ///
    /// Returns [`ShapeError`] when a field is missing or doesn't have the shape `T` expects.
    pub fn read<T: DeserializeOwned>(&self) -> Result<T, ShapeError> {
        // Cloned because reading takes the values apart, and the record keeps them.
        let members = self.0.iter().map(|(field, value)| (field.as_str(), value.clone().into_json()));
        RawJson::from_json(Json::Object(members.collect())).read()
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{RawJson, Record};
    use std::collections::BTreeMap;

    #[test]
    fn a_record_keeps_every_digit_and_every_name() {
        let text = concat!(
            r#"{"$serde_json::private::Number":"1","_id":1,"$price":12345678901234567890.1234567890,"$$price":1.50,"#,
            r#""records":[1e400,{"a":0.10}],"total":-9007199254740993,"a,b":null,"":true}"#
        );
        let record: Record = text.parse::<RawJson>().unwrap().read_exactly().unwrap();
        let price = record.get("$price").unwrap();
        assert_eq!(price.to_string(), "12345678901234567890.1234567890");
        assert_eq!(record.get("total").unwrap().to_string(), "-9007199254740993");
        assert_eq!(record.get("price"), None);
        let written: Vec<_> = record.iter().map(|(field, value)| format!("{field}={value}")).collect();
        assert_eq!(
            written,
            [
                r#"$serde_json::private::Number="1""#,
                "_id=1",
                "$price=12345678901234567890.1234567890",
                "$$price=1.50",
                r#"records=[1e400,{"a":0.10}]"#,
                "total=-9007199254740993",
                "a,b=null",
                "=true"
            ]
        );
        assert_eq!(record.read::<BTreeMap<String, RawJson>>().unwrap().len(), 8);
    }

    #[test]
    fn a_value_that_is_no_object_is_no_record() {
        assert!(Record::try_new(&[1, 2]).is_err());
        assert!("[1]".parse::<RawJson>().unwrap().read_exactly::<Record>().is_err());
    }
}
