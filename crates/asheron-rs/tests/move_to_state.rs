//! Tests the motion state that clients send when they move

use asheron_rs::enums::{Command, HoldKey};
use asheron_rs::gameactions::MovementMoveToState;
use asheron_rs::readers::ACDataType;
use asheron_rs::types::{PackedMotionCommand, RawMotionState};
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// Reads and writes back a message with this motion state, followed by a made-up position
fn round_trip(state: &[u8]) -> RawMotionState {
    let mut bytes = state.to_vec();
    bytes.extend(0xA9B4_0001u32.to_le_bytes());
    bytes.extend(
        [1.0f32, 2.0, 3.0, 1.0, 0.0, 0.0, 0.0]
            .map(f32::to_le_bytes)
            .concat(),
    );
    bytes.extend([1u16, 2, 3, 4].map(u16::to_le_bytes).concat());
    bytes.extend([1, 0, 0, 0]); // Contact, then padding

    let mut reader = Cursor::new(&bytes);
    let message = MovementMoveToState::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64);

    let mut writer = Cursor::new(Vec::new());
    message.write(&mut writer).unwrap();
    assert_eq!(writer.into_inner(), bytes);

    let pack = message.move_to_state;
    assert_eq!(pack.position.landcell.0, 0xA9B4_0001);
    pack.raw_motion_state
}

#[test]
fn stance_and_commands_are_full_motion_ids() {
    // Stance, then the forward, sidestep and turn commands
    let ids = [0x8000_003Du32, 0x4500_0005, 0x6500_000F, 0x6500_000D];
    let mut bytes = 0x126u32.to_le_bytes().to_vec();
    bytes.extend(ids.map(u32::to_le_bytes).concat());

    let state = round_trip(&bytes);
    assert_eq!(state.current_style, Some(ids[0]));
    assert_eq!(state.forward_command, Some(ids[1]));
    assert_eq!(state.sidestep_command, Some(ids[2]));
    assert_eq!(state.turn_command, Some(ids[3]));
    assert!(state.commands.is_empty());
}

/// The motion state from a retail capture of a player laughing
#[test]
fn queued_commands_are_read() {
    let state = round_trip(b"\x01\x08\0\0\x02\0\0\0\x80\0\x01\x80\0\0\x80\x3F");
    assert_eq!(state.current_holdkey, Some(HoldKey::Run));
    assert_eq!(
        state.commands,
        [PackedMotionCommand {
            command_id: Command::Laugh,
            packed_sequence: 0x8001,
            speed: 1.0,
        }]
    );
}
