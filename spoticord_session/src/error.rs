use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    /// The user executed an action inside of a channel that is not supported
    #[error("The specified channel is invalid for this operation")]
    InvalidChannel,

    /// Generic authentication failure
    #[error("Authentication failed")]
    AuthenticationFailed,

    /// Cannot perform this action on an active session
    #[error("Cannot perform this action on an active session")]
    AlreadyActive,

    #[error(transparent)]
    Serenity(Box<serenity::Error>),

    #[error(transparent)]
    JoinError(#[from] songbird::error::JoinError),

    #[error(transparent)]
    Librespot(#[from] librespot::core::Error),
}

impl From<serenity::Error> for Error {
    fn from(why: serenity::Error) -> Self {
        Self::Serenity(Box::new(why))
    }
}

pub type Result<T> = ::core::result::Result<T, Error>;
