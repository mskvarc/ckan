//! Compares the typed operations with the actions and arguments that the releases have.
//!
//! Every action either has an operation or is excluded. An operation has all the arguments its action has on any
//! release, minus the excluded ones.

use crate::{
    lists::{Action, ActionList, ArgumentsOf, Excluded, action_lists, excluded},
    operations::{operations, profile},
    release::supported,
};
use ckan::http::operation::Requirement;
use std::collections::{BTreeMap, BTreeSet};

/// A typed operation, with every argument it can send.
#[derive(Debug)]
pub(crate) struct Operation {
    pub(crate) action: String,
    pub(crate) arguments: BTreeSet<String>,
    /// What it needs from a site when no optional argument is set.
    pub(crate) requirement: Requirement,
    /// What it needs when every argument is set.
    pub(crate) full_requirement: Requirement,
    /// The release that brought this way of calling the action, if an older one has the action without it.
    pub(crate) since: Option<&'static str>,
}

/// One way the operations and the action lists can disagree.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Fault {
    /// The action has no operation and is not excluded.
    Missing { action: String },
    /// The action has an operation even though it's excluded.
    MadeAndExcluded { action: String },
    /// An operation or an exclusion names an action that no release has.
    NoSuchAction { action: String },
    /// None of the action's operations offers the argument, and nothing excludes it.
    NotOffered { action: String, argument: String },
    /// An operation offers the argument even though it's excluded.
    OfferedAndExcluded { action: String, argument: String },
    /// An operation or an exclusion names an argument that no release of the action has.
    NoSuchArgument { action: String, argument: String },
    /// An exclusion gives no reason.
    NoReason { name: String },
}

/// Whether the name in a list covers the name an operation sends.
fn covers(listed: &str, sent: &str) -> bool {
    listed == sent || (listed.ends_with("__") && sent.starts_with(listed))
}

/// The arguments of each action.
type ByAction<'name> = BTreeMap<&'name str, BTreeSet<&'name str>>;

/// The arguments of each action, put together when several entries name the same action.
fn grouped<'name>(entries: impl Iterator<Item = (&'name str, impl IntoIterator<Item = &'name String>)>) -> ByAction<'name> {
    entries.fold(BTreeMap::new(), |mut grouped, (action, arguments)| {
        grouped.entry(action).or_default().extend(arguments.into_iter().map(String::as_str));
        grouped
    })
}

/// Each action in the entries, with the arguments its entry names.
fn by_action(entries: &[ArgumentsOf]) -> impl Iterator<Item = (&str, Vec<&String>)> {
    entries
        .iter()
        .flat_map(|entry| entry.actions.iter().map(|action| (action.as_str(), entry.names.iter().collect())))
}

fn faults(lists: &[ActionList], operations: &[Operation], excluded: &Excluded) -> BTreeSet<Fault> {
    let listed = lists
        .iter()
        .flat_map(|list| &list.actions)
        .map(|(name, action)| (name.as_str(), action.arguments.iter().collect::<Vec<_>>()));
    let known = grouped(listed.chain(by_action(&excluded.unlisted)));
    let offered = grouped(operations.iter().map(|operation| (operation.action.as_str(), operation.arguments.iter())));
    let mut faults = action_faults(&known, &offered, excluded);
    faults.extend(argument_faults(&known, &offered, &grouped(by_action(&excluded.arguments))));
    faults.extend(missing_reasons(excluded));
    faults
}

fn action_faults(known: &ByAction<'_>, offered: &ByAction<'_>, excluded: &Excluded) -> BTreeSet<Fault> {
    let of_releases = known.keys().filter_map(|&action| {
        let name = action.to_owned();
        match (offered.contains_key(action), excluded.actions.contains_key(action)) {
            (false, false) => Some(Fault::Missing { action: name }),
            (true, true) => Some(Fault::MadeAndExcluded { action: name }),
            (true, false) | (false, true) => None,
        }
    });
    let named = offered
        .keys()
        .copied()
        .chain(excluded.actions.keys().map(String::as_str))
        .chain(excluded.arguments.iter().flat_map(|entry| &entry.actions).map(String::as_str));
    let of_no_release = named
        .filter(|action| !known.contains_key(action))
        .map(|action| Fault::NoSuchAction { action: action.to_owned() });
    of_releases.chain(of_no_release).collect()
}

