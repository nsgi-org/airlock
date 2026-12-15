use crate::handshake::VERSION;
use std::{fmt, io};

#[derive(Debug)]
pub enum Error {
    /// The peer closed its end or died.
    Disconnected,
    VersionMismatch {
        peer: String,
    },
    Io(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disconnected => f.write_str("the peer disconnected"),
            Self::VersionMismatch { peer } => {
                write!(f, "the peer speaks IPC version {peer}, not {VERSION}")
            }
            Self::Io(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::BrokenPipe
            | io::ErrorKind::ConnectionReset
            | io::ErrorKind::UnexpectedEof => Self::Disconnected,
            _ => Self::Io(error),
        }
    }
}
