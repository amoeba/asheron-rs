//! Reads character creation looks and palette sets from small hand-made files.
//!
//! The layouts follow ACE's `ACE.DatLoader` (`FileTypes/CharGen.cs`,
//! `FileTypes/PaletteSet.cs` and the `Entity` types that they use). No retail
//! data is included; see `retail_client_portal` for a check against a real file.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{Cursor, ErrorKind, Result};

use asheron_rs::dat::reader::{SyncDatFileReader, SyncFileRangeReader};
use asheron_rs::dat::{
    AnimationPartChange, CharGen, CharGenLooks, DatDatabase, DatDirectoryEntry, DatFile, GearCG,
    PaletteSet, SubPalette, TextureMapChange,
};

/// Records the largest single allocation on each thread, so that tests can see
/// whether a count from the file is trusted.
struct RecordingAllocator;

thread_local! {
    static LARGEST_ALLOCATION: Cell<usize> = const { Cell::new(0) };
}

fn record(size: usize) {
    let _ = LARGEST_ALLOCATION.try_with(|largest| largest.set(largest.get().max(size)));
}

unsafe impl GlobalAlloc for RecordingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: RecordingAllocator = RecordingAllocator;

fn largest_allocation_during<T>(f: impl FnOnce() -> T) -> (T, usize) {
    LARGEST_ALLOCATION.with(|largest| largest.set(0));
    let result = f();
    (result, LARGEST_ALLOCATION.with(Cell::get))
}

// ── Building files ────────────────────────────────────────────────────────────

#[derive(Default)]
struct Builder(Vec<u8>);

impl Builder {
    fn u8(&mut self, value: u8) -> &mut Self {
        self.0.push(value);
        self
    }

    fn u16(&mut self, value: u16) -> &mut Self {
        self.0.extend(value.to_le_bytes());
        self
    }

    fn u32(&mut self, value: u32) -> &mut Self {
        self.0.extend(value.to_le_bytes());
        self
    }

    fn string(&mut self, value: &str) -> &mut Self {
        self.u8(value.len() as u8);
        self.0.extend(value.as_bytes());
        self
    }

    fn list(&mut self, values: &[u32]) -> &mut Self {
        self.u8(values.len() as u8);
        for value in values {
            self.u32(*value);
        }
        self
    }

    /// Padding isn't zero, so that reading it as data shows up.
    fn align(&mut self) -> &mut Self {
        while self.0.len() % 4 != 0 {
            self.u8(0xEE);
        }
        self
    }

    /// An object description with only texture changes, on part 16 (the head).
    fn textures(&mut self, changes: &[(u16, u16)]) -> &mut Self {
        self.align().u8(0x11).u8(0).u8(changes.len() as u8).u8(0);
        for (old, new) in changes {
            self.u8(16).u16(*old).u16(*new);
        }
        self.align()
    }
}

const HUMAN: u32 = 1;
const UNDEAD: u32 = 11;

fn undead_male(b: &mut Builder) {
    b.string("Male");
    b.u32(105) // scale
        .u32(0x0200_0001) // setup
        .u32(0x2000_0001) // sound table
        .u32(0x0600_0001) // icon
        .u32(0x0400_0001) // base palette
        .u32(0x0F00_0001) // skin palette set
        .u32(0x3400_0001) // physics table
        .u32(0x0900_0001) // motion table
        .u32(0x3000_0001); // combat table

    // Base description: a palette, two subpalettes, a texture and two parts. One
    // part needs the four-byte form of an ID.
    b.align().u8(0x11).u8(2).u8(1).u8(2);
    b.u16(0x007E);
    b.u16(0x0010).u8(3).u8(0);
    b.u16(0x0011).u8(4).u8(8);
    b.u8(0).u16(0x0020).u16(0x0021);
    b.u8(1).u16(0x0030);
    b.u8(16).u16(0x8001).u16(0x2345);
    b.align();

    b.list(&[0x0F00_0010, 0x0F00_0011]); // hair colours

    b.u8(2); // hair styles
    b.u32(0x0600_0010).u8(0).u32(0).textures(&[(1, 2)]);
    b.u32(0x0600_0011).u8(1).u32(0x0200_0099).textures(&[]);

    b.list(&[0x0400_0020]); // eye colours

    b.u8(1); // eye strips
    b.u32(0x0600_0020).u32(0x0600_0021);
    b.textures(&[(3, 4), (5, 6)]).textures(&[(7, 8)]);

    b.u8(1); // nose strips
    b.u32(0x0600_0030).textures(&[(9, 10), (11, 12)]);

    b.u8(2); // mouth strips
    b.u32(0x0600_0040).textures(&[(13, 14)]);
    b.u32(0x0600_0041).textures(&[(15, 16)]);

    b.u8(2);
    b.string("Cap").u32(0x1000_0001).u32(101);
    b.string("Hood").u32(0x1000_0002).u32(102);
    b.u8(1).string("Shirt").u32(0x1000_0003).u32(103);
    b.u8(1).string("Pants").u32(0x1000_0004).u32(104);
    b.u8(1).string("Shoes").u32(0x1000_0005).u32(105);
    b.list(&[1, 2, 3]); // clothing colours
}

