//! Tests that contracts are read and written like retail servers sent them. The
//! bytes are from captures of January 2017.

use asheron_rs::enums::ContractStage;
use asheron_rs::gameevents::{
    SocialSendClientContractTracker, SocialSendClientContractTrackerTable,
};
use asheron_rs::readers::ACDataType;
use asheron_rs::types::ContractTracker;
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// Reads all of an event, and checks that it's written as it was read
fn read<T: ACDataType + ACWritable>(bytes: &[u8]) -> T {
    let mut reader = Cursor::new(bytes);
    let event = T::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64, "not all was read");
    let mut written = Vec::new();
    event.write(&mut Cursor::new(&mut written)).unwrap();
    assert_eq!(written, bytes);
    event
}

/// An update without the 12 bytes that retail servers sent after it, which
/// aren't part of the event
fn update(contract: u8, stage: u8, repeats: [u8; 8]) -> ContractTracker {
    let mut bytes = [0; 36];
    bytes[4] = contract;
    bytes[8] = stage;
    bytes[20..28].copy_from_slice(&repeats);
    read::<SocialSendClientContractTracker>(&bytes).contract_tracker
}

#[test]
fn a_contract_that_is_done_says_how_many_seconds_until_it_repeats() {
    let tracker = update(0xF5, 3, [0, 0, 0, 0, 0xDC, 0x79, 0x19, 0x41]);
    assert_eq!(tracker.contract_id as u32, 0xF5);
    assert_eq!(
        tracker.contract_stage,
        ContractStage::DoneOrPendingRepeat as u32
    );
    assert_eq!(tracker.time_when_done, 0.0);
    assert_eq!(tracker.time_when_repeats, 417_399.0);
}

#[test]
fn a_stage_can_count_progress() {
    // Contract 0x136 at 4 + 3
    let mut bytes = [0; 36];
    bytes[4..10].copy_from_slice(&[0x36, 1, 0, 0, 7, 0]);
    let event: SocialSendClientContractTracker = read(&bytes);
    assert_eq!(event.contract_tracker.contract_id as u32, 0x136);
    assert_eq!(event.contract_tracker.contract_stage, 7);
}

#[test]
fn a_table_has_every_contract() {
    // One contract in a table with 32 buckets: key, version, contract and stage
    let mut bytes = [0; 36];
    bytes[..4].copy_from_slice(&[1, 0, 0x20, 0]);
    bytes[4] = 0xB9;
    bytes[12] = 0xB9;
    bytes[16] = 2;
    let event: SocialSendClientContractTrackerTable = read(&bytes);
    let trackers = &event.contract_tracker.contact_trackers.table;
    assert_eq!(trackers.len(), 1);
    let stage = trackers[&0xB9].contract_stage;
    assert_eq!(stage, ContractStage::InProgress as u32);
}
