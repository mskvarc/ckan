//! What the crate's operations have in common, written once.

/// Generates an operation: `pub struct $name`, its builder `$builder`, and an [`Operation`] implementation that calls
/// the action `$action`.
///
/// ```text
/// operation! {
///     /// Shows a dataset.
///     PackageShow, PackageShowBuilder: "package_show" -> Dataset;
///     start {
///         /// The dataset.
///         id: DatasetRef,
///     }
///     optional {
///         /// Adds the data that plugins keep.
///         #[builder(with = || true)]
///         include_plugin_data: bool,
///         /// Leaves out the fields that nobody has set.
///         #[since(2, 12, Misreads)]
///         #[serde(rename = "compact.fields")]
///         compact: bool,
///         /// Returns the tags. CKAN does this by default.
///         #[switch(tags, without_tags, IncludeTags, SetIncludeTags)]
///         include_tags: bool,
///     }
/// }
/// ```
///
/// Each field becomes the argument of the same name. The sections come in this order, and you can leave out any of
/// them:
///
/// - `start` has the arguments that a call can't do without and that you give when you start it. Each takes anything
///   that converts into its type.
/// - `constant` has the ones that are always sent with the same value. The value goes after the type: `all_fields: bool
///   = true`.
/// - `required` has the ones that a call can't do without and that you set by name.
/// - `optional` has the arguments you don't have to set. The field is an `Option`, and it isn't sent when it's `None`.
/// - `file` has the argument that's a file. It also adds `send_streaming` to the builder, which compiles only while the
///   file isn't set. The `#[state(Upload)]` in front of it holds the name `bon` gives the field in the builder's state,
///   which is the field's name in `CamelCase`. Add `#[required(Upload)]` after that if the call is nothing without the
///   file: the builder's `build` and `send` then compile only once the file is set.
/// - `requirement |call| ..;` says what else the call needs from the site: a plugin, a release for the whole action, or
///   a release for some values of an argument.
/// - `arguments |call, site, sent| ..;` is for an argument that `site` wants written in its own way. It takes the
///   arguments as the fields were written and makes the ones that are sent. What it writes replaces what the field was
///   written as, so the argument is never missing.
///
/// A `#[builder(..)]` in front of a field goes to its setter, and a `#[serde(..)]` goes to the field. They come in this
/// order, after `#[since(..)]`, `#[switch(..)]` and `#[unless(..)]`.
///
/// `#[since(2, 12, Misreads)]` in front of an optional field or a file says that CKAN 2.12 added the argument, and what
/// an older site does with it, as a [`SiteReaction`](crate::http::operation::SiteReaction). A call that sets the
/// argument then needs that release, and an error names the argument the way it's sent. This comes on top of
/// `requirement`, which is checked first.
///
/// `#[switch(tags, without_tags, IncludeTags, SetIncludeTags)]` in front of an optional `bool` is for a flag that CKAN
/// takes as on when you don't send it, or that each site decides on, so callers have to be able to say both on and off.
/// The setter with the field's name takes no value and turns the flag on, `without_tags` turns it off, and
/// `maybe_include_tags` is for callers who have the choice in a variable. The first name is a private setter that both
/// of them use. The last two are the names `bon` gives the field in the builder's state: the field's name in
/// `CamelCase`, alone and after `Set`.
///
/// `#[unless(Fields, words, FullText, SetFullText)]` in front of an optional field is for one that can't be used
/// together with another field. That other field comes first, by its name in the builder's state. Once it's set, this
/// field's setter doesn't compile, and there's no `maybe_` form of it. The other field needs the same attribute, or the
/// two could be set in the opposite order. The second name is a private setter, and the last two are this field's own
/// names in the builder's state.
///
/// A result of `()` isn't read at all, because the releases differ in what they answer when there's nothing to say.
///
/// The builder is generic over the [`Caller`](crate::http::operation::Caller) it was started with. A builder that comes
/// from a client's handle ends with `send()`, and one from `$name::builder(..)` ends with `build()`. The signature of
/// `send()` names what it returns through the caller, so its documentation spells out what a client returns. What these
/// methods need from the builder's state is written on the method and not on its `impl` block: that way the compiler
/// names the missing argument, where it would otherwise only say that the builder has no such method.
macro_rules! operation {
    ($(#[doc = $doc:literal])* $name:ident $(<$life:lifetime>)?, $builder:ident: $action:literal -> (); $($sections:tt)*) => {
        operation!(@define [$($doc)*] $name [$($life)?] [$($life)?] $builder $action () [_result => Ok(())] $($sections)*);
    };
    ($(#[doc = $doc:literal])* $name:ident $(<$life:lifetime>)?, $builder:ident: $action:literal -> $output:ty; $($sections:tt)*) => {
        operation!(@define [$($doc)*] $name [$($life)?] [$($life)?] $builder $action $output [result => result.read_exactly()] $($sections)*);
    };
    (
        @define [$($doc:literal)*] $name:ident [$($life:lifetime)?] $lives:tt $builder:ident $action:literal $output:ty [$result:ident => $read:expr]
        $(start { $(
            $(#[doc = $start_doc:expr])* $(#[serde $start_serde:tt])? $start:ident: $start_type:ty
        ),* $(,)? })?
        $(constant { $(
            $(#[doc = $constant_doc:expr])* $constant:ident: $constant_type:ty = $constant_value:expr
        ),* $(,)? })?
        $(required { $(
            $(#[doc = $required_doc:expr])* $(#[builder $required_rule:tt])? $(#[serde $required_serde:tt])? $required:ident: $required_type:ty
        ),* $(,)? })?
        $(optional { $(
            $(#[doc = $optional_doc:expr])* $(#[since $since:tt])? $(#[switch($flag:ident, $off:ident, $state:ident, $set:ident)])?
            $(#[unless($other:ident, $alone:ident, $alone_state:ident, $alone_set:ident)])?
            $(#[builder $optional_rule:tt])? $(#[serde $optional_serde:tt])?
            $optional:ident: $optional_type:ty
        ),* $(,)? })?
        $(file { $(#[doc = $file_doc:expr])* $(#[since $file_since:tt])? #[state($file_state:ident)] $(#[required($needed:ident)])? $file:ident $(,)? })?
        $(requirement |$call:ident| $requirement:expr;)?
        $(arguments |$sender:ident, $site:ident, $sent:ident| $arguments:expr;)?
    ) => {
        $(#[doc = $doc])*
        ///
        /// The struct is `#[non_exhaustive]` because later CKAN releases can add arguments.
        #[derive(Debug, Clone, PartialEq, serde::Serialize)]
        #[non_exhaustive]
        pub struct $name $(<$life>)? {
            $($( $(#[doc = $start_doc])* $(#[serde $start_serde])? $start: $start_type, )*)?
            $($( $(#[doc = $constant_doc])* $constant: $constant_type, )*)?
            $($( $(#[doc = $required_doc])* $(#[serde $required_serde])? $required: $required_type, )*)?
            $($(
                $(#[doc = $optional_doc])*
                $(#[serde $optional_serde])?
                #[serde(skip_serializing_if = "Option::is_none")]
                $optional: Option<$optional_type>,
            )*)?
            $( $(#[doc = $file_doc])* #[serde(skip)] $file: Option<$crate::http::Upload>, )?
        }

        #[bon::bon]
        impl $(<$life>)? $name $(<$life>)? {
            #[builder(
                start_fn(name = by, vis = "pub(crate)"),
                builder_type(name = $builder, vis = "pub", doc {
                    /// Sets the arguments of the call.
                }),
                state_mod(name = state, vis = "pub(crate)"),
                finish_fn(name = finish, vis = "")
            )]
            const fn assemble<C>(
                #[builder(start_fn)] caller: C,
                $($( #[builder(start_fn, into)] $start: $start_type, )*)?
                $($( $(#[doc = $required_doc])* $(#[builder $required_rule])? $required: $required_type, )*)?
                $($(
                    $(#[doc = $optional_doc])*
                    $(#[builder(setters(some_fn(name = $flag, vis = "")))])?
                    $(#[builder(setters(some_fn(name = $alone, vis = ""), option_fn(vis = "")))])?
                    $(#[builder $optional_rule])?
                    $optional: Option<$optional_type>,
                )*)?
                $( $(#[doc = $file_doc])* $file: Option<$crate::http::Upload>, )?
            ) -> (C, $name $(<$life>)?) {
                let operation = $name { $($($start,)*)? $($($constant: $constant_value,)*)? $($($required,)*)? $($($optional,)*)? $($file,)? };
                (caller, operation)
            }

            /// Starts a call that is built but not sent.
            pub fn builder($($( $start: impl Into<$start_type> ),*)?) -> $builder<$($life,)? ()> {
                $name::by((), $($( $start ),*)?)
            }
        }

        impl<$($life,)? S: state::State> $builder<$($life,)? (), S> {
            /// Builds the call.
            #[must_use]
            pub fn build(self) -> $name $(<$life>)?
            where
                S: state::IsComplete $($(+ state::State<$needed: state::IsSet>)?)?,
            {
                self.finish().1
            }
        }

        impl<$($life,)? C: $crate::http::operation::Caller, S: state::State> $builder<$($life,)? C, S> {
            /// Sends the call.
            ///
            #[doc = operation!(@returns $output)]
            ///
            /// # Errors
            ///
            /// Returns [`ClientError`](crate::client::ClientError) when the call isn't sent, or isn't answered with a
            /// result.
            pub async fn send(self) -> Result<C::Answer<$output>, C::Error>
            where
                S: state::IsComplete $($(+ state::State<$needed: state::IsSet>)?)?,
            {
                let (caller, operation) = self.finish();
                caller.call($crate::seal::Seal::new(), &operation).await
            }
        }

        $($( operation!(@switch $builder, $optional, [$($optional_doc)*] [$($flag, $off, $state, $set)?]); )*)?

        $($( operation!(@unless $builder, $optional: $optional_type, [$($optional_doc)*] [$($other, $alone, $alone_state, $alone_set)?]); )*)?

        $( operation!(@streaming $lives $builder $output, $file [$($file_since)?] $file_state); )?

        impl $(<$life>)? $crate::http::operation::Operation for $name $(<$life>)? {
            type Output = $output;

            fn action(&self) -> $crate::http::operation::ActionName {
                $crate::http::operation::ActionName::from_static($action)
            }

            fn arguments(
                &self,
                site: &$crate::http::SiteProfile,
            ) -> Result<$crate::http::operation::Arguments, $crate::http::operation::ArgumentsError> {
                let (arguments, _) = ($crate::http::operation::Arguments::try_new(self)?, site);
                $( let arguments = {
                    let ($sender, $site, $sent) = (self, site, arguments);
                    $arguments
                }; )?
                // Cloned because the request owns what it sends. A copy of a file shares its content.
                $( let arguments = arguments.with_file(stringify!($file), self.$file.clone()); )?
                Ok(arguments)
            }

            fn requirement(&self) -> $crate::http::operation::Requirement {
                $crate::http::operation::Requirement::any()
                    $( .and({ let $call = self; $requirement }) )?
                    $($( .and(operation!(@since [$($since)?] self.$optional, $optional [$($optional_serde)?])) )*)?
                    $( .and(operation!(@since [$($file_since)?] self.$file, $file [])) )?
            }

            fn read(&self, $result: $crate::model::RawJson) -> Result<$output, $crate::model::ShapeError> {
                $read
            }
        }
    };
    (@switch $builder:ident, $field:ident, [$($doc:expr)*] []) => {};
    (@switch $builder:ident, $on:ident, [$($doc:expr)*] [$flag:ident, $off:ident, $state:ident, $set:ident]) => {
        impl<C, S: state::State<$state: state::IsUnset>> $builder<C, S> {
            $(#[doc = $doc])*
            pub fn $on(self) -> $builder<C, state::$set<S>> {
                self.$flag(true)
            }

            #[doc = concat!("Does the opposite of [`", stringify!($on), "`](Self::", stringify!($on), ").")]
            pub fn $off(self) -> $builder<C, state::$set<S>> {
                self.$flag(false)
            }
        }
    };
    (@unless $builder:ident, $field:ident: $type:ty, [$($doc:expr)*] []) => {};
    (@unless $builder:ident, $field:ident: $type:ty, [$($doc:expr)*] [$other:ident, $alone:ident, $state:ident, $set:ident]) => {
        impl<C, S: state::State> $builder<C, S> {
            $(#[doc = $doc])*
            pub fn $field(self, $field: impl Into<$type>) -> $builder<C, state::$set<S>>
            where
                S: state::State<$state: state::IsUnset, $other: state::IsUnset>,
            {
                self.$alone($field)
            }
        }
    };
    (@since [] $value:expr, $field:ident $serde:tt) => {
        None::<$crate::http::operation::Requirement>
    };
    (@since [($major:literal, $minor:literal, $reaction:ident)] $value:expr, $field:ident $serde:tt) => {
        $value.is_some().then(|| {
            $crate::http::operation::Requirement::since(
                $crate::model::CkanVersion::new($major, $minor, 0),
                $crate::http::operation::SiteReaction::$reaction,
            )
            .of_argument(operation!(@name $field $serde))
        })
    };
    (@returns $output:ty) => {
        concat!(
            "A client returns `",
            stringify!($output),
            "`. A client from [`with_heads`](crate::client::Client::with_heads) returns [`Answered<",
            stringify!($output),
            ">`](crate::http::Answered): the result, what CKAN sends along with it, and the head of the response."
        )
    };
    (@name $field:ident []) => { stringify!($field) };
    (@name $field:ident [()]) => { stringify!($field) };
    (@name $field:ident [(rename = $name:literal $($rest:tt)*)]) => { $name };
    (@name $field:ident [(flatten $($rest:tt)*)]) => { compile_error!("a flattened field has no name of its own") };
    (@name $field:ident [($first:tt $($rest:tt)*)]) => { operation!(@name $field [($($rest)*)]) };
    (@streaming [$($life:lifetime)?] $builder:ident $output:ty, $file:ident $since:tt $state:ident) => {
        impl<$($life,)? C: $crate::http::operation::StreamingCaller, S: state::State> $builder<$($life,)? C, S> {
            /// Sends the call and uploads `file` with it, reading the file piece by piece. This doesn't compile if the
            /// builder already has a file.
            ///
            #[doc = operation!(@returns $output)]
            ///
            /// # Errors
            ///
            /// Returns [`ClientError`](crate::client::ClientError) when the call isn't sent, or isn't answered with a
            /// result. If the site redirects the call, that's an error too, because the file can't be read again.
            pub async fn send_streaming(self, file: $crate::http::FileStream) -> Result<C::Answer<$output>, C::Error>
            where
                S: state::IsComplete + state::State<$state: state::IsUnset>,
            {
                let (caller, operation) = self.finish();
                let needed = operation!(@since $since Some(()), $file []);
                let operation = $crate::http::operation::streamed::Streamed::new(&operation, needed);
                caller
                    .call_streaming($crate::seal::Seal::new(), &operation, stringify!($file).into(), file)
                    .await
            }
        }
    };
}

/// Adds `pages()` to `$builder`, the builder of the [`Paged`](crate::http::operation::Paged) operation `$name`.
///
/// If an argument must not be set for a walk through the pages, put it after `without`, by the name `bon` gives it in
/// the builder's state: `paged!(GroupList, GroupListBuilder, without Sort)`. A call to `pages()` then doesn't compile
/// once that argument is set.
macro_rules! paged {
    ($name:ident, $builder:ident $(, without $unset:ident)?) => {
        impl<C: $crate::http::operation::Caller, S: state::State> $builder<C, S> {
            /// Starts a walk through all pages, with a call for each until the list is complete.
            ///
            /// A client returns a [`Pages`](crate::client::Pages). Its `next()` gives you the next page, and its
            /// `try_collect()` the items of all pages.
            pub fn pages(self) -> C::Pages<$name>
            where
                S: state::IsComplete $(+ state::State<$unset: state::IsUnset>)?,
            {
                let (caller, operation) = self.finish();
                caller.pages($crate::seal::Seal::new(), operation)
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use crate::{
        http::operation::{Requirement, SiteReaction},
        model::CkanVersion,
    };

    #[test]
    fn an_argument_that_is_set_needs_its_release_under_the_name_it_is_sent_with() {
        let since = |name| Some(Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Misreads).of_argument(name));
        assert_eq!(operation!(@since [(2, 12, Misreads)] Some(1), limit []), since("limit"));
        assert_eq!(operation!(@since [(2, 12, Misreads)] Some(1), limit [(default)]), since("limit"));
        assert_eq!(
            operation!(@since [(2, 12, Misreads)] Some(1), source [(rename = "source.type")]),
            since("source.type")
        );
        assert_eq!(
            operation!(@since [(2, 12, Misreads)] Some(1), source [(default, rename = "source.type")]),
            since("source.type")
        );
        assert_eq!(operation!(@since [(2, 12, Misreads)] None::<u8>, limit []), None);
        assert_eq!(operation!(@since [] Some(1), limit []), None);
    }
}