fn heritage(b: &mut Builder, key: u32, name: &str, genders: &[u32]) {
    b.u32(key).string(name);
    b.u32(0x0600_0100) // icon
        .u32(0x0200_0100) // setup
        .u32(0x0200_0101) // environment setup
        .u32(330) // attribute credits
        .u32(52); // skill credits
    b.list(&[0]).list(&[1]); // start areas
    b.u8(1).u32(6).u32(1).u32(2); // skills
    b.u8(1).string("Custom"); // templates
    for value in 0..8 {
        b.u32(value);
    }
    b.list(&[6]).list(&[7]);
    b.u8(1); // unknown
    b.u8(genders.len() as u8);
    for gender in genders {
        b.u32(*gender);
        undead_male(b);
    }
}

fn chargen(heritages: &[(u32, &str, &[u32])]) -> Vec<u8> {
    let mut b = Builder::default();
    b.u32(0x0E00_0002).u32(0x0E00_0002);
    b.u8(1).string("Holtburg").u8(1); // starting areas
    b.u32(0xA9B4_0001);
    for _ in 0..7 {
        b.u32(1.0f32.to_bits());
    }
    b.u8(1); // unknown
    b.u8(heritages.len() as u8);
    for (key, name, genders) in heritages {
        heritage(&mut b, *key, name, genders);
    }
    b.0
}

fn two_heritages() -> Vec<u8> {
    chargen(&[(HUMAN, "Aluvian", &[1]), (UNDEAD, "Undead", &[1, 2])])
}

/// The caller skips the file ID, as `CharGen::read` documents.
fn read_looks(file: &[u8]) -> Result<CharGenLooks> {
    let mut reader = Cursor::new(file);
    reader.set_position(4);
    CharGenLooks::read(&mut reader)
}

fn read_chargen(file: &[u8]) -> Result<CharGen> {
    let mut reader = Cursor::new(file);
    reader.set_position(4);
    CharGen::read(&mut reader)
}

fn palette_set(count: u32, palettes: &[u32]) -> Vec<u8> {
    let mut b = Builder::default();
    b.u32(0x0F00_0001).u32(count);
    for palette in palettes {
        b.u32(*palette);
    }
    b.0
}

fn read_palette_set(file: &[u8]) -> Result<DatFile<PaletteSet>> {
    DatFile::read(&mut Cursor::new(file))
}

fn texture(old: u32, new: u32) -> TextureMapChange {
    TextureMapChange {
        part_index: 16,
        old_texture: 0x0500_0000 + old,
        new_texture: 0x0500_0000 + new,
    }
}

// ── Character looks ───────────────────────────────────────────────────────────

