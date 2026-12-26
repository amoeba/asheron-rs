use std::io::Cursor;

use asheron_rs::enums::{Command, StanceMode};
use asheron_rs::readers::ACDataType;
use asheron_rs::types::InterpretedMotionState;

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
