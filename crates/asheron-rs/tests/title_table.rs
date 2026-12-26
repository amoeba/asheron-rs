//! Tests that the title list is read with its version

use asheron_rs::gameevents::SocialCharacterTitleTable;
use asheron_rs::readers::ACDataType;
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

/// From a retail capture, without the event header
#[test]
fn title_table_starts_with_a_version() {
    let bytes = [1u32, 137, 1, 137].map(u32::to_le_bytes).concat();
    let mut reader = Cursor::new(&bytes);
    let table = SocialCharacterTitleTable::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64);
    assert_eq!((table.version, table.display_title), (1, 137));
    assert_eq!(table.titles.list, [137]);

    let mut writer = Cursor::new(Vec::new());
    table.write(&mut writer).unwrap();
    assert_eq!(writer.into_inner(), bytes);
}
