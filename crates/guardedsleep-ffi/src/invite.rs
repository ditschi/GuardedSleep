//! The v4 invite: parsing, building and the "only local" filter.

use guardedsleep_core::invite::{
    InviteError as CoreInviteError, InviteMailbox, build_invite as core_build_invite,
    parse_invite as core_parse_invite,
};

/// Why an invite text was rejected (`guardedsleep_core::invite::InviteError`). Kotlin sees it as
/// `InviteException`.
#[derive(Debug, uniffi::Error)]
pub enum InviteError {
    NotOurCode,
    IncompletePaste,
    Expired,
}

impl std::fmt::Display for InviteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            InviteError::NotOurCode => "not_our_code",
            InviteError::IncompletePaste => "incomplete_paste",
            InviteError::Expired => "expired",
        })
    }
}

impl From<CoreInviteError> for InviteError {
    fn from(e: CoreInviteError) -> Self {
        match e {
            CoreInviteError::NotOurCode => InviteError::NotOurCode,
            CoreInviteError::IncompletePaste => InviteError::IncompletePaste,
            CoreInviteError::Expired => InviteError::Expired,
        }
    }
}

/// A valid, unexpired invite. Holds the pairing key: no `Debug`; never log it or put it into an
/// Intent or Bundle.
#[derive(uniffi::Record)]
pub struct ParsedInvite {
    pub psk: Vec<u8>,
    pub mailboxes: Vec<InviteMailbox>,
    pub expires_at_epoch_s: u64,
}

/// Parses a scanned or pasted v4 invite. `now_epoch_s` is the platform's wall clock in seconds.
/// `allow_dev_loopback` accepts loopback `l:` entries and is for debug builds only.
#[uniffi::export]
pub fn parse_invite(
    text: String,
    now_epoch_s: u64,
    allow_dev_loopback: bool,
) -> Result<ParsedInvite, InviteError> {
    let invite = core_parse_invite(&text, now_epoch_s, allow_dev_loopback)?;
    Ok(ParsedInvite {
        psk: invite.psk().to_vec(),
        mailboxes: invite.mailboxes.clone(),
        expires_at_epoch_s: invite.expires_at_epoch_s,
    })
}

/// Builds the v4 invite text for the QR code and the copy action; applies the size budget's drop
/// order and fails with `NotOurCode` if the protected entries alone do not fit.
#[uniffi::export]
pub fn build_invite(
    psk: Vec<u8>,
    mailboxes: Vec<InviteMailbox>,
    expires_at_epoch_s: u64,
    allow_dev_loopback: bool,
) -> Result<String, InviteError> {
    Ok(core_build_invite(
        &psk,
        &mailboxes,
        expires_at_epoch_s,
        allow_dev_loopback,
    )?)
}

/// "Only same Wi-Fi or my own server" for a new invite: the mailbox set without the relay entries
/// whose host is `project_host`. The same rule the core applies to its own set and to updates.
#[uniffi::export]
pub fn filter_only_local(
    mailboxes: Vec<InviteMailbox>,
    project_host: String,
) -> Vec<InviteMailbox> {
    guardedsleep_core::invite::filter_only_local(&mailboxes, Some(&project_host))
}
