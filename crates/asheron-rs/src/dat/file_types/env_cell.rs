use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{Read, Result};

use super::common::{read_items, read_plain_array};
use super::dat_file::DatFileRead;

/// A room of a dungeon or another building. These files are in
/// `client_cell_1.dat`. The upper half of their IDs is the landblock, and the
/// lower half is the number of the room, from `0x100` to `0xFFFD`.
///
/// Read it with [`DatFile`](super::DatFile), which reads the file's ID.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnvCell {
    /// Which of the fields the file has, and [`EnvCell::SEEN_OUTSIDE`]. No file in
    /// a retail `client_cell_1.dat` has another bit.
    pub flags: u32,
    /// The room's ID again.
    pub cell_id: u32,
    /// Surface IDs, with their `0x08` prefix.
    pub surfaces: Vec<u32>,
    /// The environment that has the room's shape, with its `0x0D` prefix.
    pub environment_id: u32,
    /// Which of the environment's shapes it is.
    pub cell_structure: u16,
    pub position: CellFrame,
    /// The openings to other rooms and to the outside.
    pub portals: Vec<CellPortal>,
    /// The numbers of the rooms in the same landblock that can be seen from here.
    pub visible_cells: Vec<u16>,
    /// Empty without [`EnvCell::HAS_STATIC_OBJECTS`].
    pub static_objects: Vec<StaticObject>,
    /// The house that decides who may come in, or `None` without
    /// [`EnvCell::HAS_RESTRICTION`].
    pub restriction_object: Option<u32>,
}

/// Where something is, in its landblock.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CellFrame {
    /// X, Y and Z in meters.
    pub origin: [f32; 3],
    /// W, X, Y and Z of a quaternion.
    pub orientation: [f32; 4],
}

/// An opening of a room. It's not what players call a portal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellPortal {
    /// Has [`CellPortal::LEADS_OUTSIDE`]. ACE names two others: 1 for an exact
    /// match, and 2 for the side of the portal.
    pub flags: u16,
    /// Which polygon of the room's shape is open.
    pub polygon_id: u16,
    /// The number of the room behind it, in the same landblock. It means nothing
    /// if the portal leads outside.
    pub other_cell: u16,
    /// Which portal of that room is the other side of this one.
    pub other_portal: u16,
}

/// Something that's always in a room.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StaticObject {
    /// Its setup or model.
    pub id: u32,
    pub position: CellFrame,
}

impl EnvCell {
    /// The outside can be seen from the room.
    pub const SEEN_OUTSIDE: u32 = 0x1;
    pub const HAS_STATIC_OBJECTS: u32 = 0x2;
    pub const HAS_RESTRICTION: u32 = 0x8;

    pub fn is_seen_outside(&self) -> bool {
        self.flags & Self::SEEN_OUTSIDE != 0
    }
}

impl CellPortal {
    pub const LEADS_OUTSIDE: u16 = 0x4;

    pub fn leads_outside(&self) -> bool {
        self.flags & Self::LEADS_OUTSIDE != 0
    }
}

fn read_frame<R: Read>(r: &mut R) -> Result<CellFrame> {
    let mut frame = CellFrame::default();
    r.read_f32_into::<LittleEndian>(&mut frame.origin)?;
    r.read_f32_into::<LittleEndian>(&mut frame.orientation)?;
    Ok(frame)
}

fn read_portal<R: Read>(r: &mut R) -> Result<CellPortal> {
    Ok(CellPortal {
        flags: r.read_u16::<LittleEndian>()?,
        polygon_id: r.read_u16::<LittleEndian>()?,
        other_cell: r.read_u16::<LittleEndian>()?,
        other_portal: r.read_u16::<LittleEndian>()?,
    })
}

fn read_static_object<R: Read>(r: &mut R) -> Result<StaticObject> {
    Ok(StaticObject {
        id: r.read_u32::<LittleEndian>()?,
        position: read_frame(r)?,
    })
}

impl DatFileRead for EnvCell {
    fn read<R: Read>(r: &mut R) -> Result<Self> {
        let flags = r.read_u32::<LittleEndian>()?;
        let cell_id = r.read_u32::<LittleEndian>()?;
        let num_surfaces = r.read_u8()?;
        let num_portals = r.read_u8()?;
        let num_visible_cells = r.read_u16::<LittleEndian>()?;
        let read_u16 = |r: &mut R| r.read_u16::<LittleEndian>();
        let surfaces = read_items(r, num_surfaces.into(), |r| {
            Ok(0x0800_0000 | u32::from(read_u16(r)?))
        })?;
        Ok(Self {
            flags,
            cell_id,
            surfaces,
            environment_id: 0x0D00_0000 | u32::from(read_u16(r)?),
            cell_structure: read_u16(r)?,
            position: read_frame(r)?,
            portals: read_items(r, num_portals.into(), read_portal)?,
            visible_cells: read_items(r, num_visible_cells.into(), read_u16)?,
            static_objects: if flags & Self::HAS_STATIC_OBJECTS != 0 {
                read_plain_array(r, read_static_object)?
            } else {
                Vec::new()
            },
            restriction_object: if flags & Self::HAS_RESTRICTION != 0 {
                Some(r.read_u32::<LittleEndian>()?)
            } else {
                None
            },
        })
    }
}
