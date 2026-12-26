//! Tests that the descriptions of items are read and written completely.
//!
//! The messages are from a retail server (Leafcull, January 2017), without the
//! opcode. The ID of the character that has the item is replaced.

use asheron_rs::enums::CombatUse;
use asheron_rs::messages::s2c::ItemCreateObject;
use asheron_rs::readers::ACDataType;
use asheron_rs::types::{OldPublicWeenieDesc, PackedDWORD};
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// 25,000 pyreals, from `pkt_2017-1-13_1484344108_log.pcap`.
const PYREALS: &str = "4c0f23a811000000010002001404000065000000770b0002000000000000000000000000000000000301000018700000060050797265616c11019f224000000010000000a861000001000000a861a86101000050";
/// An Aligned Mana Stone, from the same capture.
const MANA_STONE: &str = "45dda1ad11000000011802001404000065000000140000202b000034b9040002000000000000000000000000000000002c000000907008001200416c69676e6564204d616e612053746f6e650080d6a6d43200080000120000040000060000000800000010000000080000000100010001000050330000000000000000002440";
/// Arrows on the ground, from `pkt_2017-1-24_1485240095_log.pcap`.
const ARROWS: &str = "1d8c74ae11010001ef0bf30b0000009f02000000059b020048070200340000003101bd0237d74442787c9fc2ca958bc0cfd44fbf0000000000000080127915bf140000202b000034fd0400020000803f000000000427c0c129fa0041088e7ebf0000000000000000000000000000000036e400009833211005004172726f7700008095bcd81a000100001000000000000100010000000100000040000000030100e803000080000500020000";
/// A two-handed sword, from `pkt_2017-1-18_1484776198_log.pcap`.
const SHASHQA: &str = "98b040ae11010101251a6c1d0000000c270c27000080b342011802001404000065000000140000202b000034f818000201000000000000000000000000000000010000009842219107005368617368716100000000806ba000805e6a0100000012000000b44a0000010000000100000005010000500000000200001041940102003b000000000000";

fn bytes(hex: &str) -> Vec<u8> {
    let digits: Vec<u32> = hex.chars().map(|c| c.to_digit(16).unwrap()).collect();
    let pairs = digits.chunks(2);
    pairs.map(|pair| (pair[0] * 16 + pair[1]) as u8).collect()
}

fn read(hex: &str) -> ItemCreateObject {
    let bytes = bytes(hex);
    let mut reader = Cursor::new(&bytes);
    let object = ItemCreateObject::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64);
    object
}

#[test]
fn an_item_has_its_class_and_icon() {
    let pyreals = read(PYREALS).weenie_description;
    assert_eq!(pyreals.name, "Pyreal");
    assert_eq!(pyreals.weenie_class_id, PackedDWORD(273));
    assert_eq!(pyreals.icon, PackedDWORD(0x229F));
    assert_eq!(pyreals.stack_size, Some(25_000));
}

#[test]
fn a_class_that_needs_four_bytes_is_read() {
    let stone = read(MANA_STONE).weenie_description;
    assert_eq!(stone.weenie_class_id, PackedDWORD(42_710));
}

#[test]
fn an_item_says_how_it_is_used_in_combat() {
    for (item, name, expected) in [
        (ARROWS, "Arrow", CombatUse::Ammo),
        (SHASHQA, "Shashqa", CombatUse::TwoHanded),
    ] {
        // The server wrote some small numbers of the sword in 4 bytes where 2 do, so
        // its bytes can't be compared.
        let mut written = Cursor::new(Vec::new());
        read(item).write(&mut written).unwrap();
        written.set_position(0);
        let written = ItemCreateObject::read(&mut written).unwrap();
        for description in [read(item).weenie_description, written.weenie_description] {
            assert_eq!(description.name, name);
            assert_eq!(description.combat_use.as_ref(), Some(&expected));
        }
    }
    assert_eq!(read(PYREALS).weenie_description.combat_use, None);
}

/// No capture has one of these, so the values are made up
#[test]
fn an_old_description_says_how_the_item_is_used_in_combat() {
    // Flags, name, class, icon, type, behavior, and 3 for ammo with its padding
    let expected = bytes("0002000005004172726f770001000200000100000000000003000000");
    let mut reader = Cursor::new(&expected);
    let description = OldPublicWeenieDesc::read(&mut reader).unwrap();
    assert_eq!(reader.position(), expected.len() as u64);
    assert_eq!(description.combat_use, Some(CombatUse::Ammo));

    let mut written = Cursor::new(Vec::new());
    description.write(&mut written).unwrap();
    assert_eq!(written.into_inner(), expected);
}

#[test]
fn items_are_written_as_they_were_read() {
    for item in [PYREALS, MANA_STONE, ARROWS] {
        let mut written = Cursor::new(Vec::new());
        read(item).write(&mut written).unwrap();
        assert_eq!(written.into_inner(), bytes(item));
    }
}
