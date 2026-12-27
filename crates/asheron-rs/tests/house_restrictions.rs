//! Tests that the message about who may enter a house is read and written like
//! retail servers sent it: as a message of its own, not as an ordered event.
//! The house and the numbers are from a capture of January 2017, but the player
//! is made up.

use asheron_rs::message::S2CMessage;
use asheron_rs::types::ObjectId;
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

const PLAYER: u32 = 0x5000_0001;

#[test]
fn it_is_a_message_of_its_own() {
    let bytes = [
        // Opcode, sequence and house
        &[0x48, 2, 0, 0, 1, 0x97, 0x30, 0xDE, 0x78][..],
        // Version, private, no monarch
        &[2, 0, 0, 0x10, 0, 0, 0, 0, 0, 0, 0, 0],
        // One player, in a table with 768 buckets, who can use the storage too
        &[1, 0, 0, 3],
        &PLAYER.to_le_bytes(),
        &[1, 0, 0, 0],
    ]
    .concat();

    let mut reader = Cursor::new(&bytes);
    let message = S2CMessage::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64, "not all was read");
    let S2CMessage::HouseUpdateRestrictions(update) = &message else {
        panic!("{message:?}");
    };
    assert_eq!(update.sequence, 1);
    assert_eq!(update.sender_id, ObjectId(0x78DE_3097));
    assert_eq!(update.restrictions.flags, 0);
    assert_eq!(update.restrictions.monarch_id, ObjectId(0));
    let players = &update.restrictions.permissions.table;
    assert_eq!(players.len(), 1);
    assert_eq!(players.get(&ObjectId(PLAYER)), Some(&1));

    let mut written = Vec::new();
    message.write(&mut Cursor::new(&mut written)).unwrap();
    assert_eq!(written, bytes);
}
