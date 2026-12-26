//! Tests when packed numbers take 2 bytes, and when they take 4.
//!
//! IDs of a known type, such as icons, take 2 bytes up to 0x3FFF. Class IDs do up to
//! 0x7FFF. Both sizes are read the same way.

use asheron_rs::readers::{ACDataType, read_packed_dword};
use asheron_rs::types::{
    AnimPartChange, DataId, PackedDWORD, PublicWeenieDesc, Subpalette, TextureMapChange,
};
use asheron_rs::writers::{ACWritable, write_packed_dword, write_packed_dword_of_known_type};
use std::error::Error;
use std::io::Cursor;

/// Numbers around both limits, with their bytes in 2 and 4 bytes. The last has no 2 byte form
const AROUND_THE_LIMITS: [(u32, Option<[u8; 2]>, [u8; 4]); 4] = [
    (0x3FFF, Some([0xff, 0x3f]), [0x00, 0x80, 0xff, 0x3f]),
    (0x4000, Some([0x00, 0x40]), [0x00, 0x80, 0x00, 0x40]),
    (0x7FFF, Some([0xff, 0x7f]), [0x00, 0x80, 0xff, 0x7f]),
    (0x8000, None, [0x00, 0x80, 0x00, 0x80]),
];

fn write(value: &impl ACWritable) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut writer = Cursor::new(Vec::new());
    value.write(&mut writer)?;
    Ok(writer.into_inner())
}

fn read<T: ACDataType>(bytes: &[u8]) -> T {
    let mut reader = Cursor::new(bytes);
    let value = T::read(&mut reader).unwrap();
    assert_eq!(reader.position(), bytes.len() as u64);
    value
}

/// An object with a class, an icon, an icon overlay and underlay, and an empty name
fn object(class: &[u8], icon: &[u8], overlay: &[u8], underlay: &[u8]) -> Vec<u8> {
    let mut bytes = 0x4000_0000u32.to_le_bytes().to_vec();
    bytes.extend([0; 4]);
    bytes.extend(class);
    bytes.extend(icon);
    bytes.extend([0; 4]);
    bytes.extend(0x0400_0000u32.to_le_bytes());
    bytes.resize(bytes.len().next_multiple_of(4), 0);
    bytes.extend([1, 0, 0, 0]);
    bytes.extend(overlay);
    bytes.extend(underlay);
    bytes.resize(bytes.len().next_multiple_of(4), 0);
    bytes
}

#[test]
fn both_sizes_are_read_as_the_same_number() {
    for (number, two, four) in AROUND_THE_LIMITS {
        for bytes in two.iter().map(|b| &b[..]).chain([&four[..]]) {
            let mut reader = Cursor::new(bytes);
            assert_eq!(read_packed_dword(&mut reader).unwrap(), number);
            assert_eq!(reader.position(), bytes.len() as u64);

            let object: PublicWeenieDesc = read(&object(bytes, bytes, bytes, bytes));
            assert_eq!(object.weenie_class_id, PackedDWORD(number));
            assert_eq!(object.icon, PackedDWORD(number));
            assert_eq!(object.icon_overlay, Some(PackedDWORD(number)));
            assert_eq!(object.icon_underlay, Some(PackedDWORD(number)));
        }
    }
}

#[test]
fn only_icons_take_four_bytes_from_0x4000_to_0x7fff() {
    for (number, two, four) in AROUND_THE_LIMITS {
        let object_read: PublicWeenieDesc = read(&object(&four, &four, &four, &four));
        let class = two.as_ref().map_or(&four[..], |two| two);
        let icon = match &two {
            Some(two) if number <= 0x3FFF => &two[..],
            _ => &four[..],
        };
        assert_eq!(
            write(&object_read).unwrap(),
            object(class, icon, icon, icon),
            "{number:#X}"
        );
    }
}

/// From a two-handed sword on a retail server (Leafcull,
/// `pkt_2017-1-18_1484776198_log.pcap`)
#[test]
fn the_part_of_a_retail_item_is_written_in_four_bytes() {
    let bytes = [0x00, 0x00, 0x80, 0xb3, 0x42];
    let change: AnimPartChange = read(&bytes);
    assert_eq!(change.part_id, DataId(0x42B3));
    assert_eq!(write(&change).unwrap(), bytes);
}

#[test]
fn parts_textures_and_palettes_take_two_bytes_up_to_0x3fff() {
    let texture = [1, 0xff, 0x3f, 0x00, 0x80, 0x00, 0x40];
    let change: TextureMapChange = read(&texture);
    assert_eq!(change.old_tex_id, DataId(0x3FFF));
    assert_eq!(change.new_tex_id, DataId(0x4000));
    assert_eq!(write(&change).unwrap(), texture);

    let palette = [0x00, 0x80, 0x00, 0x40, 1, 2];
    let change: Subpalette = read(&palette);
    assert_eq!(change.palette, DataId(0x4000));
    assert_eq!(write(&change).unwrap(), palette);
}

/// Retail servers sent palette 0x0F000083 as 0x0B000083, so high bits have to be kept
#[test]
fn the_high_bits_of_an_id_are_kept() {
    for id in [0x0B00_0083, 0x0600_1234, 0x3FFF_FFFF] {
        let mut writer = Cursor::new(Vec::new());
        write_packed_dword_of_known_type(&mut writer, id).unwrap();
        writer.set_position(0);
        assert_eq!(read_packed_dword(&mut writer).unwrap(), id);
    }
}

/// The client drops the bit above, so it would read another ID
#[test]
fn an_id_above_0x3fffffff_is_not_written() {
    let mut writer = Cursor::new(Vec::new());
    assert!(write_packed_dword_of_known_type(&mut writer, 0x4000_0000).is_err());
    assert!(writer.get_ref().is_empty());

    write_packed_dword(&mut writer, 0x4000_0000).unwrap();
    writer.set_position(0);
    assert_eq!(read_packed_dword(&mut writer).unwrap(), 0x4000_0000);
}
