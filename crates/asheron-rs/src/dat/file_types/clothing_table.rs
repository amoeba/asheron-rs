use byteorder::{LittleEndian, ReadBytesExt};
use std::collections::BTreeMap;
use std::io::{Read, Result};

use super::common::{invalid_data, read_packed_hash_table, read_plain_array};
use super::dat_file::DatFileRead;

/// How a garment or a piece of armor changes the look of whoever wears it. Files
/// of this type have IDs that start with `0x10`.
///
/// Read it with [`DatFile`](super::DatFile), which reads the file's ID.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClothingTable {
    /// The parts that the garment covers, by the wearer's setup.
    ///
    /// An alternate setup from a [`HairStyleCG`](super::HairStyleCG) may be
    /// missing. ACE and GDLE then use the setup that it replaces.
    pub base_effects: BTreeMap<u32, Vec<CloObjectEffect>>,
    /// The garment's colors, by palette template.
    pub sub_palette_effects: BTreeMap<u32, CloSubPalEffect>,
}

/// Replaces the model of one part, and textures on it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CloObjectEffect {
    pub part_index: u8,
    pub model_id: u32,
    pub texture_effects: Vec<CloTextureEffect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CloTextureEffect {
    pub old_texture: u32,
    pub new_texture: u32,
}

/// The colors for one palette template.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CloSubPalEffect {
    /// 0 if the item keeps its own icon.
    pub icon_id: u32,
    pub sub_palettes: Vec<CloSubPalette>,
}

/// Ranges of the wearer's palette that change to a palette from a set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CloSubPalette {
    /// The [`PaletteSet`](super::PaletteSet) that the garment's hue picks from.
    pub palette_set: u32,
    pub ranges: Vec<CloSubPaletteRange>,
}

/// These count single colors. A [`SubPalette`](super::SubPalette) counts groups
/// of 8, so divide by 8 to make one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CloSubPaletteRange {
    pub offset: u32,
    pub num_colors: u32,
}

fn read_object_effect<R: Read>(r: &mut R) -> Result<CloObjectEffect> {
    let part_index = r.read_u32::<LittleEndian>()?;
    let part_index = u8::try_from(part_index)
        .map_err(|_| invalid_data(format!("part {part_index} doesn't fit in a byte")))?;
    Ok(CloObjectEffect {
        part_index,
        model_id: r.read_u32::<LittleEndian>()?,
        texture_effects: read_plain_array(r, read_texture_effect)?,
    })
}

fn read_texture_effect<R: Read>(r: &mut R) -> Result<CloTextureEffect> {
    Ok(CloTextureEffect {
        old_texture: r.read_u32::<LittleEndian>()?,
        new_texture: r.read_u32::<LittleEndian>()?,
    })
}

fn read_sub_pal_effect<R: Read>(r: &mut R) -> Result<CloSubPalEffect> {
    Ok(CloSubPalEffect {
        icon_id: r.read_u32::<LittleEndian>()?,
        sub_palettes: read_plain_array(r, read_sub_palette)?,
    })
}

fn read_sub_palette<R: Read>(r: &mut R) -> Result<CloSubPalette> {
    let ranges = read_plain_array(r, read_range)?;
    Ok(CloSubPalette {
        palette_set: r.read_u32::<LittleEndian>()?,
        ranges,
    })
}

fn read_range<R: Read>(r: &mut R) -> Result<CloSubPaletteRange> {
    Ok(CloSubPaletteRange {
        offset: r.read_u32::<LittleEndian>()?,
        num_colors: r.read_u32::<LittleEndian>()?,
    })
}

impl DatFileRead for ClothingTable {
    fn read<R: Read>(r: &mut R) -> Result<Self> {
        Ok(Self {
            base_effects: read_packed_hash_table(r, |r| read_plain_array(r, read_object_effect))?,
            sub_palette_effects: read_packed_hash_table(r, read_sub_pal_effect)?,
        })
    }
}
