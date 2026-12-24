//! Tests that the values switched on are written with their own type

use asheron_rs::messages::s2c::MovementSetObjectMovement;
use asheron_rs::network::packet_parser::FragmentAssembler;
use asheron_rs::network::pcap;
use asheron_rs::readers::ACDataType;
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// Reads a message and writes it again, returning the bytes read and written
fn round_trip<T: ACDataType + ACWritable>(data: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut reader = Cursor::new(data);
    let message = T::read(&mut reader).unwrap();
    let mut writer = Cursor::new(Vec::new());
    message.write(&mut writer).unwrap();
    let read = &data[..reader.position() as usize];
    (read.to_vec(), writer.into_inner())
}

#[test]
fn captured_movement_is_written_as_it_was_read() {
    let path = "../../data/pcaps/pkt_2025-11-18_1763490291_log.pcap";
    let mut assembler = FragmentAssembler::new();
    let mut count = 0;
    for packet in pcap::open(path).unwrap() {
        let messages = assembler
            .parse_packet_payload(&packet.unwrap().data)
            .unwrap_or_default();
        for message in messages {
            let Some(data) = message.data.strip_prefix(&0xF74Cu32.to_le_bytes()) else {
                continue;
            };
            let (read, written) = round_trip::<MovementSetObjectMovement>(data);
            assert_eq!(written, read);
            count += 1;
        }
    }
    assert_eq!(count, 12);
}