#[test]
fn looks_are_keyed_by_heritage_and_gender() {
    let looks = read_looks(&two_heritages()).unwrap();

    assert_eq!(looks.id, 0x0E00_0002);
    let keys: Vec<_> = looks
        .heritage_groups
        .iter()
        .map(|(key, group)| (*key, group.name.as_str(), group.genders.len()))
        .collect();
    assert_eq!(keys, [(HUMAN, "Aluvian", 1), (UNDEAD, "Undead", 2)]);
    assert_eq!(looks.heritage_groups[&UNDEAD].genders[&2].name, "Male");
}

#[test]
fn a_gender_has_its_scale_and_tables() {
    let looks = read_looks(&two_heritages()).unwrap();
    let sex = &looks.heritage_groups[&UNDEAD].genders[&1];

    assert_eq!(sex.scale, 105);
    assert_eq!(sex.setup_id, 0x0200_0001);
    assert_eq!(sex.sound_table, 0x2000_0001);
    assert_eq!(sex.icon_id, 0x0600_0001);
    assert_eq!(sex.base_palette, 0x0400_0001);
    assert_eq!(sex.skin_palette_set, 0x0F00_0001);
    assert_eq!(sex.physics_table, 0x3400_0001);
    assert_eq!(sex.motion_table, 0x0900_0001);
    assert_eq!(sex.combat_table, 0x3000_0001);
}

#[test]
fn an_object_description_keeps_every_change_with_full_ids() {
    let looks = read_looks(&two_heritages()).unwrap();
    let base = &looks.heritage_groups[&UNDEAD].genders[&1].base_obj_desc;

    assert_eq!(base.palette_id, Some(0x0400_007E));
    assert_eq!(
        base.sub_palettes,
        [
            SubPalette {
                palette_id: 0x0400_0010,
                offset: 3,
                num_colors: 0,
            },
            SubPalette {
                palette_id: 0x0400_0011,
                offset: 4,
                num_colors: 8,
            },
        ]
    );
    assert_eq!(
        base.texture_changes,
        [TextureMapChange {
            part_index: 0,
            old_texture: 0x0500_0020,
            new_texture: 0x0500_0021,
        }]
    );
    assert_eq!(
        base.anim_part_changes,
        [
            AnimationPartChange {
                part_index: 1,
                part_id: 0x0100_0030,
            },
            AnimationPartChange {
                part_index: 16,
                part_id: 0x0101_2345,
            },
        ]
    );
}

#[test]
fn a_gender_has_its_hair_and_face_choices() {
    let looks = read_looks(&two_heritages()).unwrap();
    let sex = &looks.heritage_groups[&UNDEAD].genders[&1];

    assert_eq!(sex.hair_colors, [0x0F00_0010, 0x0F00_0011]);
    assert_eq!(sex.eye_colors, [0x0400_0020]);

    let [hair, bald] = &sex.hair_styles[..] else {
        panic!("expected two hair styles, got {:?}", sex.hair_styles);
    };
    assert_eq!((hair.icon_id, hair.bald), (0x0600_0010, false));
    assert_eq!(hair.alternate_setup, None);
    assert_eq!(hair.obj_desc.palette_id, None);
    assert_eq!(hair.obj_desc.texture_changes, [texture(1, 2)]);
    assert_eq!((bald.icon_id, bald.bald), (0x0600_0011, true));
    assert_eq!(bald.alternate_setup, Some(0x0200_0099));
    assert_eq!(bald.obj_desc, Default::default());

    let [eyes] = &sex.eye_strips[..] else {
        panic!("expected one eye strip, got {:?}", sex.eye_strips);
    };
    assert_eq!(eyes.icon_id, 0x0600_0020);
    assert_eq!(eyes.icon_id_bald, 0x0600_0021);
    assert_eq!(
        eyes.obj_desc.texture_changes,
        [texture(3, 4), texture(5, 6)]
    );
    assert_eq!(eyes.obj_desc_bald.texture_changes, [texture(7, 8)]);

    let [nose] = &sex.nose_strips[..] else {
        panic!("expected one nose strip, got {:?}", sex.nose_strips);
    };
    assert_eq!(nose.icon_id, 0x0600_0030);
    assert_eq!(
        nose.obj_desc.texture_changes,
        [texture(9, 10), texture(11, 12)]
    );

    let mouths: Vec<_> = sex
        .mouth_strips
        .iter()
        .map(|mouth| (mouth.icon_id, mouth.obj_desc.texture_changes.clone()))
        .collect();
    assert_eq!(
        mouths,
        [
            (0x0600_0040, vec![texture(13, 14)]),
            (0x0600_0041, vec![texture(15, 16)]),
        ]
    );
}

