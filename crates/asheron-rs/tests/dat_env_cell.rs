//! Reads rooms from small hand-made files.
//!
//! The layout follows ACE's `ACE.DatLoader` (`FileTypes/EnvCell.cs` and the
//! `Entity` types that it uses) and the client of 2015 (`CEnvCell::UnPack` and
//! `CCellPortal::UnPack`). No retail data is included; see `retail_client_cell`
//! for a check against a real file.

use std::fs::File;
use std::io::{Cursor, ErrorKind};

use asheron_rs::dat::reader::{SyncDatFileReader, SyncFileRangeReader};
use asheron_rs::dat::{CellFrame, CellPortal, DatDatabase, DatFile, EnvCell, StaticObject};

fn frame(x: f32) -> CellFrame {
    CellFrame {
        origin: [x, 2.0, -3.0],
        orientation: [1.0, 0.0, 0.25, 0.5],
    }
}

fn add_frame(bytes: &mut Vec<u8>, x: f32) {
    for value in [x, 2.0, -3.0, 1.0, 0.0, 0.25, 0.5] {
        bytes.extend(value.to_le_bytes());
    }
}

fn add_u16s(bytes: &mut Vec<u8>, values: &[u16]) {
    bytes.extend(values.iter().flat_map(|value| value.to_le_bytes()));
}

fn add_u32s(bytes: &mut Vec<u8>, values: &[u32]) {
    bytes.extend(values.iter().flat_map(|value| value.to_le_bytes()));
}

const ID: u32 = 0x0107_0100;

/// A room with 2 surfaces, 1 portal and 3 visible rooms, and what its flags say.
fn room(flags: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    add_u32s(&mut bytes, &[ID, flags, ID]);
    bytes.extend([2, 1]);
    add_u16s(&mut bytes, &[3]);
    add_u16s(&mut bytes, &[0x11, 0xF012]); // Surfaces
    add_u16s(&mut bytes, &[0x21, 7]); // Environment and structure
    add_frame(&mut bytes, 1.0);
    add_u16s(&mut bytes, &[4, 5, 0xFFFF, 6]); // Portal
    add_u16s(&mut bytes, &[0x101, 0x105, 0xFFFD]); // Visible rooms
    if flags & EnvCell::HAS_STATIC_OBJECTS != 0 {
        add_u32s(&mut bytes, &[2, 0x0200_0001]);
        add_frame(&mut bytes, 8.0);
        add_u32s(&mut bytes, &[0x0100_0002]);
        add_frame(&mut bytes, 9.0);
    }
    if flags & EnvCell::HAS_RESTRICTION != 0 {
        add_u32s(&mut bytes, &[0x7010_7001]);
    }
    bytes
}

/// Reads the room, and checks that nothing is left.
fn read(bytes: &[u8]) -> std::io::Result<DatFile<EnvCell>> {
    let mut reader = Cursor::new(bytes);
    let file = DatFile::read(&mut reader)?;
    assert_eq!(reader.position(), bytes.len() as u64, "bytes are left");
    Ok(file)
}

#[test]
fn reads_all_fields() {
    let object = |id, x| StaticObject {
        id,
        position: frame(x),
    };
    let file = read(&room(0xB)).unwrap();
    assert_eq!(file.id as u32, ID);
    let expected = EnvCell {
        flags: 0xB,
        cell_id: ID,
        surfaces: vec![0x0800_0011, 0x0800_F012],
        environment_id: 0x0D00_0021,
        cell_structure: 7,
        position: frame(1.0),
        portals: vec![CellPortal {
            flags: 4,
            polygon_id: 5,
            other_cell: 0xFFFF,
            other_portal: 6,
        }],
        visible_cells: vec![0x101, 0x105, 0xFFFD],
        static_objects: vec![object(0x0200_0001, 8.0), object(0x0100_0002, 9.0)],
        restriction_object: Some(0x7010_7001),
    };
    assert_eq!(file.inner, expected);
    assert!(file.inner.is_seen_outside());
    assert!(file.inner.portals[0].leads_outside());
}

#[test]
fn flags_say_which_fields_there_are() {
    for (flags, objects, restriction, outside) in [
        (0, 0, None, false),
        (1, 0, None, true),
        (2, 2, None, false),
        (8, 0, Some(0x7010_7001), false),
    ] {
        let room = read(&room(flags)).unwrap().inner;
        assert_eq!(room.static_objects.len(), objects);
        assert_eq!(room.restriction_object, restriction);
        assert_eq!(room.is_seen_outside(), outside);
    }
}

#[test]
fn files_that_end_too_early_are_errors() {
    let bytes = room(0xB);
    for end in 0..bytes.len() {
        let err = read(&bytes[..end]).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::UnexpectedEof, "{end}");
    }
}

/// ```sh
/// CLIENT_CELL_DAT=/path/to/client_cell_1.dat \
///   cargo test -p asheron-rs --release --test dat_env_cell -- --ignored --nocapture
/// ```
#[test]
#[ignore = "needs a client_cell_1.dat, set in CLIENT_CELL_DAT"]
fn retail_client_cell() {
    let path = std::env::var_os("CLIENT_CELL_DAT").expect("CLIENT_CELL_DAT isn't set");
    let mut file = File::open(path).unwrap();
    let database = DatDatabase::read(&mut file).unwrap();
    let block_size = database.header.block_size as usize;
    let mut reader = SyncFileRangeReader::new(file);
    let (mut rooms, mut seen_outside, mut visible, mut objects, mut restricted) = (0, 0, 0, 0, 0);
    let mut unknown_flags = 0;
    for entry in database.list_files(true).unwrap() {
        if !(0x100..=0xFFFD).contains(&(entry.object_id & 0xFFFF)) {
            continue;
        }
        let bytes = SyncDatFileReader::new(entry.file_size as usize, block_size)
            .and_then(|mut file| file.read_file(&mut reader, entry.file_offset))
            .unwrap();
        let file = read(&bytes).unwrap();
        let room = file.inner;
        assert_eq!(file.id as u32, entry.object_id);
        assert_eq!(room.cell_id, entry.object_id);
        unknown_flags |= room.flags & !0xB;
        rooms += 1;
        seen_outside += u32::from(room.is_seen_outside());
        visible += room.visible_cells.len();
        objects += room.static_objects.len();
        restricted += u32::from(room.restriction_object.is_some());
    }
    println!(
        "{rooms} rooms, {seen_outside} seen outside, {visible} visible rooms, {objects} static objects, {restricted} with a restriction, unknown flags {unknown_flags:#x}"
    );
    assert!(rooms > 0);
}
