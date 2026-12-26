use std::io::Cursor;

use asheron_rs::readers::ACDataType;
use asheron_rs::types::{AllegianceData, AllegianceHierarchy, SpellBookPage};
use asheron_rs::writers::ACWritable;

#[test]
fn parses_allegiance_without_members() {
    // Sent to characters that aren't in an allegiance. All zeroes is a record count
    // of 0, followed by empty collections and strings.
    let hierarchy = AllegianceHierarchy::read(&mut Cursor::new([0; 256])).unwrap();
    assert_eq!(hierarchy.record_count, 0);
    assert_eq!(hierarchy.monarch_data, None);
    assert_eq!(hierarchy.records, []);
}

/// An `AllegianceData` with the layout that retail servers sent, but made-up values.
/// The flags are followed by the gender, heritage, rank, level, loyalty and
/// leadership.
fn allegiance_data(flags: u32, times: [u32; 2]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for value in [0x5000_0001, 10, 20, flags, 0x0003_0102, 80, 0x0005_0004] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(times.into_iter().flat_map(u32::to_le_bytes));
    bytes.extend(b"\x03\0Bob\0\0\0");
    bytes
}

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
fn reads_and_writes_both_times() {
    // Every combination of flags in 769,583 records from retail captures
    for flags in [0x0C, 0x0D, 0x1C, 0x1D] {
        let bytes = allegiance_data(flags, [111, 222]);
        let data: AllegianceData = read_exactly(&bytes);
        assert_eq!(data.time_online, Some(111));
        assert_eq!(data.allegiance_age, Some(222));
        assert_eq!(data.name, "Bob");
        assert_eq!(write(&data), bytes);
    }
}

#[test]
fn doesnt_write_a_time_that_is_too_large() {
    let mut data: AllegianceData = read_exactly(&allegiance_data(0x0C, [111, 222]));
    data.time_online = Some(u64::from(u32::MAX) + 1);
    assert!(data.write(&mut Cursor::new(Vec::new())).is_err());
}

#[test]
fn reads_and_writes_only_the_long_time() {
    // The branch for these flags, which the captures don't have
    let mut bytes = allegiance_data(0x4, [111, 222]);
    bytes.drain(20..24); // There's no level without 0x8
    let data: AllegianceData = read_exactly(&bytes);
    assert_eq!(data.level, None);
    assert_eq!(data.time_online, Some(222 << 32 | 111));
    assert_eq!(data.allegiance_age, None);
    assert_eq!(write(&data), bytes);
}

#[test]
fn reads_conditional_fields_in_the_order_they_are_defined() {
    let bytes = [
        1.0f32.to_le_bytes(),
        7i32.to_le_bytes(),
        3.0f32.to_le_bytes(),
    ]
    .concat();
    let page: SpellBookPage = read_exactly(&bytes);
    assert_eq!(page.unknown, Some(7));
    assert_eq!(page.casting_likelihood2, Some(3.0));
    assert_eq!(write(&page), bytes);
}
