//! Tests that hooks in houses are read and written completely.
//!
//! The messages are from a retail server (Leafcull, January 2017), without the
//! opcode. The ID of the hook's owner is replaced.

use asheron_rs::enums::{HookType, ItemType};
use asheron_rs::messages::s2c::{ItemCreateObject, ItemUpdateObject};
use asheron_rs::readers::ACDataType;
use asheron_rs::types::{ObjectId, OldPublicWeenieDesc, PublicWeenieDesc};
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// A wall hook with bats on it, in a house without an owner, from
/// `pkt_2017-1-20_1484933919_log.pcap`.
const WALL_HOOK: &str = "fb30137911000000019000001000000067013391be5f26433bdf2243b81e7941f304353f0000000000000000f30435bf2b0000345217000200000000010000000000000000000000169100003a0020300400426174730000d625c0200002000015000000010a00000030000000000020410600ffffffff0200000000";
/// A floor hook in a house with an owner, from `pkt_2017-1-26_1485489603_log.pcap`.
const FLOOR_HOOK: &str = "81c1277c11000000818000001400000032017cc24df3a64253450542cdccf0418641983e0000000000000000346b74bf8d0a00020000003f020000000600000000000000000000005c5f00003a0020320a00466c6f6f7220486f6f6bb12dc0200002000015000000010a0000003000000000002041050001000050ffffffff0100000000";

fn bytes(hex: &str) -> Vec<u8> {
    let digits: Vec<u32> = hex.chars().map(|c| c.to_digit(16).unwrap()).collect();
    let pairs = digits.chunks(2);
    pairs.map(|pair| (pair[0] * 16 + pair[1]) as u8).collect()
}

fn read<T: ACDataType>(hex: &str) -> T {
    let bytes = bytes(hex);
    let mut reader = Cursor::new(&bytes);
    let value = T::read(&mut reader).unwrap();
    assert_eq!(
        reader.position(),
        bytes.len() as u64,
        "bytes were left over"
    );
    value
}

fn assert_written_as_read<T: ACDataType + ACWritable>(hex: &str) {
    let mut written = Cursor::new(Vec::new());
    read::<T>(hex).write(&mut written).unwrap();
    assert_eq!(written.into_inner(), bytes(hex));
}

fn assert_holds_everything(hook: &PublicWeenieDesc, name: &str, kind: HookType) {
    assert_eq!(hook.name, name);
    assert_eq!(
        hook.hook_item_types,
        Some(ItemType::from_bits_retain(0xFFFF_FFFF))
    );
    // This comes after the item types, so it's wrong if they have the wrong size
    assert_eq!(hook.hook_type, Some(kind));
}

#[test]
fn a_new_hook_says_what_it_can_hold() {
    let hook = read::<ItemCreateObject>(WALL_HOOK).weenie_description;
    assert_holds_everything(&hook, "Bats", HookType::WALL);
    assert_eq!(hook.owner_id, None);
}

#[test]
fn an_updated_hook_says_what_it_can_hold() {
    let hook = read::<ItemUpdateObject>(FLOOR_HOOK).weenie_desc;
    assert_holds_everything(&hook, "Floor Hook", HookType::FLOOR);
    assert_eq!(hook.owner_id, Some(ObjectId(0x5000_0001)));
}

#[test]
fn hooks_are_written_as_they_were_read() {
    assert_written_as_read::<ItemCreateObject>(WALL_HOOK);
    assert_written_as_read::<ItemUpdateObject>(FLOOR_HOOK);
}

/// No capture has one of these, so the values are made up
#[test]
fn an_old_description_says_what_the_hook_can_hold() {
    // Flags, name, class, icon, type, behavior, hook type, item types, monarch and padding
    const OLD_HOOK: &str =
        "400000300400486f6f6b0000010002000002000015000000020003000080010000500000";
    let hook = read::<OldPublicWeenieDesc>(OLD_HOOK);
    assert_eq!(hook.hook_type, Some(HookType::WALL));
    assert_eq!(
        hook.hook_item_types,
        Some(ItemType::MELEE_WEAPON | ItemType::ARMOR | ItemType::GAMEBOARD)
    );
    assert_eq!(hook.monarch_id, Some(ObjectId(0x5000_0001)));
    assert_written_as_read::<OldPublicWeenieDesc>(OLD_HOOK);
}
