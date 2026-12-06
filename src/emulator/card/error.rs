//! What can go wrong making or reading a card.

use std::{fmt, io};

#[derive(Debug)]
pub enum CardError {
    /// Reading or writing a host file or the image failed.
    Io(io::Error),
    /// A card path that is not absolute, names `.` or `..`, or holds a
    /// character FAT does not allow.
    InvalidPath(String),
    /// The card size is outside what FAT32 on an MBR card can hold.
    UnsupportedSize { size_mib: u32 },
    /// The image has no MBR, or no FAT32 partition in it.
    NoFat32Partition,
    /// A settings file that is not a JSON object.
    InvalidSettings(String),
    /// Writing an image over the image it was made from.
    DestinationIsSource,
}

impl fmt::Display for CardError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "{error}"),
            Self::InvalidPath(path) => write!(formatter, "not a card path: {path:?}"),
            Self::UnsupportedSize { size_mib } => {
                write!(formatter, "a FAT32 card cannot be {size_mib} MiB")
            }
            Self::NoFat32Partition => write!(formatter, "no FAT32 partition in the MBR"),
            Self::InvalidSettings(reason) => write!(formatter, "settings.json: {reason}"),
            Self::DestinationIsSource => {
                write!(
                    formatter,
                    "the card would be written over its own source image"
                )
            }
        }
    }
}

impl std::error::Error for CardError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for CardError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<fatfs::Error<io::Error>> for CardError {
    fn from(error: fatfs::Error<io::Error>) -> Self {
        Self::Io(error.into())
    }
}
