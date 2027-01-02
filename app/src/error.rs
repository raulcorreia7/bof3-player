// SPDX-License-Identifier: LicenseRef-MITNC-1.0
//! Typed errors for the player binaries and UI controllers.

use std::path::PathBuf;

/// Why a player operation failed.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Core audio library error.
    #[error("{0}")]
    Library(#[from] bof3player::Error),
    /// Names file read or parse error.
    #[error("{0}")]
    Names(#[from] bof3player::names::Error),
    /// Export startup error.
    #[error("{0}")]
    Save(#[from] bof3player::save::Error),
    /// Offline render error.
    #[error("{0}")]
    Render(#[from] bof3player::render::Error),
    /// Filesystem or terminal I/O error.
    #[error("{0}")]
    Io(#[from] std::io::Error),
    /// Audio file or export format error with path context.
    #[error("{}: {detail}", path.display())]
    File {
        /// Offending file path.
        path: PathBuf,
        /// Human-readable reason.
        detail: String,
    },
    /// Audio output device could not be opened.
    #[error("{0}")]
    Device(String),
    /// Requested item or format was not found or invalid.
    #[error("{0}")]
    Invalid(String),
    /// Audio data discovery or library open failed.
    #[error("{0}")]
    Discovery(String),
}

impl Error {
    /// Wrap a path-scoped failure.
    pub fn file(path: impl Into<PathBuf>, detail: impl Into<String>) -> Self {
        Self::File { path: path.into(), detail: detail.into() }
    }
}

/// Result alias for `bof3player-app`.
pub type Result<T> = std::result::Result<T, Error>;
