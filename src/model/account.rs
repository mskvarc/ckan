//! What a sysadmin or a user can switch on and off for an account.

use serde::Serialize;

/// Whether a user is a sysadmin, who may do everything on the site.
///
/// The enum is exhaustive: a user either is one or isn't.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(into = "bool")]
pub enum SysadminRights {
    /// The user becomes a sysadmin.
    Granted,
    /// The user stops being one.
    Revoked,
}

// No derive can convert this to a yes or no.
impl From<SysadminRights> for bool {
    fn from(rights: SysadminRights) -> bool {
        match rights {
            SysadminRights::Granted => true,
            SysadminRights::Revoked => false,
        }
    }
}

/// Whether a user gets e-mails about what's new on the dashboard.
///
/// The enum is exhaustive: a user either gets them or doesn't.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(into = "bool")]
pub enum ActivityEmails {
    /// The site sends them, if it's set up to.
    On,
    /// The site doesn't send any.
    Off,
}

// No derive can convert this to a yes or no.
impl From<ActivityEmails> for bool {
    fn from(emails: ActivityEmails) -> bool {
        match emails {
            ActivityEmails::On => true,
            ActivityEmails::Off => false,
        }
    }
}
