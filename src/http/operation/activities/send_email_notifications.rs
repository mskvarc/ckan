//! `send_email_notifications`: e-mails about what is new.

use crate::http::operation::activities::activity;

operation! {
    /// Sends an e-mail to every user who wants one and has something new in their dashboard.
    ///
    /// Calls the `send_email_notifications` action, which only a sysadmin may use. CKAN doesn't send any e-mails by
    /// itself, so something has to call this from time to time. CKAN refuses the call when the site has these e-mails
    /// turned off.
    ///
    /// If somebody deletes a user while it's running, CKAN answers with an `Authorization` error, and some users
    /// haven't got their e-mail. The next call sends it to them.
    ///
    /// ```
    /// use ckan::http::operation::SendEmailNotifications;
    ///
    /// let send = SendEmailNotifications::builder().build();
    /// # let _ = send;
    /// ```
    SendEmailNotifications, SendEmailNotificationsBuilder: "send_email_notifications" -> ();
    requirement |_call| activity();
}
