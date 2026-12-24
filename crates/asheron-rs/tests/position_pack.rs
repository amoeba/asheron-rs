//! Tests that the orientation flags mean a component is missing

use asheron_rs::readers::ACDataType;
use asheron_rs::types::PositionPack;
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

fn position(flags: u32, floats: &[f32], placement: &[u32]) -> Vec<u8> {
    let mut bytes = flags.to_le_bytes().to_vec();
    bytes.extend(0xA9B4_0001u32.to_le_bytes());
    bytes.extend([1.0f32, 2.0, 3.0].map(f32::to_le_bytes).concat());
    bytes.extend(floats.iter().flat_map(|value| value.to_le_bytes()));
    bytes.extend(placement.iter().flat_map(|value| value.to_le_bytes()));
    bytes.extend([1u16, 2, 3, 4].map(u16::to_le_bytes).concat());
    bytes
}

fn round_trip(bytes: &[u8]) -> PositionPack {
    let mut reader = Cursor::new(bytes);
    let position = PositionPack::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64);

    let mut writer = Cursor::new(Vec::new());
    position.write(&mut writer).unwrap();
    assert_eq!(writer.into_inner(), bytes);
    position
}

fn orientation(position: &PositionPack) -> [Option<f32>; 4] {
    [
        position.w_quat,
        position.x_quat,
        position.y_quat,
        position.z_quat,
    ]
}

#[test]
fn no_flags_means_every_component_is_present() {
    let position = round_trip(&position(0, &[0.1, 0.2, 0.3, 0.4], &[]));
    assert_eq!(
        orientation(&position),
        [Some(0.1), Some(0.2), Some(0.3), Some(0.4)]
    );
}

/// The most common orientation: turned, but upright
#[test]
fn flags_are_for_missing_components() {
    let position = round_trip(&position(0x30, &[0.6, 0.8], &[]));
    assert_eq!(orientation(&position), [Some(0.6), None, None, Some(0.8)]);
}

/// Flags for other fields still mean they're present
#[test]
fn velocity_and_placement_flags_are_for_present_fields() {
    let position = round_trip(&position(0x7B, &[5.0, 6.0, 7.0], &[9]));
    assert_eq!(orientation(&position), [None; 4]);
    assert_eq!(position.velocity.map(|velocity| velocity.z), Some(7.0));
    assert_eq!(position.placement_id, Some(9));
}
