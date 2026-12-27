//! The database functions that a trigger calls.

use serde::Serialize;

text_name! {
    /// The name of a function in the `DataStore` database.
    ///
    /// ```
    /// use ckan::model::FunctionName;
    ///
    /// let function = FunctionName::from("trim_station");
    /// assert_eq!(function.as_str(), "trim_station");
    /// ```
    FunctionName
}

text_name! {
    /// The name of a database type that a function takes or returns, such as `trigger` or `int4`.
    ///
    /// ```
    /// use ckan::model::TypeName;
    ///
    /// let returned = TypeName::from("trigger");
    /// assert_eq!(returned.as_str(), "trigger");
    /// ```
    ///
    /// CKAN puts the name in quotation marks, so it doesn't find an alias such as `integer`. The name to use is `int4`.
    TypeName
}

text_name! {
    /// The name of an argument of a database function.
    ///
    /// ```
    /// use ckan::model::FunctionArgumentName;
    ///
    /// let argument = FunctionArgumentName::from("threshold");
    /// assert_eq!(argument.as_str(), "threshold");
    /// ```
    FunctionArgumentName
}

/// An argument of a database function.
///
/// A function for a trigger has none.
///
/// ```
/// use ckan::model::{ArgumentMode, FunctionArgument};
///
/// let doubled = FunctionArgument::new("doubled", "int4").with_mode(ArgumentMode::Out);
/// assert_eq!(
///     serde_json::to_string(&doubled)?,
///     r#"{"argname":"doubled","argtype":"int4","argmode":"out"}"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct FunctionArgument {
    /// The name.
    argname: FunctionArgumentName,
    /// The type.
    argtype: TypeName,
    /// Whether a value goes in or comes out.
    #[serde(skip_serializing_if = "ArgumentMode::is_in")]
    argmode: ArgumentMode,
}

/// Whether an argument's value goes into a function or comes out of it.
///
/// The enum is exhaustive: CKAN doesn't take any other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, derive_more::IsVariant, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ArgumentMode {
    /// The value goes in.
    #[default]
    In,
    /// The value comes out.
    Out,
    /// One value goes in and another comes out.
    InOut,
}

impl FunctionArgument {
    /// Creates the argument `name` of the type `argument_type`, whose value goes in.
    #[must_use]
    pub fn new(name: impl Into<FunctionArgumentName>, argument_type: impl Into<TypeName>) -> FunctionArgument {
        FunctionArgument {
            argname: name.into(),
            argtype: argument_type.into(),
            argmode: ArgumentMode::In,
        }
    }

    /// Returns the same argument with another mode.
    #[must_use]
    pub fn with_mode(self, mode: ArgumentMode) -> FunctionArgument {
        FunctionArgument { argmode: mode, ..self }
    }

    /// Returns whether the value goes in, or comes out in some way.
    #[must_use]
    pub const fn mode(&self) -> ArgumentMode {
        self.argmode
    }
}
