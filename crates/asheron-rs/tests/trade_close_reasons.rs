//! Tests that every reason a trade can close for can be read and written

use asheron_rs::enums::EndTradeReason;
use asheron_rs::gameevents::TradeCloseTrade;
use asheron_rs::readers::ACDataType;
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

fn assert_reads_and_writes(value: u32, reason: EndTradeReason) {
    let bytes = value.to_le_bytes();
    let mut reader = Cursor::new(&bytes);
    let event = TradeCloseTrade::read(&mut reader)
        .unwrap_or_else(|error| panic!("reason {value:#x} can't be read: {error}"));
    assert_eq!(reader.position(), bytes.len() as u64);
    assert_eq!(event, TradeCloseTrade { reason });

    let mut written = Vec::new();
    event.write(&mut Cursor::new(&mut written)).unwrap();
    assert_eq!(written, bytes);
}

/// The two reasons in retail captures from January 2017
#[test]
fn retail_reasons() {
    assert_reads_and_writes(0x2, EndTradeReason::EnteredCombat);
    assert_reads_and_writes(0x451, EndTradeReason::TradeClosed);
}

/// ACE sends this for a normal close
#[test]
fn ace_normal_close() {
    assert_reads_and_writes(0x1, EndTradeReason::Unknown1);
}

#[test]
fn other_reasons() {
    assert_reads_and_writes(0x0, EndTradeReason::Normal);
    assert_reads_and_writes(0x51, EndTradeReason::Cancelled);
}
