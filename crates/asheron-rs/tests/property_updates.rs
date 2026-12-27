//! Tests that updates of an object's properties are read and written like
//! retail servers sent them. The bytes are from captures of January 2017.

use asheron_rs::enums::{PropertyFloat, PropertyString};
use asheron_rs::messages::s2c::{
    QualitiesPrivateUpdateFloat, QualitiesUpdateFloat, QualitiesUpdateString,
};
use asheron_rs::readers::ACDataType;
use asheron_rs::types::ObjectId;
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// Reads all of a message after its opcode, and checks that it's written as it
/// was read
fn read<T: ACDataType + ACWritable>(message: &[u8]) -> T {
    let mut reader = Cursor::new(message);
    reader.set_position(4);
    let update = T::read(&mut reader).unwrap();
    assert_eq!(reader.position(), message.len() as u64, "not all was read");

    let mut written = message[..4].to_vec();
    let mut writer = Cursor::new(&mut written);
    writer.set_position(4);
    update.write(&mut writer).unwrap();
    assert_eq!(written, message);
    update
}

/// Other updates of objects have them the other way round.
#[test]
fn an_updated_string_has_the_property_before_the_object() {
    let mut message = vec![
        0xD6, 2, 0, 0, // opcode
        0, // sequence
        0x34, 0, 0, 0, // property
        0xEF, 0xCB, 0xEC, 0xD7, // object
        0, 0, 0, // up to 4 bytes
        17, 0, // length of the string
    ];
    message.extend(b"Core Helm Plating\0");
    let update: QualitiesUpdateString = read(&message);
    assert_eq!(update.key, PropertyString::GearPlatingName);
    assert_eq!(update.object_id, ObjectId(0xD7EC_CBEF));
    assert_eq!(update.value, "Core Helm Plating");
}

#[test]
fn an_updated_float_has_8_bytes() {
    let update: QualitiesUpdateFloat = read(&[
        0xD4, 2, 0, 0, // opcode
        0, // sequence
        0x7B, 0x31, 0xF8, 0x9D, // object
        0x8A, 0, 0, 0, // property
        0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0xFB, 0x3F,
    ]);
    assert_eq!(update.object_id, ObjectId(0x9DF8_317B));
    assert_eq!(update.key, PropertyFloat::SlayerDamageBonus);
    assert_eq!(update.value, 1.7);
}

#[test]
fn an_updated_float_of_the_player_has_8_bytes() {
    let update: QualitiesPrivateUpdateFloat = read(&[
        0xD3, 2, 0, 0, // opcode
        0, // sequence
        0xAB, 0, 0, 0, // property
        0, 0, 0, 0, 0, 0, 0xF0, 0x3F,
    ]);
    assert_eq!(update.key, PropertyFloat::WeaponAuraManaConv);
    assert_eq!(update.value, 1.0);
}
