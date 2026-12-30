use std::io::Cursor;

use asheron_rs::enums::GameMessageGroup;
use asheron_rs::message::S2CMessage;
use asheron_rs::packets::c2s_packet::C2SPacket;
use asheron_rs::packets::s2c_packet::S2CPacket;
use asheron_rs::readers::ACDataType;

fn packet_in_group(group: u16, opcode: u32) -> Vec<u8> {
    // Retail C2S fragments include the optional ACK sequence before the
    // BlobFragments header.
    let mut packet = vec![0; 20];
    packet[0..4].copy_from_slice(&4u32.to_le_bytes());
    packet[4..8].copy_from_slice(&0x0000_4004u32.to_le_bytes());
    packet[16..18].copy_from_slice(&24u16.to_le_bytes());

    packet.extend_from_slice(&5u32.to_le_bytes()); // ACK sequence
    packet.extend_from_slice(&0x0000_00f6u32.to_le_bytes()); // fragment sequence
    packet.extend_from_slice(&0x1234_5678u32.to_le_bytes()); // fragment id
    packet.extend_from_slice(&1u16.to_le_bytes()); // count
    packet.extend_from_slice(&20u16.to_le_bytes()); // size including header
    packet.extend_from_slice(&0u16.to_le_bytes()); // index
    packet.extend_from_slice(&group.to_le_bytes()); // fragment group
    packet.extend_from_slice(&opcode.to_le_bytes()); // message opcode
    packet
}

#[test]
fn parses_retail_enter_world_request_in_logon_group() {
    // Retail C2S Login_SendEnterWorldRequest (0xF7C8) uses group 0x4.
    let packet = packet_in_group(0x4, 0x0000_f7c8);
    let parsed = C2SPacket::read(&mut Cursor::new(packet)).unwrap();
    let fragments = parsed.fragments.unwrap();
    assert_eq!(fragments.group, GameMessageGroup::Logon);
    assert_eq!(fragments.data, 0x0000_f7c8u32.to_le_bytes());
}

#[test]
fn parses_retail_ordered_game_action_in_weenie_group() {
    // Retail C2S OrderedGameAction (0xF7B1) uses group 0x3.
    let packet = packet_in_group(0x3, 0x0000_f7b1);
    let parsed = C2SPacket::read(&mut Cursor::new(packet)).unwrap();
    let fragments = parsed.fragments.unwrap();
    assert_eq!(fragments.group, GameMessageGroup::Weenie);
    assert_eq!(fragments.data, 0x0000_f7b1u32.to_le_bytes());
}

#[test]
fn parses_retail_unknown_f7c2() {
    // The only contents seen in January 2017 retail captures.
    let bytes = [0xC2, 0xF7, 0, 0, 1, 0, 0, 0];
    let message = S2CMessage::read(&mut Cursor::new(bytes)).unwrap();
    assert!(matches!(message, S2CMessage::AdminUnknownF7C2(_)));
}

/// The size includes the 16 bytes of the fragment's own header.
#[test]
fn fragments_that_are_smaller_than_their_header_are_errors() {
    let mut packet = packet_in_group(0x4, 0x0000_f7c8);
    for size in 0..16u16 {
        packet[34..36].copy_from_slice(&size.to_le_bytes());
        let errors = [
            C2SPacket::read(&mut Cursor::new(&packet)).unwrap_err(),
            S2CPacket::read(&mut Cursor::new(&packet)).unwrap_err(),
        ];
        for error in errors {
            assert_eq!(
                error.to_string(),
                format!("Size - 16 with a Size of {size}")
            );
        }
    }
    packet[34..36].copy_from_slice(&16u16.to_le_bytes());
    let parsed = S2CPacket::read(&mut Cursor::new(&packet)).unwrap();
    assert!(parsed.fragments.unwrap().data.is_empty());
}
