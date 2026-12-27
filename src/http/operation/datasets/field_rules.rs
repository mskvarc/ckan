//! Which fields of a dataset a revision removes, and which it returns.

use crate::model::FieldPath;
use serde::{Serialize, Serializer, ser::Error};

/// The last step of a path that leads to everything at its level.
const EVERYTHING: &str = "*";
/// What CKAN puts between the steps of a path.
const SEPARATOR: &str = "__";

/// Which fields are kept and which are removed. The first rule that applies to a field, or to something the field is
/// in, decides.
///
/// CKAN reads a list of patterns, and a pattern that keeps a field only wins over one that removes something at the
/// same level: `+resources__0` does nothing against `-*`, which removes the whole list. So a rule that removes
/// something is written together with whatever an earlier rule keeps inside it: every place on the way down to that is
/// kept, and then everything else in those places is removed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct FieldRules(Vec<Rule>);

/// What happens to the fields a path leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Rule {
    /// They stay.
    Keep(FieldPath),
    /// They go.
    Remove(FieldPath),
}

impl Rule {
    /// What the rule is about.
    const fn path(&self) -> &FieldPath {
        match self {
            Self::Keep(path) | Self::Remove(path) => path,
        }
    }
}

/// A path, split into its steps.
type Steps<'p> = Vec<&'p str>;

/// Splits a path into its steps.
fn steps(path: &FieldPath) -> Steps<'_> {
    path.as_str().split(SEPARATOR).collect()
}

/// Whether `wide` leads to the same thing as `narrow`, or to something that contains it.
fn covers(wide: &[&str], narrow: &[&str]) -> bool {
    wide.len() <= narrow.len() && wide.iter().zip(narrow).all(|(wide, narrow)| wide == narrow || *wide == EVERYTHING)
}

/// The places on the way from what `removed` leads to down to what's `kept` inside it, the ones further up first.
fn places_between<'p>(removed: &[&'p str], kept: &[Steps<'p>]) -> Vec<Steps<'p>> {
    let is_kept_with_another = |path: &Steps<'p>| kept.iter().any(|other| other != path && other.len() >= removed.len() && covers(other, path));
    let below = kept
        .iter()
        .filter(|path| path.len() > removed.len() && covers(removed, path) && !is_kept_with_another(path));
    let mut places: Vec<Steps<'p>> = below.flat_map(|path| (removed.len()..path.len()).map(|end| path[..end].to_vec())).collect();
    places.sort_by(|one, other| one.len().cmp(&other.len()).then_with(|| one.cmp(other)));
    places.dedup();
    places
}

impl FieldRules {
    /// The rules that keep `fields` of the dataset under `place`, and nothing else.
    pub(super) fn only<'f>(place: &str, fields: impl IntoIterator<Item = &'f FieldPath>) -> FieldRules {
        let place = FieldPath::from(place);
        let mut rules = FieldRules::default();
        for field in fields {
            rules.keep(place.field(field.as_str()));
        }
        rules.remove(place.all());
        rules
    }

    /// Adds a rule that keeps what `path` leads to.
    pub(super) fn keep(&mut self, path: FieldPath) {
        self.0.push(Rule::Keep(path));
    }

    /// Adds a rule that removes what `path` leads to.
    pub(super) fn remove(&mut self, path: FieldPath) {
        self.0.push(Rule::Remove(path));
    }

    /// Whether there are no rules.
    pub(super) const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The first path with more steps after one that means everything at its level.
    fn beyond_everything(&self) -> Option<&FieldPath> {
        self.0.iter().map(Rule::path).find(|path| {
            let steps = steps(path);
            steps.iter().rev().skip(1).any(|step| *step == EVERYTHING)
        })
    }

    /// The rules the way CKAN reads them.
    fn patterns(&self) -> Vec<String> {
        let mut patterns = Vec::new();
        let mut kept: Vec<Steps<'_>> = Vec::new();
        for rule in &self.0 {
            match rule {
                Rule::Keep(path) => {
                    patterns.push(format!("+{path}"));
                    kept.push(steps(path));
                }
                Rule::Remove(path) if kept.iter().any(|kept| covers(kept, &steps(path))) => {}
                Rule::Remove(path) => {
                    let places: Vec<String> = places_between(&steps(path), &kept).iter().map(|place| place.join(SEPARATOR)).collect();
                    patterns.extend(places.iter().map(|place| format!("+{place}")));
                    // What's further down comes first, because CKAN doesn't look inside something it has already
                    // removed.
                    patterns.extend(places.iter().rev().map(|place| format!("-{place}{SEPARATOR}{EVERYTHING}")));
                    patterns.push(format!("-{path}"));
                }
            }
        }
        patterns
    }
}

// No derive can write the rules as patterns, or refuse one.
impl Serialize for FieldRules {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.beyond_everything() {
            // CKAN doesn't read what comes after it, so it would remove or keep everything at that level as a whole.
            Some(path) => Err(S::Error::custom(format_args!(
                "`{path}` goes on after `{EVERYTHING}`, which has to be its last step"
            ))),
            None => serializer.collect_seq(self.patterns()),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::http::operation::datasets::field_rules::FieldRules;

    /// The patterns for some rules, each given as a path after `+` or `-`.
    fn patterns(rules: &[&str]) -> Vec<String> {
        let mut written = FieldRules::default();
        for rule in rules {
            match rule.split_at(1) {
                ("+", path) => written.keep(path.into()),
                (_, path) => written.remove(path.into()),
            }
        }
        written.patterns()
    }

    #[test]
    fn rules_of_one_level_are_written_as_they_are() {
        for rules in [
            &["+title", "+resources", "-*"][..],
            &["-notes", "-resources__0"],
            &["+resources__0__id", "-title"],
            &["-resources__1", "+resources", "-*"],
        ] {
            assert_eq!(patterns(rules), rules);
        }
    }

    #[test]
    fn what_is_kept_further_down_keeps_the_way_to_it_and_nothing_beside_it() {
        assert_eq!(patterns(&["+resources__0", "-*"]), ["+resources__0", "+resources", "-resources__*", "-*"]);
        assert_eq!(
            patterns(&["+resources__0__id", "+title", "-*"]),
            [
                "+resources__0__id",
                "+title",
                "+resources",
                "+resources__0",
                "-resources__0__*",
                "-resources__*",
                "-*"
            ]
        );
        assert_eq!(
            patterns(&["+resources__0__id", "-resources__0"]),
            ["+resources__0__id", "+resources__0", "-resources__0__*", "-resources__0"]
        );
        assert_eq!(patterns(&["+a__b", "+a__c", "-a"]), ["+a__b", "+a__c", "+a", "-a__*", "-a"]);
    }

    #[test]
    fn what_is_kept_as_a_whole_loses_nothing() {
        assert_eq!(patterns(&["+resources", "+resources__0__id", "-*"]), ["+resources", "+resources__0__id", "-*"]);
        assert_eq!(patterns(&["+resources", "-resources__0"]), ["+resources"]);
        assert_eq!(
            patterns(&["+resources__*", "+resources__0__id", "-*"]),
            ["+resources__*", "+resources__0__id", "+resources", "-resources__*", "-*"]
        );
    }

    #[test]
    fn a_path_that_goes_on_after_everything_is_refused() {
        for (rules, refused) in [(["-resources__*__hash"], true), (["-resources__*"], false), (["-*"], false), (["+*__id"], true)] {
            let mut written = FieldRules::default();
            for rule in rules {
                written.remove(rule[1..].into());
            }
            assert_eq!(serde_json::to_string(&written).is_err(), refused, "{rules:?}");
        }
    }
}
