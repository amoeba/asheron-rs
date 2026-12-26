use std::io::Cursor;

use asheron_rs::enums::{Command, StanceMode};
use asheron_rs::messages::s2c::MovementSetObjectMovement;
use asheron_rs::readers::ACDataType;
use asheron_rs::types::{InterpretedMotionState, MovementData};
use asheron_rs::writers::ACWritable;

/// The poses that retail clients sent along with these texts. The values are
/// from captures of January 2017.
#[test]
fn poses_have_the_values_that_retail_clients_send() {
    let poses = [
        (0xF7, Command::KneelState),        // "kneels low."
        (0x118, Command::SnowAngelState),   // "makes a snow angel."
        (0x11B, Command::AFKState),         // "decides to rest for a while."
        (0x11C, Command::MeditateState),    // "ponders life for a while."
        (0x13D, Command::SitState),         // "sits down."
        (0x13F, Command::SitBackState),     // "gets really comfortable."
        (0x144, Command::DrudgeDanceState), // "dances, ..."
        (0x145, Command::PossumState),      // "plays dead."
    ];
    for (value, command) in poses {
        // Only a forward command, and padding
        let bytes = [&2u32.to_le_bytes()[..], &(value as u32).to_le_bytes()].concat();
        let state = InterpretedMotionState::read(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(state.forward_command, Some(command));
    }
}

/// Stances that retail servers sent, in the same captures
#[test]
fn stances_have_the_values_that_retail_servers_send() {
    let stances = [
        (0x47, StanceMode::ThrownWeaponCombat),
        (0x49, StanceMode::Magic),
        (0x13B, StanceMode::AtlatlCombat),
        (0x13C, StanceMode::ThrownShieldCombat),
    ];
    for (value, stance) in stances {
        // Only a stance, and padding
        let bytes = [&1u32.to_le_bytes()[..], &(value as u32).to_le_bytes()].concat();
        let state = InterpretedMotionState::read(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(state.current_style, Some(stance));
    }
}

/// The names and values are from the table in the 2015 retail client
#[test]
fn commands_have_the_values_of_the_last_client() {
    let commands = [
        (0x49, Command::Magic),
        (0x10E, Command::SkillHealSelf),
        (0x10F, Command::SkillHealOther),
        (0x110, Command::CombatEat),
        (0x111, Command::CombatDrink),
        (0x112, Command::NextMonster),
        (0x113, Command::PreviousMonster),
        (0x114, Command::ClosestMonster),
        (0x115, Command::NextPlayer),
        (0x116, Command::PreviousPlayer),
        (0x117, Command::ClosestPlayer),
        (0x118, Command::SnowAngelState),
        (0x19B, Command::AITelegraphCast),
    ];
    for (value, command) in commands {
        assert_eq!(Command::try_from(value), Ok(command));
    }
}

/// A monster's movement from a retail capture of January 2017
#[test]
fn movement_with_the_last_command_is_read_to_its_end() {
    // After the opcode
    let bytes =
        hex::decode("2CAAFDAB000032003100000000004400C100000044000000C03F9B010A00000000400000")
            .unwrap();
    let mut reader = Cursor::new(&bytes[..]);
    let message = MovementSetObjectMovement::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64);
    let MovementData::Type0(movement) = &message.movement_data else {
        panic!("not a movement of type 0");
    };
    let command = &movement.state.commands[0].command_id;
    assert_eq!(command, &Command::AITelegraphCast);

    let mut written = Cursor::new(Vec::new());
    message.write(&mut written).unwrap();
    assert_eq!(written.into_inner(), bytes);
}
