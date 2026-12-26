//! Tests that the messages about hits are read and written like retail servers send them

use asheron_rs::enums::{AttackConditionsMask, DamageLocation, DamageType};
use asheron_rs::gameevents::{
    CombatHandleAttackerNotificationEvent, CombatHandleDefenderNotificationEvent,
};
use asheron_rs::readers::ACDataType;
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// "Drudge" with its length and no padding
const NAME: &[u8] = b"\x06\0Drudge";
/// 1786 of 52390 health, from a retail capture
const PERCENT: [u8; 8] = [0x9D, 0xEE, 0xE0, 0x88, 0x4E, 0x74, 0xA1, 0x3F];

fn words(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}

/// Reads all of a message, and checks that it's written as it was read
fn read<T: ACDataType + ACWritable>(data: &[u8]) -> T {
    let mut reader = Cursor::new(data);
    let message = T::read(&mut reader).unwrap();
    assert_eq!(reader.position() as usize, data.len(), "bytes read");
    let mut writer = Cursor::new(Vec::new());
    message.write(&mut writer).unwrap();
    assert_eq!(writer.into_inner(), data);
    message
}

#[test]
fn a_hit_on_a_target_is_read_completely() {
    // Damage, critical hit, and conditions in 8 bytes
    let data = [NAME, &words(&[1]), &PERCENT, &words(&[1786, 1, 4, 0])].concat();
    let hit: CombatHandleAttackerNotificationEvent = read(&data);

    assert_eq!(hit.defender_name, "Drudge");
    assert_eq!(hit.type_, DamageType::SLASHING);
    assert_eq!(hit.damage_percent, 1786.0 / 52390.0);
    assert_eq!(hit.damage, 1786);
    assert!(hit.critical);
    assert_eq!(hit.attack_conditions, AttackConditionsMask::SNEAK_ATTACK);
}

#[test]
fn a_hit_by_an_attacker_is_read_completely() {
    // Damage, location, critical hit, and conditions in 8 bytes
    let data = [NAME, &words(&[1]), &PERCENT, &words(&[1786, 2, 0, 8, 0])].concat();
    let hit: CombatHandleDefenderNotificationEvent = read(&data);

    assert_eq!(hit.attacker_name, "Drudge");
    assert_eq!(hit.type_, DamageType::SLASHING);
    assert_eq!(hit.damage_percent, 1786.0 / 52390.0);
    assert_eq!(hit.damage, 1786);
    assert_eq!(hit.location, DamageLocation::Abdomen);
    assert!(!hit.critical);
    assert_eq!(hit.attack_conditions, AttackConditionsMask::OVERPOWER);
}
