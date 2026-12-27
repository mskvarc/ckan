//! What the operations that list activities have in common, written once.

/// Adds `pages()` to `$builder`, the builder of the operation `$name`, which lists activities.
macro_rules! activity_pages {
    ($name:ident, $builder:ident) => {
        paged!($name, $builder);

        impl $crate::http::operation::Paged for $name {
            type Item = $crate::model::Activity;

            // The answer doesn't say whether there are more activities, so the walk ends when we get an empty page.
            fn following(&self, page: &Vec<$crate::model::Activity>, _: &$crate::http::SiteProfile) -> Option<$name> {
                let returned = u32::try_from(page.len()).ok().filter(|&returned| returned != 0)?;
                let offset = self.offset.unwrap_or(0).checked_add(returned)?;
                // Cloned because each page is its own call.
                Some($name {
                    offset: Some(offset),
                    ..self.clone()
                })
            }

            fn without_seen(mut page: Vec<$crate::model::Activity>, seen: &mut $crate::http::operation::SeenItems) -> Vec<$crate::model::Activity> {
                page.retain(|activity| seen.is_new(activity.id.as_str()));
                page
            }

            fn into_items(page: Vec<$crate::model::Activity>) -> Vec<$crate::model::Activity> {
                page
            }
        }
    };
}

/// Generates an operation that lists activities: `$name`, which calls the `$action` action and has `pages()`.
///
/// The `start` section names the record whose activities are listed, for an action that takes one. The `optional`
/// section has the arguments the action takes on top of those that every list has. The doc comment written first goes
/// on the struct.
///
/// A file that uses the macro has to import `Activity`. The docs of `send()` show the type the way it's written here,
/// so it's written without its path.
macro_rules! activity_list {
    (
        $(#[doc = $doc:literal])* $name:ident, $builder:ident: $action:literal;
        $(start $start:tt)?
        $(optional { $($more:tt)* })?
    ) => {
        operation! {
            $(#[doc = $doc])*
            $name, $builder: $action -> Vec<Activity>;
            $(start $start)?
            optional {
                $($($more)*)?
                /// Only activities before this time.
                #[builder(into)]
                before: $crate::model::ActivityTime,
                /// Only activities after this time. Without `before`, you get the ones that come right after it, not
                /// the latest ones.
                #[builder(into)]
                after: $crate::model::ActivityTime,
                /// The most activities to return: 31, unless the site is configured differently. Sites have their own
                /// limit, usually 100, and don't tell you when they cut the list short because of it. With 0 you get
                /// all of them.
                limit: u32,
                /// How many activities to skip at the start.
                offset: u32,
            }
            requirement |_call| $crate::http::operation::activities::activity();
        }

        activity_pages!($name, $builder);
    };
}
