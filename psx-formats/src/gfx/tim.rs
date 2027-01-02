// SPDX-License-Identifier: LicenseRef-MITNC-1.0
//! The standard PS1 TIM file: a CLUT and an image, ready for the GPU.
//!
//! A TIM file is a header of two words and up to two blocks of frame buffer
//! data. The header's ID word is `0x10` with a version of zero, and the flag
//! word names the pixel mode (4-bit, 8-bit or 15-bit direct color) and
//! whether a CLUT block follows. Each block is a length, the frame buffer
//! position, the size and the words themselves; the words are the frame
//! buffer's own 16-bit units, so a texture's VRAM words are a TIM's image data
//! unchanged.
//!
//! The layout is the one in Sony's *File Formats* manual, chapter 3 ("TIM:
//! Screen Image Data"): every item is a 32-bit word in little endian, the
//! 4-bit mode holds four pixels per word with the leftmost pixel in the low
//! nibble, and the 8-bit mode holds two.
//!
//! A TIM is what a raw VRAM upload and a raw CLUT block make when they are
//! read together; [`write`] builds that file.

use crate::error::{Error, Result};

/// The ID word of a TIM file: `0x10` with a version of zero.
pub const ID: u32 = 0x10;

/// The pixel mode of a TIM file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    /// 4-bit CLUT: four pixels per word, sixteen colors.
    Four,
    /// 8-bit CLUT: two pixels per word, 256 colors.
    Eight,
    /// 15-bit direct color: one pixel per word.
    Fifteen,
}

impl Mode {
    /// The mode's value in the flag word.
    pub fn value(self) -> u32 {
        match self {
            Mode::Four => 0,
            Mode::Eight => 1,
            Mode::Fifteen => 2,
        }
    }

    /// The mode the flag word names.
    pub fn of_value(value: u32) -> Option<Self> {
        match value {
            0 => Some(Mode::Four),
            1 => Some(Mode::Eight),
            2 => Some(Mode::Fifteen),
            _ => None,
        }
    }
}

/// A block of frame buffer words: a CLUT or an image.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Block {
    /// The frame buffer x coordinate, in pixels.
    pub x: u16,
    /// The frame buffer y coordinate, in rows.
    pub y: u16,
    /// The width in 16-bit units.
    pub width: u16,
    /// The height in rows.
    pub height: u16,
    /// The words, row-major.
    pub words: Vec<u16>,
}

impl Block {
    /// The block's bytes: the length, the position, the size and the words.
    fn write(&self, out: &mut Vec<u8>) {
        let length = (12 + self.words.len() * 2) as u32;
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&self.x.to_le_bytes());
        out.extend_from_slice(&self.y.to_le_bytes());
        out.extend_from_slice(&self.width.to_le_bytes());
        out.extend_from_slice(&self.height.to_le_bytes());
        for word in &self.words {
            out.extend_from_slice(&word.to_le_bytes());
        }
    }

    /// The block at `at` in `bytes`, and the offset after it.
    fn read(bytes: &[u8], at: usize) -> Result<(Self, usize)> {
        let header_end = at.checked_add(12).ok_or_else(|| Error::Tim("the block runs past the file".into()))?;
        let header = bytes.get(at..header_end).ok_or_else(|| Error::Tim("the block runs past the file".into()))?;
        let length = u32::from_le_bytes(header[0..4].try_into().unwrap()) as usize;
        if length < 12 || !length.is_multiple_of(2) {
            return Err(Error::Tim(format!("a block of {length} bytes is not a whole number of words")));
        }
        let end = at.checked_add(length).ok_or_else(|| Error::Tim("the block length overflows".into()))?;
        let data = bytes.get(header_end..end).ok_or_else(|| Error::Tim("the block runs past the file".into()))?;
        let x = u16::from_le_bytes(header[4..6].try_into().unwrap());
        let y = u16::from_le_bytes(header[6..8].try_into().unwrap());
        let width = u16::from_le_bytes(header[8..10].try_into().unwrap());
        let height = u16::from_le_bytes(header[10..12].try_into().unwrap());
        let expected = usize::from(width).checked_mul(usize::from(height)).ok_or_else(|| Error::Tim("the block dimensions overflow".into()))?;
        let words: Vec<u16> = data.as_chunks::<2>().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
        if words.len() != expected {
            return Err(Error::Tim(format!("block has {} words, expected {width}x{height} ({expected})", words.len())));
        }
        Ok((Self { x, y, width, height, words }, end))
    }
}

/// A TIM file: a CLUT and an image.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct File {
    /// The pixel mode.
    pub mode: Mode,
    /// The CLUT block, when the file has one.
    pub clut: Option<Block>,
    /// The image block.
    pub image: Block,
}

impl File {
    /// The TIM file's bytes.
    pub fn write(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&ID.to_le_bytes());
        let flags = self.mode.value() | (u32::from(self.clut.is_some()) << 3);
        out.extend_from_slice(&flags.to_le_bytes());
        if let Some(clut) = &self.clut {
            clut.write(&mut out);
        }
        self.image.write(&mut out);
        out
    }

    /// Reads a TIM file: the magic, the flags, the block sizes and the words.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        let header = bytes.get(..8).ok_or_else(|| Error::Tim("the file is shorter than the header".into()))?;
        let id = u32::from_le_bytes(header[0..4].try_into().unwrap());
        if id != ID {
            return Err(Error::Tim(format!("not a TIM file (the ID word is {id:#010x})")));
        }
        let flags = u32::from_le_bytes(header[4..8].try_into().unwrap());
        let mode = Mode::of_value(flags & 0x07).ok_or_else(|| Error::Tim(format!("a pixel mode of {} is not one this codec reads", flags & 0x07)))?;
        let mut at = 8;
        let clut = if flags & 0x08 != 0 {
            let (block, next) = Block::read(bytes, at)?;
            at = next;
            Some(block)
        } else {
            None
        };
        let (image, _) = Block::read(bytes, at)?;
        Ok(Self { mode, clut, image })
    }

    /// Decodes the image block into tightly packed RGBA8888 pixels using `clut_row` for indexed modes.
    #[cfg(feature = "std")]
    pub fn decode_rgba8(&self, clut_row: usize) -> (u32, u32, Vec<u8>) {
        let height = u32::from(self.image.height);
        let (width, rgba) = match self.mode {
            Mode::Four | Mode::Eight => {
                let bits = if self.mode == Mode::Four { 4 } else { 8 };
                let pixels_per_word = 16 / bits;
                let mask = (1u16 << bits) - 1;
                let clut = self.clut.as_ref().expect("indexed TIM has CLUT");
                let row_start = clut_row * usize::from(clut.width);
                let width = u32::from(self.image.width) * pixels_per_word as u32;
                let mut out = Vec::with_capacity((width * height * 4) as usize);
                for &word in &self.image.words {
                    for lane in 0..pixels_per_word {
                        let idx = usize::from((word >> (lane * bits)) & mask);
                        out.extend_from_slice(&super::clut::word_to_view(clut.words[row_start + idx]));
                    }
                }
                (width, out)
            }
            Mode::Fifteen => {
                let width = u32::from(self.image.width);
                let mut out = Vec::with_capacity((width * height * 4) as usize);
                for &word in &self.image.words {
                    out.extend_from_slice(&super::clut::word_to_view(word));
                }
                (width, out)
            }
        };
        (width, height, rgba)
    }
}
