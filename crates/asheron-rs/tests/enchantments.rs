//! Tests that enchantments are read and written like retail servers sent them.
//! The bytes are from captures of January 2017, but the player is made up.

use asheron_rs::enums::{EquipmentSet, SpellCategory};
use asheron_rs::gameevents::MagicUpdateEnchantment;
use asheron_rs::readers::ACDataType;
use asheron_rs::types::{Enchantment, ObjectId, SpellId};
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// Reads all of an update, and checks that it's written as it was read
fn read(parts: &[&[u8]]) -> Enchantment {
    let bytes = parts.concat();
    let mut reader = Cursor::new(&bytes);
    let update = MagicUpdateEnchantment::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64, "not all was read");
    let mut written = Vec::new();
    update.write(&mut Cursor::new(&mut written)).unwrap();
    assert_eq!(written, bytes);
    update.enchantment
}

#[test]
fn a_spell_of_an_equipment_set_has_its_category_and_set() {
    let enchantment = read(&[
        // Spell and layer, category, whether there's a set, power
        &[0xFD, 0x12, 1, 0, 0x28, 2, 1, 0, 4, 0, 0, 0],
        // Start, and a duration of -1
        &[0; 8],
        &[0, 0, 0, 0, 0, 0, 0xF0, 0xBF],
        // The item that it's from, and how it degrades
        &[0x62, 0x90, 0xEE, 0xB4, 0, 0, 0, 0, 0, 0x80, 0x26, 0xC4],
        &[0xA8, 0x79, 0x1B, 0xB5, 0x7D, 0xFF, 0xBF, 0xC1],
        // What it changes, and the set
        &[0x10, 0x90, 0, 2, 6, 0, 0, 0, 0, 0, 0xA0, 0x41],
        &[0x10, 0, 0, 0],
    ]);

    assert_eq!(enchantment.id.id, SpellId(0x12FD));
    assert_eq!(enchantment.spell_category as u16, 0x228);
    assert_eq!(enchantment.has_equipment_set, 1);
    assert_eq!(enchantment.power_level, 4);
    assert_eq!(enchantment.duration, -1.0);
    assert_eq!(enchantment.caster_id, ObjectId(0xB4EE_9062));
    assert_eq!(enchantment.stat_mod.value, 20.0);
    let set = enchantment.equipment_set.map(|set| set as u32);
    assert_eq!(set, Some(0x10));
}

#[test]
fn a_cooldown_has_its_own_category() {
    let enchantment = read(&[
        &[0xD5, 0x80, 1, 0, 0, 0x80, 1, 0, 0, 0, 0, 0],
        &[0; 8],
        // 45 seconds
        &[0, 0, 0, 0, 0, 0x80, 0x46, 0x40],
        &[1, 0, 0, 0x50, 0, 0, 0, 0, 0, 0x80, 0x26, 0xC4],
        &[0; 8],
        &[0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0],
        &[0; 4],
    ]);

    assert_eq!(enchantment.spell_category, SpellCategory::Cooldown);
    assert_eq!(enchantment.duration, 45.0);
    assert_eq!(enchantment.equipment_set, Some(EquipmentSet::None));
}

/// 703 isn't in the captures. It's from the client's data file.
#[test]
fn the_categories_of_the_mead_and_of_twisting_wounds_are_known() {
    for (value, category) in [
        (700, SpellCategory::HoneyedLifeMead),
        (701, SpellCategory::HoneyedManaMead),
        (702, SpellCategory::HoneyedVigorMead),
        (703, SpellCategory::TwistingWounds),
    ] {
        assert_eq!(SpellCategory::try_from(value).unwrap(), category);
    }
}