fn argument_faults(known: &ByAction<'_>, offered: &ByAction<'_>, left_out: &ByAction<'_>) -> BTreeSet<Fault> {
    let none = BTreeSet::new();
    let mut faults = BTreeSet::new();
    for (&action, listed) in known {
        let left_out = left_out.get(action).unwrap_or(&none);
        let sent = offered.get(action).unwrap_or(&none);
        let fault = |make: fn(String, String) -> Fault, argument: &str| make(action.to_owned(), argument.to_owned());
        for argument in left_out.iter().chain(sent) {
            if !listed.iter().any(|name| covers(name, argument)) {
                faults.insert(fault(|action, argument| Fault::NoSuchArgument { action, argument }, argument));
            }
        }
        for argument in left_out.intersection(sent) {
            faults.insert(fault(|action, argument| Fault::OfferedAndExcluded { action, argument }, argument));
        }
        if offered.contains_key(action) {
            for name in listed.difference(left_out) {
                if !sent.iter().any(|argument| covers(name, argument)) {
                    faults.insert(fault(|action, argument| Fault::NotOffered { action, argument }, name));
                }
            }
        }
    }
    faults
}

fn missing_reasons(excluded: &Excluded) -> impl Iterator<Item = Fault> {
    let actions = excluded.actions.iter().map(|(action, reason)| (action.clone(), reason));
    let entries = excluded.arguments.iter().chain(&excluded.unlisted);
    let arguments = entries.map(|entry| (entry.names.join(", "), &entry.reason));
    actions
        .chain(arguments)
        .filter(|(_, reason)| reason.trim().is_empty())
        .map(|(name, _)| Fault::NoReason { name })
}

/// One release with two actions: `rename(id)`, which also takes `old_id`, and `revise(match, match__)`.
fn planted() -> Vec<ActionList> {
    let action = |arguments: &[&str]| Action {
        plugin: None,
        arguments: arguments.iter().map(|&name| name.to_owned()).collect(),
    };
    let actions = [("rename", action(&["id", "old_id"])), ("revise", action(&["match", "match__"]))];
    vec![ActionList {
        release: "1.0".to_owned(),
        version: "1.0.0".to_owned(),
        tag: "ckan-1.0.0".to_owned(),
        actions: actions.into_iter().map(|(name, action)| (name.to_owned(), action)).collect(),
    }]
}

fn operation(action: &str, arguments: &[&str]) -> Operation {
    Operation {
        action: action.to_owned(),
        arguments: arguments.iter().map(|&name| name.to_owned()).collect(),
        requirement: Requirement::any(),
        full_requirement: Requirement::any(),
        since: None,
    }
}

/// Excludes the argument `old_id` of `rename`, and the given actions.
fn leaving_out(actions: &[&str]) -> Excluded {
    Excluded {
        actions: actions.iter().map(|&name| (name.to_owned(), "a reason".to_owned())).collect(),
        arguments: vec![ArgumentsOf {
            actions: vec!["rename".to_owned()],
            names: vec!["old_id".to_owned()],
            reason: "another name of `id`".to_owned(),
        }],
        unlisted: Vec::new(),
    }
}

fn argument(action: &str, argument: &str) -> (String, String) {
    (action.to_owned(), argument.to_owned())
}

#[test]
fn every_action_has_an_operation_or_is_excluded() {
    assert_eq!(faults(&action_lists(), &operations(), &excluded()), BTreeSet::new());
}

