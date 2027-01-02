// SPDX-License-Identifier: LicenseRef-MITNC-1.0
//! The game's music and sample engines behind a `psx_audio::Player`.
//!
//! `psx-audio` owns [`Player`], [`Engine`] and [`Loop`]; the driver engines in
//! `crate::driver` implement `Engine`. XA streams and CD-DA tracks use the `psx-audio`
//! engines directly.

pub use psx_audio::player::{Engine, Loop, Player, XaStream};
