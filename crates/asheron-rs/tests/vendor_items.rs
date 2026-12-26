//! Tests the kinds of vendor items: with a description, and without one

use asheron_rs::gameactions::{VendorBuy, VendorSell};
use asheron_rs::readers::ACDataType;
use asheron_rs::types::{ItemProfile, ItemProfileType0, ObjectId};
use asheron_rs::writers::ACWritable;
use std::io::Cursor;

fn round_trip<T: ACDataType + ACWritable>(values: &[u32]) -> T {
    let bytes: Vec<u8> = values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    let mut reader = Cursor::new(&bytes);
    let message = T::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64);

    let mut writer = Cursor::new(Vec::new());
    message.write(&mut writer).unwrap();
    assert_eq!(writer.into_inner(), bytes);
    message
}

fn item(amount: u32, id: u32) -> ItemProfile {
    ItemProfile::Type0(ItemProfileType0 {
        packed_amount: amount,
        object_id: ObjectId(id),
    })
}

/// The layout every purchase has in the retail captures
#[test]
fn bought_items_have_no_description() {
    // Vendor, count, two items, then the alternate currency
    let message: VendorBuy = round_trip(&[0x7A9B_4001, 2, 100, 0x8000_0001, 1, 0x8000_0002, 0]);
    assert_eq!(
        message.items.list,
        [item(100, 0x8000_0001), item(1, 0x8000_0002)]
    );
}

#[test]
fn sold_items_have_no_description() {
    let message: VendorSell = round_trip(&[0x7A9B_4001, 1, 25, 0x8000_0001]);
    assert_eq!(message.items.list, [item(25, 0x8000_0001)]);
}

/// Vendors send a high byte of 0xFF, which is -1
#[test]
fn items_for_sale_have_a_description() {
    let mut bytes = [0xFFFF_FFFFu32, 0x8000_0001, 0]
        .map(u32::to_le_bytes)
        .concat();
    bytes.extend(b"\x04\0Gem\0\0\0"); // Name
    bytes.extend(b"\x01\0\x02\0"); // Class ID and icon
    bytes.extend([0x0800u32, 0].map(u32::to_le_bytes).concat()); // Type and behavior

    let mut reader = Cursor::new(&bytes);
    let ItemProfile::TypeNeg1(item) = ItemProfile::read(&mut reader).unwrap() else {
        panic!("expected an item with a description");
    };
    assert_eq!(reader.position(), bytes.len() as u64);
    assert_eq!(item.packed_amount, 0xFFFF_FFFF);
    assert_eq!(item.weenie_description.type_.bits(), 0x0800);
}
