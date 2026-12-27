//! Tests for the event that says that something the player tried to do with an
//! item failed. The items and reasons are from retail captures of January 2017,
//! but the player and the sequence are made up.

use asheron_rs::enums::WeenieError;
use asheron_rs::gameevents::CharacterServerSaysAttemptFailed;
use asheron_rs::message::{GameEventMessage, S2CMessage};
use asheron_rs::types::ObjectId;
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

const PLAYER: u32 = 0x5000_0001;
const SEQUENCE: u32 = 7;

/// Reads the whole message with these fields, and checks that it's written as it was read
fn assert_reads_and_writes(fields: [u8; 8], item: u32, reason: WeenieError) {
    let mut bytes = Vec::new();
    for value in [0xF7B0, PLAYER, SEQUENCE, 0xA0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(fields);

    let mut reader = Cursor::new(&bytes);
    let message = S2CMessage::read(&mut reader)
        .unwrap_or_else(|error| panic!("{reason:?} can't be read: {error}"));
    assert_eq!(reader.position(), bytes.len() as u64, "not all was read");
    let S2CMessage::OrderedGameEvent {
        object_id,
        sequence,
        event,
    } = &message
    else {
        panic!("{message:?}");
    };
    assert_eq!((*object_id, *sequence), (PLAYER, SEQUENCE));
    let GameEventMessage::CharacterServerSaysAttemptFailed(failed) = &**event else {
        panic!("{event:?}");
    };
    let expected = CharacterServerSaysAttemptFailed {
        object_id: ObjectId(item),
        reason,
    };
    assert_eq!(*failed, expected);

    let mut written = Vec::new();
    message.write(&mut Cursor::new(&mut written)).unwrap();
    assert_eq!(written, bytes);
}

#[test]
fn an_attempt_can_fail_because_the_player_is_busy() {
    assert_reads_and_writes(
        [0x5D, 0x84, 0xE4, 0xB0, 0x1D, 0, 0, 0],
        0xB0E4_845D,
        WeenieError::YoureTooBusy,
    );
}

/// The text for these comes in another event, with a `WeenieErrorWithString`
#[test]
fn an_attempt_can_fail_for_a_reason_that_is_about_someone_else() {
    assert_reads_and_writes(
        [0x83, 0x9C, 0xAB, 0x8B, 0x2B, 0, 0, 0],
        0x8BAB_9C83,
        WeenieError::CannotCarryAnymore,
    );
    assert_reads_and_writes(
        [0x42, 0x51, 0x40, 0xDC, 0xCE, 4, 0, 0],
        0xDC40_5142,
        WeenieError::AiRefuseItemDuringEmote,
    );
}

#[test]
fn the_other_two_reasons_about_someone_else_have_their_retail_values() {
    assert_eq!(WeenieError::IsTooBusyToAcceptGifts as u32, 0x1E);
    assert_eq!(WeenieError::IsNotAcceptingGiftsRightNow as u32, 0x3EF);
}
