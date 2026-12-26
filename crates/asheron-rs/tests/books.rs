//! Tests for the messages about books. The values are made up; the layout of the
//! answer to changing a page is that of 246 messages in retail captures from
//! January 2017.

use asheron_rs::enums::{GameAction, GameEvent};
use asheron_rs::gameevents::WritingBookModifyPageResponse;
use asheron_rs::message::{GameEventMessage, S2CMessage};
use asheron_rs::readers::ACDataType;
use asheron_rs::types::ObjectId;
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// Book, page and success
const RESPONSE: [u8; 12] = [3, 0, 0, 0x80, 2, 0, 0, 0, 1, 0, 0, 0];

fn response(success: bool) -> WritingBookModifyPageResponse {
    WritingBookModifyPageResponse {
        book_id: ObjectId(0x8000_0003),
        page_number: 2,
        success,
    }
}

#[test]
fn it_has_the_book_the_page_and_whether_it_worked() {
    let mut failed = RESPONSE;
    failed[8] = 0;
    for (bytes, success) in [(RESPONSE, true), (failed, false)] {
        let mut reader = Cursor::new(&bytes);
        let message = WritingBookModifyPageResponse::read(&mut reader).unwrap();
        assert_eq!(message, response(success));
        assert_eq!(reader.position(), 12, "not all was read");

        let mut written = Vec::new();
        message.write(&mut Cursor::new(&mut written)).unwrap();
        assert_eq!(written, bytes);
    }
}

#[test]
fn it_is_an_ordered_game_event() {
    assert_eq!(GameEvent::WritingBookModifyPageResponse as u32, 0xB5);

    let mut bytes = Vec::new();
    for value in [0xF7B0u32, 0x5000_0001, 7, 0xB5] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(RESPONSE);
    let mut reader = Cursor::new(&bytes);
    let message = S2CMessage::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64);
    let S2CMessage::OrderedGameEvent {
        object_id,
        sequence,
        event,
    } = &message
    else {
        panic!("{message:?}");
    };
    assert_eq!((*object_id, *sequence), (0x5000_0001, 7));
    let GameEventMessage::WritingBookModifyPageResponse(event) = &**event else {
        panic!("{event:?}");
    };
    assert_eq!(*event, response(true));

    let mut written = Vec::new();
    message.write(&mut Cursor::new(&mut written)).unwrap();
    assert_eq!(written, bytes);
}

/// Both only have the book, so nothing else would tell if they were mixed up.
#[test]
fn asking_for_a_book_and_adding_a_page_have_their_own_numbers() {
    assert_eq!(GameAction::WritingBookData as u32, 0xAA);
    assert_eq!(GameAction::WritingBookAddPage as u32, 0xAC);
}
