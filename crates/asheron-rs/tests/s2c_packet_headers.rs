//! Tests for the optional headers of packets from the server. The packets are from
//! retail servers in January 2017.

use asheron_rs::enums::{GameMessageGroup, PacketHeaderFlags};
use asheron_rs::network::packet_parser::FragmentAssembler;
use asheron_rs::packets::s2c_packet::S2CPacket;
use asheron_rs::readers::ACDataType;
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// Asks for a packet, and has a message without content.
const REQUEST_WITH_MESSAGE: &str = concat!(
    "bc01000006100008ebda30fe0b001d062200010001000000c20100002a0000001906",
    "68c1010069c10b030100140000000900dff70000",
);

fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
        .collect()
}

/// Reads a packet, and checks that it uses all bytes and is written as it was.
fn read(hex: &str) -> S2CPacket {
    let bytes = bytes(hex);
    let mut reader = Cursor::new(&bytes);
    let packet = S2CPacket::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64, "not all was read");
    let mut written = Vec::new();
    packet.write(&mut Cursor::new(&mut written)).unwrap();
    assert_eq!(written, bytes);
    packet
}

#[test]
fn the_server_asks_for_lost_packets() {
    let packet = read("4991000000100000bda56b080b00704d080001000100000083930000");
    assert_eq!(packet.flags, PacketHeaderFlags::REQUEST_RETRANSMIT);
    assert_eq!(packet.retransmit_sequences.unwrap().list, [0x9383]);
    assert!(packet.reject_sequences.is_none());
}

#[test]
fn the_server_rejects_a_request() {
    let packet = read("f20e000000200000cfae2abf11002f040800020001000000e60e0000");
    assert_eq!(packet.flags, PacketHeaderFlags::REJECT_RETRANSMIT);
    assert_eq!(packet.reject_sequences.unwrap().list, [0xEE6]);
    assert!(packet.retransmit_sequences.is_none());
}

#[test]
fn the_server_reports_received_bytes_after_a_rejection() {
    let packet = read("840b000002200008c6cf2e76110065030e000200010000007a0b0000560200006303");
    assert_eq!(packet.reject_sequences.unwrap().list, [0xB7A]);
    let flow = packet.flow.unwrap();
    assert_eq!((flow.bytes, flow.interval), (0x256, 0x363));
}

#[test]
fn the_time_comes_between_the_acknowledgment_and_the_echo() {
    let packet = read(concat!(
        "b00800000240000d147a13e10b0053191a000600ad060000",
        "090254ec1cdcbf4186d44a45caa9f73e2a0000004d19",
    ));
    assert_eq!(packet.ack_sequence, Some(0x6AD));
    let time = packet.time.unwrap();
    assert_eq!(time.floor(), 534_519_020.0, "{time}");
    let echo = packet.echo_response.unwrap();
    assert_eq!(echo.local_time.to_bits(), 0x454A_D486);
    assert_eq!(packet.flow.unwrap().bytes, 42);
}

#[test]
fn the_server_switches() {
    let packet = read("140000000201000068e9bddf16002c00080001003647000000000000");
    assert_eq!(packet.server_switch.unwrap().sequence, 0x4736);
}

#[test]
fn fragments_come_after_the_other_headers() {
    let packet = read(REQUEST_WITH_MESSAGE);
    assert_eq!(packet.retransmit_sequences.unwrap().list, [0x1C2]);
    assert_eq!(packet.flow.unwrap().bytes, 42);
    let fragments = packet.fragments.unwrap();
    assert_eq!(fragments.group, GameMessageGroup::UIQueue);
    assert_eq!(fragments.data, 0xF7DF_u32.to_le_bytes());
}

/// The assembler for captures reads the headers on its own.
#[test]
fn messages_are_found_after_both_lists() {
    let request = bytes(REQUEST_WITH_MESSAGE);
    // The same packet as a rejection, which looks the same except for the flag.
    let mut rejection = request.clone();
    rejection[5] = 0x20;
    for packet in [request, rejection] {
        let mut frame = vec![0; 42]; // Ethernet, IP and UDP
        frame[14] = 0x45; // IPv4 with a 20-byte header
        frame.extend(packet);
        let messages = FragmentAssembler::new()
            .parse_packet_payload(&frame)
            .unwrap();
        let opcodes: Vec<_> = messages.iter().map(|message| message.opcode).collect();
        assert_eq!(opcodes, [0xF7DF]);
    }
}

/// A `LogonServerAddr`, a `Referral`, both lists and an acknowledgment, then the
/// message of `REQUEST_WITH_MESSAGE`. No capture has them together, so this packet
/// is made up. The client of 2015 reads optional headers in the order of their flags.
fn packet_with_addresses_and_lists() -> Vec<u8> {
    let logon_server = "02002328010203040000000000000000";
    let referral = concat!(
        "8877665544332211",
        "02002329050607080000000000000000",
        "0b000000",
        "00000000",
    );
    let lists = concat!("01000000c2010000", "01000000c3010000");
    let acknowledgment = "2a000000";
    let message = &REQUEST_WITH_MESSAGE[2 * (20 + 8 + 6)..];
    let content = bytes(&[logon_server, referral, lists, acknowledgment, message].concat());
    let flags = PacketHeaderFlags::LOGON_SERVER_ADDR
        | PacketHeaderFlags::REFERRAL
        | PacketHeaderFlags::REQUEST_RETRANSMIT
        | PacketHeaderFlags::REJECT_RETRANSMIT
        | PacketHeaderFlags::ACK_SEQUENCE
        | PacketHeaderFlags::BLOB_FRAGMENTS;
    let mut packet = bytes(&REQUEST_WITH_MESSAGE[..2 * 20]);
    packet[4..8].copy_from_slice(&flags.bits().to_le_bytes());
    packet[16..18].copy_from_slice(&(content.len() as u16).to_le_bytes());
    packet.extend(content);
    packet
}

#[test]
fn addresses_come_before_the_lists() {
    let bytes = packet_with_addresses_and_lists();
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    let packet = read(&hex);
    assert_eq!(packet.logon_server_addr.unwrap().port, 0x2823);
    let referral = packet.referral.unwrap();
    assert_eq!(referral.cookie, 0x1122_3344_5566_7788);
    assert_eq!(referral.address.port, 0x2923);
    assert_eq!(packet.retransmit_sequences.unwrap().list, [0x1C2]);
    assert_eq!(packet.reject_sequences.unwrap().list, [0x1C3]);
    assert_eq!(packet.ack_sequence, Some(42));
    assert_eq!(packet.fragments.unwrap().data, 0xF7DF_u32.to_le_bytes());
}

/// The assembler for captures reads the headers on its own.
#[test]
fn messages_are_found_after_addresses_and_lists() {
    let mut frame = vec![0; 42]; // Ethernet, IP and UDP
    frame[14] = 0x45; // IPv4 with a 20-byte header
    frame.extend(packet_with_addresses_and_lists());
    let messages = FragmentAssembler::new()
        .parse_packet_payload(&frame)
        .unwrap();
    let opcodes: Vec<_> = messages.iter().map(|message| message.opcode).collect();
    assert_eq!(opcodes, [0xF7DF]);
}
