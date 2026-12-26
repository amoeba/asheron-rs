//! Tests that the descriptions of items are read and written completely.
//!
//! The messages are from a retail server (Leafcull, January 2017), without the
//! opcode. The ID of the character that has the item is replaced.

use asheron_rs::messages::s2c::ItemCreateObject;
use asheron_rs::readers::ACDataType;
use asheron_rs::types::PackedDWORD;
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// 25,000 pyreals, from `pkt_2017-1-13_1484344108_log.pcap`.
const PYREALS: &str = "4c0f23a811000000010002001404000065000000770b0002000000000000000000000000000000000301000018700000060050797265616c11019f224000000010000000a861000001000000a861a86101000050";
/// An Aligned Mana Stone, from the same capture.
const MANA_STONE: &str = "45dda1ad11000000011802001404000065000000140000202b000034b9040002000000000000000000000000000000002c000000907008001200416c69676e6564204d616e612053746f6e650080d6a6d43200080000120000040000060000000800000010000000080000000100010001000050330000000000000000002440";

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
fn items_are_written_as_they_were_read() {
    for item in [PYREALS, MANA_STONE] {
        let mut written = Cursor::new(Vec::new());
        read(item).write(&mut written).unwrap();
        assert_eq!(written.into_inner(), bytes(item));
    }
}