#[test]
fn an_operation_is_sent_to_exactly_the_releases_that_have_its_action() {
    let releases = supported();
    for (index, (list, release)) in action_lists().iter().zip(&releases).enumerate() {
        let profile = profile(release);
        for operation in operations() {
            let checked = profile.check(&operation.requirement);
            let is_too_old = operation
                .since
                .is_some_and(|since| releases[index + 1..].iter().any(|later| later.name == since));
            assert_eq!(
                checked.is_ok(),
                list.actions.contains_key(&operation.action) && !is_too_old,
                "{} on {}: {checked:?}",
                operation.action,
                release.name
            );
        }
    }
}

#[test]
fn an_argument_that_a_release_adds_is_not_sent_to_an_older_one() {
    let (lists, operations) = (action_lists(), operations());
    let mut added = BTreeSet::new();
    for (index, (list, release)) in lists.iter().zip(supported()).enumerate() {
        let profile = profile(&release);
        for operation in &operations {
            let Some(action) = list.actions.get(&operation.action) else { continue };
            let is_added = |argument: &&String| {
                let later = lists[index..].iter().filter_map(|list| list.actions.get(&operation.action));
                !action.arguments.contains(*argument) && later.flat_map(|action| action.arguments.iter()).any(|name| name == *argument)
            };
            for argument in operation.arguments.iter().filter(is_added) {
                // A check's error only names the first argument, but every one of them has to be there.
                let is_named = format!("{:?}", operation.full_requirement).contains(&format!("{argument:?}"));
                let is_sent = profile.check(&operation.full_requirement).is_ok();
                assert!(is_named && !is_sent, "`{argument}` of {} is sent to {}", operation.action, release.name);
                added.insert((operation.action.as_str(), argument.as_str()));
            }
        }
    }
    assert!(added.contains(&("resource_view_create", "id")), "{added:?}");
}

/// Each argument that an operation offers and that a later release of its action no longer has.
fn dropped<'list>(lists: &'list [ActionList], operations: &[Operation]) -> BTreeSet<(&'list str, &'list str)> {
    let offered = |name: &str, argument: &str| {
        operations
            .iter()
            .any(|operation| operation.action == name && operation.arguments.contains(argument))
    };
    let pairs = lists.iter().zip(lists.iter().skip(1));
    let actions = pairs.flat_map(|(older, newer)| older.actions.iter().filter_map(|(name, before)| Some((name, before, newer.actions.get(name)?))));
    actions
        .flat_map(|(name, before, after)| {
            let gone = before.arguments.iter().filter(|argument| !after.arguments.contains(*argument));
            gone.map(move |argument| (name.as_str(), argument.as_str()))
        })
        .filter(|(name, argument)| offered(name, argument))
        .collect()
}

#[test]
fn no_operation_offers_an_argument_that_a_later_release_drops() {
    // From 2.11, CKAN refuses this setting with an error that names it, so nobody can miss it.
    let refused = BTreeSet::from([("config_option_update", "ckan.homepage_style")]);
    assert_eq!(dropped(&action_lists(), &operations()), refused);
}

#[test]
fn an_argument_that_only_the_older_release_has_is_dropped() {
    let mut lists = planted();
    lists.extend(planted());
    let rename = [operation("rename", &["id", "old_id"])];
    assert_eq!(dropped(&lists, &rename), BTreeSet::new());
    lists[1].actions.get_mut("rename").unwrap().arguments.remove("old_id");
    assert_eq!(dropped(&lists, &rename), BTreeSet::from([("rename", "old_id")]));
}

#[test]
fn an_operation_with_every_argument_but_the_excluded_ones_is_complete() {
    let operations = [operation("rename", &["id"]), operation("revise", &["match", "match__name"])];
    assert_eq!(faults(&planted(), &operations, &leaving_out(&[])), BTreeSet::new());
}

