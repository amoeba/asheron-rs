//! Tests for the messages about what's in a trade, with bytes laid out like
//! those in retail captures from January 2017

use asheron_rs::enums::{ContainerProperties, TradeSide};
use asheron_rs::readers::ACDataType;
use asheron_rs::types::{ContentProfile, ObjectId, PackableList, Trade};
use asheron_rs::writers::ACWritable;
use asheron_rs::{gameactions, gameevents};
use std::fmt::Debug;
use std::io::Cursor;

/// The bytes of 32-bit numbers
fn bytes(numbers: &[u32]) -> Vec<u8> {
    numbers.iter().flat_map(|n| n.to_le_bytes()).collect()
}

fn assert_reads_and_writes<T>(bytes: &[u8], message: T)
where
    T: ACDataType + ACWritable + Debug + PartialEq,
{
    let mut reader = Cursor::new(bytes);
    assert_eq!(T::read(&mut reader).unwrap(), message);
    assert_eq!(reader.position(), bytes.len() as u64, "not all was read");

    let mut written = Vec::new();
    message.write(&mut Cursor::new(&mut written)).unwrap();
    assert_eq!(written, bytes);
}

fn items(ids: &[u32]) -> PackableList<ContentProfile> {
    let list = ids.iter().map(|id| ContentProfile {
        object_id: ObjectId(*id),
        container_type: ContainerProperties::None,
    });
    PackableList {
        count: ids.len() as u32,
        list: list.collect(),
    }
}

#[test]
fn added_items_have_a_slot() {
    assert_reads_and_writes(
        &bytes(&[0x8000_0001, 2, 3]),
        gameevents::TradeAddToTrade {
            object_id: ObjectId(0x8000_0001),
            side: TradeSide::Partner,
            slot: 3,
        },
    );
}

#[test]
fn the_server_says_when_a_trade_started() {
    let mut expected = bytes(&[0x5000_0001, 0x5000_0002]);
    expected.extend(536_074_589.5_f64.to_le_bytes());
    assert_reads_and_writes(
        &expected,
        gameevents::TradeRegisterTrade {
            initiator_id: ObjectId(0x5000_0001),
            partner_id: ObjectId(0x5000_0002),
            stamp: 536_074_589.5,
        },
    );
}

/// The client says what it thinks that both players offer
#[test]
fn accepting_lists_the_items_of_both_players() {
    let mut expected = bytes(&[0x5000_0002]);
    expected.extend(536_074_589.5_f64.to_le_bytes());
    expected.extend(bytes(&[2, 1, 1, 0]));
    expected.extend(bytes(&[2, 0x8000_0001, 0, 0x8000_0002, 0]));
    expected.extend(bytes(&[1, 0x8000_0003, 0]));
    assert_reads_and_writes(
        &expected,
        gameactions::TradeAcceptTrade {
            contents: Trade {
                partner_id: ObjectId(0x5000_0002),
                stamp: 536_074_589.5,
                status: 2,
                initiator_id: ObjectId(1),
                accepted: true,
                partner_accepted: false,
                items: items(&[0x8000_0001, 0x8000_0002]),
                partner_items: items(&[0x8000_0003]),
            },
        },
    );
}
