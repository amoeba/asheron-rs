//! Tests that only the server's `ChannelBroadcast` has the sender's name

use asheron_rs::enums::Channel;
use asheron_rs::readers::ACDataType;
use asheron_rs::writers::ACWritable;
use asheron_rs::{gameactions, gameevents};
use std::io::Cursor;

/// The Admin channel, then "Bob" for the event, then "Hello"
const ACTION: &[u8] = b"\x02\0\0\0\x05\0Hello\0";
const EVENT: &[u8] = b"\x02\0\0\0\x03\0Bob\0\0\0\x05\0Hello\0";

fn read_exactly<T: ACDataType>(bytes: &[u8]) -> T {
    let mut reader = Cursor::new(bytes);
    let value = T::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64);
    value
}

fn write(value: &impl ACWritable) -> Vec<u8> {
    let mut bytes = Vec::new();
    value.write(&mut Cursor::new(&mut bytes)).unwrap();
    bytes
}

#[test]
fn the_action_has_a_channel_and_a_message() {
    let action: gameactions::CommunicationChannelBroadcast = read_exactly(ACTION);
    assert_eq!(action.channel, Channel::ADMIN);
    assert_eq!(action.message, "Hello");
    assert_eq!(write(&action), ACTION);
}

#[test]
fn the_event_also_has_the_senders_name() {
    let event: gameevents::CommunicationChannelBroadcast = read_exactly(EVENT);
    assert_eq!(event.channel, Channel::ADMIN);
    assert_eq!(event.sender_name, "Bob");
    assert_eq!(event.message, "Hello");
    assert_eq!(write(&event), EVENT);
}