#[test]
fn several_operations_of_one_action_cover_its_arguments_together() {
    let operations = [
        operation("rename", &["id"]),
        operation("revise", &["match"]),
        operation("revise", &["match__id"]),
    ];
    assert_eq!(faults(&planted(), &operations, &leaving_out(&[])), BTreeSet::new());
}

/// The operations of the planted release, with the `rename` you give it.
fn with_rename(rename: Operation) -> [Operation; 2] {
    [rename, operation("revise", &["match", "match__name"])]
}

#[test]
fn an_action_without_an_operation_is_a_fault() {
    let found = faults(&planted(), &[operation("rename", &["id"])], &leaving_out(&[]));
    assert_eq!(found, BTreeSet::from([Fault::Missing { action: "revise".to_owned() }]));
}

#[test]
fn an_excluded_action_that_has_an_operation_is_a_fault() {
    let found = faults(&planted(), &with_rename(operation("rename", &["id"])), &leaving_out(&["revise"]));
    assert_eq!(found, BTreeSet::from([Fault::MadeAndExcluded { action: "revise".to_owned() }]));
}

#[test]
fn an_action_no_release_has_is_a_fault() {
    let found = faults(&planted(), &with_rename(operation("rename", &["id"])), &leaving_out(&["vanished"]));
    assert_eq!(found, BTreeSet::from([Fault::NoSuchAction { action: "vanished".to_owned() }]));
}

#[test]
fn an_argument_no_operation_offers_is_a_fault() {
    let operations = [operation("rename", &["id"]), operation("revise", &["match"])];
    let (action, argument) = argument("revise", "match__");
    assert_eq!(
        faults(&planted(), &operations, &leaving_out(&[])),
        BTreeSet::from([Fault::NotOffered { action, argument }])
    );
}

#[test]
fn an_argument_the_action_does_not_have_is_a_fault() {
    let found = faults(&planted(), &with_rename(operation("rename", &["id", "name"])), &leaving_out(&[]));
    let (action, argument) = argument("rename", "name");
    assert_eq!(found, BTreeSet::from([Fault::NoSuchArgument { action, argument }]));
}

#[test]
fn an_argument_the_generator_does_not_find_has_to_be_named_and_offered() {
    let mut excluded = leaving_out(&[]);
    excluded.unlisted.push(ArgumentsOf {
        actions: vec!["rename".to_owned()],
        names: vec!["note".to_owned()],
        reason: "named only in the text of its documentation".to_owned(),
    });
    assert_eq!(
        faults(&planted(), &with_rename(operation("rename", &["id", "note"])), &excluded),
        BTreeSet::new()
    );
    let (action, argument) = argument("rename", "note");
    assert_eq!(
        faults(&planted(), &with_rename(operation("rename", &["id"])), &excluded),
        BTreeSet::from([Fault::NotOffered { action, argument }])
    );
}

#[test]
fn an_excluded_argument_that_an_operation_offers_is_a_fault() {
    let found = faults(&planted(), &with_rename(operation("rename", &["id", "old_id"])), &leaving_out(&[]));
    let (action, argument) = argument("rename", "old_id");
    assert_eq!(found, BTreeSet::from([Fault::OfferedAndExcluded { action, argument }]));
}

#[test]
fn an_exclusion_of_an_argument_no_release_has_is_a_fault() {
    let mut excluded = leaving_out(&[]);
    excluded.arguments[0].names.push("older_id".to_owned());
    let found = faults(&planted(), &with_rename(operation("rename", &["id"])), &excluded);
    let (action, argument) = argument("rename", "older_id");
    assert_eq!(found, BTreeSet::from([Fault::NoSuchArgument { action, argument }]));
}

#[test]
fn an_exclusion_without_a_reason_is_a_fault() {
    let mut excluded = leaving_out(&[]);
    " ".clone_into(&mut excluded.arguments[0].reason);
    let found = faults(&planted(), &with_rename(operation("rename", &["id"])), &excluded);
    assert_eq!(found, BTreeSet::from([Fault::NoReason { name: "old_id".to_owned() }]));
}
