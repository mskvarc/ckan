//! A user as a site returns it.

use crate::model::{
    ApiKey,
    Capacity,
    Dataset,
    EmailHash,
    OtherFields,
    PasswordHash,
    PluginExtras,
    RecordId,
    SecretToken,
    State,
    UserName,
    null::null_as_default,
};
use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

/// A user as a site returns it.
///
/// What you get depends on who asks. The e-mail address and the key are there for the user and for sysadmins. The
/// password hash and the data of plugins are there only for a sysadmin who asks for them. `Debug` shows a placeholder
/// instead of anything that must stay secret.
///
/// To write a user, use a [`UserDraft`](crate::model::UserDraft) or [`UserChanges`](crate::model::UserChanges), which
/// have only the fields you can set. Times are in UTC, and CKAN sends them without an offset.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct User {
    /// The id.
    pub id: RecordId,
    /// The name the user signs in with.
    pub name: UserName,
    /// The full name.
    pub fullname: Option<String>,
    /// The text to show: the full name, or the name if there's no full name.
    pub display_name: String,
    /// What the user says about themselves, in Markdown.
    pub about: Option<String>,
    /// When the account was created. It's `None` when an old database doesn't say.
    pub created: Option<DateTime>,
    /// When the user last did something, or `None` if they never have.
    pub last_active: Option<DateTime>,
    /// The state. An invited user is [`State::Pending`] until their first password is set.
    pub state: State,
    /// Whether the user may do everything on the site.
    #[serde(default, deserialize_with = "null_as_default")]
    pub sysadmin: bool,
    /// Whether the user gets e-mails about what's new on the dashboard.
    #[serde(default, deserialize_with = "null_as_default")]
    pub activity_streams_email_notifications: bool,
    /// The user's picture: its address, the name of an uploaded file, or an empty text.
    pub image_url: Option<String>,
    /// The address of the picture.
    pub image_display_url: Option<String>,
    /// The MD5 hash of the e-mail address, which Gravatar uses to find a picture.
    pub email_hash: EmailHash,
    /// How many datasets the user has created. For the user and for sysadmins, the private ones and the drafts count
    /// too.
    pub number_created_packages: u64,
    /// The user's role in the group or organization they're listed in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capacity: Option<Capacity>,
    /// The e-mail address. Only the user and sysadmins get it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The key the user had before there were tokens. Only the user and sysadmins get it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apikey: Option<ApiKey>,
    /// What the site stores of the password. Only a sysadmin who asks for it gets it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_hash: Option<PasswordHash>,
    /// Data that plugins keep with the user. Only a sysadmin who asks for it gets it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin_extras: Option<PluginExtras>,
    /// How many users follow this one, if you asked for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_followers: Option<u64>,
    /// The datasets the user has created, if you asked for them: at most 50, or fewer when the site has a lower limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub datasets: Option<Vec<Dataset>>,
    /// The token of a new user, if you asked `user_create` for one. CKAN doesn't show it again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<SecretToken>,
    /// The fields that plugins added, in the order the site sent them.
    #[serde(flatten)]
    pub other: OtherFields,
}