#[test]
fn a_gender_has_its_clothing_choices() {
    let looks = read_looks(&two_heritages()).unwrap();
    let sex = &looks.heritage_groups[&UNDEAD].genders[&1];
    let gear = |name: &str, clothing_table, weenie_default| GearCG {
        name: name.to_string(),
        clothing_table,
        weenie_default,
    };

    assert_eq!(
        sex.headgear,
        [
            gear("Cap", 0x1000_0001, 101),
            gear("Hood", 0x1000_0002, 102)
        ]
    );
    assert_eq!(sex.shirts, [gear("Shirt", 0x1000_0003, 103)]);
    assert_eq!(sex.pants, [gear("Pants", 0x1000_0004, 104)]);
    assert_eq!(sex.footwear, [gear("Shoes", 0x1000_0005, 105)]);
    assert_eq!(sex.clothing_colors, [1, 2, 3]);
}

#[test]
fn chargen_reads_the_same_file_as_before() {
    let chargen = read_chargen(&two_heritages()).unwrap();

    assert_eq!(chargen.starting_areas[0].name, "Holtburg");
    assert_eq!(chargen.heritage_groups.len(), 2);
    assert_eq!(chargen.heritage_groups[1].name, "Undead");
    assert!(chargen.heritage_groups[1].genders.is_empty());
}

// ── Malformed character files ─────────────────────────────────────────────────

#[test]
fn a_file_cut_short_anywhere_is_an_error() {
    let file = two_heritages();
    for len in 4..file.len() {
        assert!(read_looks(&file[..len]).is_err(), "looks, {len} bytes");
        assert!(read_chargen(&file[..len]).is_err(), "chargen, {len} bytes");
    }
}

#[test]
fn any_changed_byte_neither_panics_nor_allocates_much() {
    let file = two_heritages();
    for position in 4..file.len() {
        for value in [0x00, 0x7F, 0x80, 0xBF, 0xFF] {
            let mut changed = file.clone();
            changed[position] = value;
            let (_, largest) = largest_allocation_during(|| {
                let _ = read_looks(&changed);
                let _ = read_chargen(&changed);
            });
            assert!(
                largest < 64 * 1024,
                "byte {position} set to {value:#x} allocated {largest} bytes"
            );
        }
    }
}

#[test]
fn a_string_length_that_never_ends_is_an_error() {
    let mut b = Builder::default();
    b.u32(0x0E00_0002).u32(0x0E00_0002).u8(1); // one starting area
    for _ in 0..5 {
        b.u8(0x80);
    }
    b.u8(0);

    assert_eq!(read_looks(&b.0).unwrap_err().kind(), ErrorKind::InvalidData);
}

