// SPDX-License-Identifier: MIT
//! The terminal player's 24-bit colors for the spectrum and the loop span, as `0xRRGGBB` values.
/// The spectrum's gradient by height, foot to top: cool blue, violet, then a warm pink at full
/// level. Every stop reads on the dark surfaces and on a light terminal.
pub const SPECTRUM: [u32; 3] = [0x1e88e5, 0x8e5cf0, 0xf0507f];
/// The peak caps above the spectrum's bars: a bright amber that stands apart from the gradient.
pub const SPECTRUM_PEAK: u32 = 0xffa31a;
/// The spectrum's tint while the music sits in the bass.
pub const SPECTRUM_WARM: u32 = 0xff7a45;
/// The spectrum's tint while the music sits in the treble.
pub const SPECTRUM_COOL: u32 = 0x2fd5e8;
/// The shaded span of a track's loop window on the progress bar: a dim tint of the accent.
pub const LOOP_BAND: u32 = 0x184051;
/// The thin markers at the start and end of the loop window.
pub const LOOP_MARK: u32 = 0x3dc3e6;
/// The loop span over the played part of the bar: a dark teal, so the fill stays readable under it.
pub const LOOP_BAND_PLAYED: u32 = 0x0a6178;
/// The loop markers over the played part of the bar: light, against the fill and the band.
pub const LOOP_MARK_PLAYED: u32 = 0xe5e5e5;

/// The spectrum's color at `height`, from `0.0` (the foot of a bar) to `1.0` (full level).
#[must_use]
pub fn spectrum_at(height: f32) -> u32 {
    let at = height.clamp(0.0, 1.0) * (SPECTRUM.len() - 1) as f32;
    let low = (at as usize).min(SPECTRUM.len() - 2);
    mix(SPECTRUM[low], SPECTRUM[low + 1], at - low as f32)
}

/// The color `t` of the way from `a` to `b`, channel by channel.
#[must_use]
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |out, shift| {
        let (from, to) = (((a >> shift) & 0xff) as f32, ((b >> shift) & 0xff) as f32);
        out | ((from + (to - from) * t).round() as u32) << shift
    })
}
