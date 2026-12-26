//! Tests that the values switched on are written with their own type

use asheron_rs::messages::s2c::{CommunicationTurbineChat, MovementSetObjectMovement};
use asheron_rs::network::packet_parser::FragmentAssembler;
use asheron_rs::network::pcap;
use asheron_rs::readers::ACDataType;
use asheron_rs::types::{Emote, EmoteSet};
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

/// Retail replies with 2. The value 1 has the same fields.
#[test]
fn chat_reply_is_written_with_the_value_it_was_read_with() {
    for blob_dispatch_type in [1, 2] {
        // Message size, reply, dispatch type, target, transport, cookie and
        // payload size, then context, response, method and result
        let data = [48, 5, blob_dispatch_type, 1, 0, 0, 0, 0, 16, 7, 2, 2, 0]
            .map(u32::to_le_bytes)
            .concat();
        let (read, written) = round_trip::<CommunicationTurbineChat>(&data);
        assert_eq!(read, data);
        assert_eq!(written, read);
    }
}

/// Reads and writes a type with each value it can be switched on, followed by zeros,
/// and returns how many values it could be read with
fn round_trip_switch_values<T: ACDataType + ACWritable>() -> usize {
    let mut count = 0;
    for value in 0..=0xFFu32 {
        let mut data = value.to_le_bytes().to_vec();
        data.resize(256, 0);
        if T::read(&mut Cursor::new(&data)).is_err() {
            continue;
        }
        let (read, written) = round_trip::<T>(&data);
        assert_eq!(written, read, "value {value:#X}");
        count += 1;
    }
    count
}

/// Many of these values have the same fields as others
#[test]
fn emotes_are_written_with_the_value_they_were_read_with() {
    assert_eq!(round_trip_switch_values::<Emote>(), 103);
}

#[test]
fn emote_sets_are_written_with_the_value_they_were_read_with() {
    assert_eq!(round_trip_switch_values::<EmoteSet>(), 21);
}
