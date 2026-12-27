<!-- Please don't open a pull request for a security vulnerability. Report it privately, as SECURITY.md describes. -->

## Summary

<!-- What the change does and why. If it changes how the crate calls CKAN, name the action and the release. Link the issue it resolves, for example "Closes #12". A new public item, a new dependency or a breaking change needs an agreed issue first. -->

## Checklist

- [ ] The commit messages follow Conventional Commits, in lowercase, with `!` on a breaking change.
- [ ] Every check in CONTRIBUTING.md passes without warnings.
- [ ] New behaviour has tests. A new operation has a test of its request, of the recorded answer of each release, and against the test sites.
- [ ] A change to the public API updates every caller, test and example in this pull request.
- [ ] A new difference between CKAN releases has a test, and is in the documentation of the calls it affects.
