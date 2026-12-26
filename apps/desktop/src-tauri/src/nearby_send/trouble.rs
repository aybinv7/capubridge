//! Why something did not reach a phone. The window turns the codes into words.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// Sharing is switched off on this computer.
    SharingOff,
    /// The phone is not known here, or no longer lets this computer send.
    NotAllowed,
    /// The phone does not answer: it sleeps, or is on another network.
    Asleep,
    Busy,
    Full,
    /// It answered first and then went away.
    Lost,
    Other(String),
}

impl fmt::Display for Trouble {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SharingOff => "sharing-off",
            Self::NotAllowed => "phone-not-allowed",
            Self::Asleep => "phone-asleep",
            Self::Busy => "phone-busy",
            Self::Full => "phone-full",
            Self::Lost => "phone-lost",
            Self::Other(reason) => reason,
        })
    }
}

impl From<Trouble> for String {
    fn from(trouble: Trouble) -> Self {
        trouble.to_string()
    }
}
