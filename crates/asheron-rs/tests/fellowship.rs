//! Tests that fellowship events have the IDs of the members they're about

use asheron_rs::enums::FellowUpdateType;
use asheron_rs::gameevents::{FellowshipQuit, FellowshipUpdateFellow};
use asheron_rs::readers::ACDataType;
use asheron_rs::types::ObjectId;
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// The layout that retail servers sent, with made-up values
#[test]
fn an_update_starts_with_the_members_id() {
    let mut bytes = Vec::new();
    for value in [0x5000_0002u32, 1, 2, 80, 103, 104, 105, 6, 7, 8, 1] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(b"\x03\0Bob\0\0\0");
    bytes.extend(3u32.to_le_bytes());

    let mut reader = Cursor::new(&bytes);
    let update = FellowshipUpdateFellow::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64);
    assert_eq!(update.object_id, ObjectId(0x5000_0002));
    assert_eq!(update.fellow.level, 80);
    assert_eq!(update.fellow.current_health, 6);
    assert!(update.fellow.share_loot);
    assert_eq!(update.fellow.name, "Bob");
    assert_eq!(update.update_type, FellowUpdateType::UpdateVitals);

    let mut written = Vec::new();
    update.write(&mut Cursor::new(&mut written)).unwrap();
    assert_eq!(written, bytes);
}

#[test]
fn quitting_has_the_members_id() {
    let bytes = 0x5000_0002u32.to_le_bytes();
    let quit = FellowshipQuit::read(&mut Cursor::new(bytes)).unwrap();
    assert_eq!(quit.object_id, ObjectId(0x5000_0002));

    let mut written = Vec::new();
    quit.write(&mut Cursor::new(&mut written)).unwrap();
    assert_eq!(written, bytes);
}
