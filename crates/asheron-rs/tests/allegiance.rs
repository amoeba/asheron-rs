use std::io::Cursor;

use asheron_rs::readers::ACDataType;
use asheron_rs::types::AllegianceHierarchy;

#[test]
fn parses_allegiance_without_members() {
    // Sent to characters that aren't in an allegiance. All zeroes is a record count
    // of 0, followed by empty collections and strings.
    let hierarchy = AllegianceHierarchy::read(&mut Cursor::new([0; 256])).unwrap();
    assert_eq!(hierarchy.record_count, 0);
    assert_eq!(hierarchy.monarch_data, None);
    assert_eq!(hierarchy.records, []);
}
