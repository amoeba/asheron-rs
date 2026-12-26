use byteorder::ReadBytesExt;
use std::io::{Read, Result, Seek};

use super::common::{align_boundary, invalid_data, read_data_id_of_known_type};

/// Changes to an object's look: palettes, textures and models.
///
/// The file stores palette, texture and model IDs without their type prefix
/// (`0x04`, `0x05` and `0x01`). They have it here, so they can be looked up in a
/// `DatDatabase`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjDesc {
    /// The base palette. Only present when there are subpalettes.
    pub palette_id: Option<u32>,
    pub sub_palettes: Vec<SubPalette>,
    pub texture_changes: Vec<TextureMapChange>,
    pub anim_part_changes: Vec<AnimationPartChange>,
}

/// Replaces a range of the base palette's colors.
///
/// `offset` and `num_colors` are as stored in the file and in protocol messages:
/// both count groups of 8 colors, and a `num_colors` of 0 means 256 groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubPalette {
    pub palette_id: u32,
    pub offset: u8,
    pub num_colors: u8,
}

/// Replaces a texture on one part of the model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureMapChange {
    pub part_index: u8,
    pub old_texture: u32,
    pub new_texture: u32,
}

/// Replaces the model of one part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnimationPartChange {
    pub part_index: u8,
    pub part_id: u32,
}

const PALETTE: u32 = 0x0400_0000;
const TEXTURE: u32 = 0x0500_0000;
const MODEL: u32 = 0x0100_0000;

/// The first byte of every object description.
const MARKER: u8 = 0x11;

impl ObjDesc {
    /// Reads a description that is aligned to 4 bytes at both ends.
    pub(crate) fn read<R: Read + Seek>(r: &mut R) -> Result<Self> {
        align_boundary(r)?;
        let marker = r.read_u8()?;
        if marker != MARKER {
            return Err(invalid_data(format!(
                "object description starts with {marker:#04x}, not {MARKER:#04x}"
            )));
        }
        let num_palettes = r.read_u8()?;
        let num_textures = r.read_u8()?;
        let num_anim_parts = r.read_u8()?;

        let mut desc = Self::default();
        if num_palettes > 0 {
            desc.palette_id = Some(read_data_id_of_known_type(r, PALETTE)?);
        }
        for _ in 0..num_palettes {
            desc.sub_palettes.push(SubPalette {
                palette_id: read_data_id_of_known_type(r, PALETTE)?,
                offset: r.read_u8()?,
                num_colors: r.read_u8()?,
            });
        }
        for _ in 0..num_textures {
            desc.texture_changes.push(TextureMapChange {
                part_index: r.read_u8()?,
                old_texture: read_data_id_of_known_type(r, TEXTURE)?,
                new_texture: read_data_id_of_known_type(r, TEXTURE)?,
            });
        }
        for _ in 0..num_anim_parts {
            desc.anim_part_changes.push(AnimationPartChange {
                part_index: r.read_u8()?,
                part_id: read_data_id_of_known_type(r, MODEL)?,
            });
        }
        align_boundary(r)?;
        Ok(desc)
    }
}
