//! Tests that the Shield skill can be read

use asheron_rs::enums::{SkillAdvancementClass, SkillId};
use asheron_rs::messages::s2c::QualitiesPrivateUpdateSkillAC;
use asheron_rs::readers::ACDataType;
use std::io::Cursor;

/// From a retail capture, without the opcode
#[test]
fn shield_can_be_read() {
    let bytes = [0, 0x30, 0, 0, 0, 1, 0, 0, 0];
    let mut reader = Cursor::new(&bytes);
    let update = QualitiesPrivateUpdateSkillAC::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64);
    assert_eq!(update.key, SkillId::Shield);
    assert_eq!(update.value, SkillAdvancementClass::Untrained);
}
