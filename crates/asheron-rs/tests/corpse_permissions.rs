//! Tests for the action that takes back a permission to loot a corpse.

use asheron_rs::enums::GameAction;
use asheron_rs::message::{C2SMessage, GameActionMessage};
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// The retail client sends this for `/permit remove Bob`. The captures of
/// January 2017 have none, so it's from a client in Wine, and only the sequence
/// is made up.
#[test]
fn a_permission_to_loot_a_corpse_is_taken_back() {
    let bytes = [
        0xB1, 0xF7, 0, 0, // opcode
        10, 0, 0, 0, // sequence
        0x1A, 2, 0, 0, // action
        3, 0, b'B', b'o', b'b', 0, 0, 0,
    ];
    assert_eq!(GameAction::CharacterRemovePlayerPermission as u32, 0x021A);

    let mut reader = Cursor::new(&bytes);
    let message = C2SMessage::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64, "not all was read");
    let C2SMessage::OrderedGameAction {
        sequence: 10,
        action: GameActionMessage::CharacterRemovePlayerPermission(removed),
    } = &message
    else {
        panic!("{message:?}");
    };
    assert_eq!(removed.target_name, "Bob");

    let mut written = Vec::new();
    message.write(&mut Cursor::new(&mut written)).unwrap();
    assert_eq!(written, bytes);
}