#[test]
fn a_repeated_heritage_or_gender_is_an_error() {
    let heritage = chargen(&[(HUMAN, "Aluvian", &[1]), (HUMAN, "Aluvian", &[1])]);
    assert_eq!(
        read_looks(&heritage).unwrap_err().kind(),
        ErrorKind::InvalidData
    );

    let gender = chargen(&[(HUMAN, "Aluvian", &[1, 1])]);
    assert_eq!(
        read_looks(&gender).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
}

#[test]
fn an_object_description_without_its_marker_is_an_error() {
    let mut file = two_heritages();
    let marker = file.iter().rposition(|byte| *byte == 0x11).unwrap();
    file[marker] = 0x12;

    assert_eq!(
        read_looks(&file).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
}

#[test]
fn an_id_outside_its_type_is_an_error() {
    let mut file = two_heritages();
    let id = file
        .windows(4)
        .position(|bytes| bytes == [0x01, 0x80, 0x45, 0x23])
        .unwrap();
    // The high half of the ID is 0x100, which would turn a model into a setup.
    file[id..id + 2].copy_from_slice(&0x8100u16.to_le_bytes());

    assert_eq!(
        read_looks(&file).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
}

// ── Palette sets ──────────────────────────────────────────────────────────────

#[test]
fn a_palette_set_lists_its_palettes_in_order() {
    let file = palette_set(3, &[0x0400_0003, 0x0400_0001, 0x0400_0002]);
    let set = read_palette_set(&file).unwrap();

    assert_eq!(set.id, 0x0F00_0001);
    assert_eq!(set.inner.palettes, [0x0400_0003, 0x0400_0001, 0x0400_0002]);
}

#[test]
fn a_hue_picks_a_palette() {
    let set = PaletteSet {
        palettes: vec![10, 11, 12, 13],
    };

    for (hue, expected) in [
        (0.0, 10),
        (0.249, 10),
        // Just under a quarter's index: (4 - 0.000001) * 0.25 is less than 1.
        (0.25, 10),
        (0.251, 11),
        (0.5, 11),
        (0.75, 12),
        (0.99, 13),
        (1.0, 13),
    ] {
        assert_eq!(set.palette_for_hue(hue), Some(expected), "hue {hue}");
    }
}

#[test]
fn a_bad_hue_or_an_empty_set_picks_nothing() {
    let set = PaletteSet {
        palettes: vec![10, 11],
    };
    for hue in [
        -0.001,
        1.001,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
    ] {
        assert_eq!(set.palette_for_hue(hue), None, "hue {hue}");
    }

    let empty = PaletteSet { palettes: vec![] };
    assert_eq!(empty.palette_for_hue(0.5), None);
}

#[test]
fn a_palette_set_with_too_few_palettes_is_an_error() {
    let file = palette_set(3, &[1, 2, 3]);
    for len in 0..file.len() {
        assert!(read_palette_set(&file[..len]).is_err(), "{len} bytes");
    }
}

#[test]
fn a_palette_set_does_not_trust_its_count() {
    let file = palette_set(u32::MAX, &[1, 2]);
    let (result, largest) = largest_allocation_during(|| read_palette_set(&file));

    assert_eq!(result.unwrap_err().kind(), ErrorKind::UnexpectedEof);
    assert!(largest < 64 * 1024, "allocated {largest} bytes");
}

// ── A real file ───────────────────────────────────────────────────────────────

/// Checks an end-of-retail `client_portal.dat`, which isn't in this repository:
///
/// ```sh
/// CLIENT_PORTAL_DAT=/path/to/client_portal.dat \
///   cargo test --test dat_character_looks -- --ignored --nocapture
/// ```
#[test]
#[ignore = "needs a client_portal.dat, set in CLIENT_PORTAL_DAT"]
fn retail_client_portal() {
    let path = std::env::var("CLIENT_PORTAL_DAT").expect("CLIENT_PORTAL_DAT isn't set");
    let mut file = File::open(&path).unwrap();
    let db = DatDatabase::read(&mut file).unwrap();
    let files: BTreeMap<u32, DatDirectoryEntry> = db
        .list_files(true)
        .unwrap()
        .into_iter()
        .map(|entry| (entry.object_id, entry))
        .collect();
    let mut range_reader = SyncFileRangeReader::new(file);
    let mut read_file = |id: u32| {
        let entry = &files[&id];
        SyncDatFileReader::new(entry.file_size as usize, db.header.block_size as usize)
            .unwrap()
            .read_file(&mut range_reader, entry.file_offset)
            .unwrap()
    };
    let assert_exists = |id: u32, what: &str| assert!(files.contains_key(&id), "{what} {id:#x}");

    let bytes = read_file(0x0E00_0002);
    let looks = read_looks(&bytes).unwrap();
    let chargen = read_chargen(&bytes).unwrap();
    assert_eq!(chargen.heritage_groups.len(), looks.heritage_groups.len());

    let mut used_sets = BTreeSet::new();
    let (mut hair, mut eyes, mut noses, mut mouths) = (0, 0, 0, 0);
    for (key, group) in &looks.heritage_groups {
        for (gender, sex) in &group.genders {
            println!(
                "{key} {} / {gender} {}: scale {}, {} hair, {} eyes, {} noses, {} mouths, {} hair colors, {} eye colors",
                group.name,
                sex.name,
                sex.scale,
                sex.hair_styles.len(),
                sex.eye_strips.len(),
                sex.nose_strips.len(),
                sex.mouth_strips.len(),
                sex.hair_colors.len(),
                sex.eye_colors.len(),
            );
            hair += sex.hair_styles.len();
            eyes += sex.eye_strips.len();
            noses += sex.nose_strips.len();
            mouths += sex.mouth_strips.len();
            used_sets.insert(sex.skin_palette_set);
            used_sets.extend(&sex.hair_colors);

            assert_exists(sex.setup_id, "setup");
            assert_exists(sex.motion_table, "motion table");
            assert_exists(sex.sound_table, "sound table");
            assert_exists(sex.physics_table, "physics table");
            let gear = [&sex.headgear, &sex.shirts, &sex.pants, &sex.footwear];
            println!(
                "    clothes: {:?}, {} colors",
                gear.map(Vec::len),
                sex.clothing_colors.len()
            );
            for gear in gear.into_iter().flatten() {
                assert_exists(gear.clothing_table, "clothing table");
            }
            for color in &sex.eye_colors {
                assert_exists(*color, "eye color");
            }
            for setup in sex.hair_styles.iter().filter_map(|h| h.alternate_setup) {
                assert_exists(setup, "alternate setup");
            }

            let mut descs = vec![&sex.base_obj_desc];
            descs.extend(sex.hair_styles.iter().map(|h| &h.obj_desc));
            for strip in &sex.eye_strips {
                descs.extend([&strip.obj_desc, &strip.obj_desc_bald]);
            }
            descs.extend(sex.nose_strips.iter().map(|s| &s.obj_desc));
            descs.extend(sex.mouth_strips.iter().map(|s| &s.obj_desc));
            for desc in descs {
                for change in &desc.texture_changes {
                    assert_exists(change.old_texture, "old texture");
                    assert_exists(change.new_texture, "new texture");
                }
                for change in &desc.anim_part_changes {
                    assert_exists(change.part_id, "part");
                }
                for sub_palette in &desc.sub_palettes {
                    assert_exists(sub_palette.palette_id, "subpalette");
                }
            }
        }
    }
    let total = hair + eyes + noses + mouths;
    println!("{hair} hair + {eyes} eyes + {noses} noses + {mouths} mouths = {total}");
    println!("{} palette sets used by skin and hair", used_sets.len());
    assert_eq!((hair, eyes, noses, mouths), (869, 317, 348, 527));
    assert_eq!(used_sets.len(), 29);

    // Undead faces change two textures each.
    for sex in looks.heritage_groups[&UNDEAD].genders.values() {
        for strip in sex.nose_strips.iter().chain(&sex.mouth_strips) {
            assert_eq!(strip.obj_desc.texture_changes.len(), 2);
        }
        for strip in &sex.eye_strips {
            assert_eq!(strip.obj_desc.texture_changes.len(), 2);
            assert_eq!(strip.obj_desc_bald.texture_changes.len(), 2);
        }
    }

    // Every palette set in the file, not only the ones that characters use.
    let mut sets = 0;
    for id in files.range(0x0F00_0000..0x1000_0000).map(|(id, _)| *id) {
        let bytes = read_file(id);
        let mut reader = Cursor::new(&bytes[..]);
        let set: DatFile<PaletteSet> = DatFile::read(&mut reader).unwrap();
        assert_eq!(set.id as u32, id);
        assert_eq!(
            reader.position(),
            bytes.len() as u64,
            "unread data in {id:#x}"
        );
        for palette in &set.inner.palettes {
            assert_exists(*palette, "palette");
        }
        used_sets.remove(&id);
        sets += 1;
    }
    println!("{sets} palette sets in total");
    assert_eq!(used_sets, BTreeSet::new(), "missing palette sets");
}
