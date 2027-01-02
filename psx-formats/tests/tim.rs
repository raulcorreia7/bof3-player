// SPDX-License-Identifier: LicenseRef-MITNC-1.0
//! The standard PS1 TIM file, on a synthetic texture and palette.

use std::fs;

use psx_formats::gfx::tim::{Block, File, Mode};

mod support;

/// A texture of one rectangle: 32x32 words, each holding four 4-bit texels.
fn texture() -> Vec<u16> {
    (0..32u16 * 32).map(|word| word % 16).collect()
}

/// A CLUT row of 16 colors.
fn palette() -> Vec<u16> {
    (0..16u16).map(|color| color | 0x8000).collect()
}

#[test]
fn a_tim_reads_back_what_it_writes() {
    let tim = File { mode: Mode::Four, clut: Some(Block { x: 160, y: 483, width: 16, height: 1, words: palette() }), image: Block { x: 704, y: 256, width: 32, height: 32, words: texture() } };
    let bytes = tim.write();
    assert_eq!(&bytes[..4], &[0x10, 0x00, 0x00, 0x00], "the ID word is 0x10");
    assert_eq!(bytes[4], 0x08, "the flag word names the 4-bit mode and the CLUT");

    let read = File::read(&bytes).expect("the file reads back");
    assert_eq!(read.mode, Mode::Four);
    let clut = read.clut.expect("the CLUT is there");
    assert_eq!((clut.x, clut.y), (160, 483));
    assert_eq!(clut.words, palette());
    assert_eq!((read.image.x, read.image.y), (704, 256));
    assert_eq!(read.image.words, texture());
    assert_eq!(File::read(&bytes).unwrap().write(), bytes, "a read and write cycle is byte-exact");
    let out = support::out_dir("a_tim_reads_back_what_it_writes");
    fs::write(out.join("texture.tim"), &bytes).unwrap();
    fs::write(
        out.join("blocks.json"),
        format!("{{\"mode\":\"4-bit\",\"clut\":{{\"x\":160,\"y\":483,\"words\":{}}},\"image\":{{\"x\":704,\"y\":256,\"words\":{}}}}}", clut.words.len(), read.image.words.len()),
    )
    .unwrap();
}

#[test]
fn truncated_or_mismatched_tim_blocks_are_rejected() {
    // Length field that would overflow 32-bit `at + length` (u32::MAX - 1, even).
    let mut overflow = Vec::new();
    overflow.extend_from_slice(&0x10u32.to_le_bytes());
    overflow.extend_from_slice(&0u32.to_le_bytes());
    overflow.extend_from_slice(&(u32::MAX - 1).to_le_bytes());
    overflow.extend_from_slice(&[0u8; 8]);
    assert!(File::read(&overflow).is_err(), "overflowing block length must fail");

    // Block whose payload has fewer words than width * height.
    let mut mismatch = Vec::new();
    mismatch.extend_from_slice(&0x10u32.to_le_bytes());
    mismatch.extend_from_slice(&2u32.to_le_bytes());
    mismatch.extend_from_slice(&16u32.to_le_bytes()); // 12-byte header + 2 words
    mismatch.extend_from_slice(&0u16.to_le_bytes());
    mismatch.extend_from_slice(&0u16.to_le_bytes());
    mismatch.extend_from_slice(&4u16.to_le_bytes()); // 4x4 = 16 words expected
    mismatch.extend_from_slice(&4u16.to_le_bytes());
    mismatch.extend_from_slice(&[0u8; 4]);
    assert!(File::read(&mismatch).is_err(), "dimension/word-count mismatch must fail");
}

#[test]
fn tim_flags_follow_ps1_spec_cf_bit_3_and_pmd_mask_0x07() {
    for (mode, expected_mode) in [(Mode::Four, 0u8), (Mode::Eight, 1u8), (Mode::Fifteen, 2u8)] {
        let with_clut = File { mode, clut: Some(Block { x: 0, y: 0, width: 16, height: 1, words: palette() }), image: Block { x: 0, y: 0, width: 4, height: 1, words: vec![0; 4] } };
        let bytes = with_clut.write();
        assert_eq!(bytes[4], expected_mode | 0x08, "CF must be bit 3 (0x08) for {mode:?}");
        assert!(File::read(&bytes).unwrap().clut.is_some());

        let no_clut = File { mode, clut: None, image: Block { x: 0, y: 0, width: 4, height: 1, words: vec![0; 4] } };
        let bytes = no_clut.write();
        assert_eq!(bytes[4], expected_mode, "CF must be clear without CLUT for {mode:?}");
        assert!(File::read(&bytes).unwrap().clut.is_none());
    }

    // Flag word 0x10 has CF (bit 3) clear, so it must decode as 4bpp with no CLUT block.
    let mut bit4_set = Vec::new();
    bit4_set.extend_from_slice(&0x10u32.to_le_bytes());
    bit4_set.extend_from_slice(&0x10u32.to_le_bytes());
    bit4_set.extend_from_slice(&16u32.to_le_bytes());
    bit4_set.extend_from_slice(&0u16.to_le_bytes());
    bit4_set.extend_from_slice(&0u16.to_le_bytes());
    bit4_set.extend_from_slice(&2u16.to_le_bytes());
    bit4_set.extend_from_slice(&1u16.to_le_bytes());
    bit4_set.extend_from_slice(&1u16.to_le_bytes());
    bit4_set.extend_from_slice(&2u16.to_le_bytes());
    let parsed = File::read(&bit4_set).expect("bit 4 without bit 3 parses as no-CLUT 4bpp");
    assert_eq!(parsed.mode, Mode::Four);
    assert!(parsed.clut.is_none());
    assert_eq!(parsed.image.words, vec![1, 2]);

    for bad_mode in 4u32..=7 {
        let mut bad = Vec::new();
        bad.extend_from_slice(&0x10u32.to_le_bytes());
        bad.extend_from_slice(&bad_mode.to_le_bytes());
        bad.extend_from_slice(&16u32.to_le_bytes());
        bad.extend_from_slice(&[0u8; 12]);
        assert!(File::read(&bad).is_err(), "PMD mode {bad_mode} must fail");
    }
}
