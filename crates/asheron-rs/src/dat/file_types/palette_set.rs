use std::io::{Read, Result};

use super::common::read_plain_array_u32;
use super::dat_file::DatFileRead;

/// A list of palettes, one of which is picked by a hue from 0 to 1. Files of this
/// type have IDs that start with `0x0F`.
///
/// Read it with [`DatFile`](super::DatFile), which reads the file's ID.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaletteSet {
    /// Palette IDs, with their `0x04` prefix.
    pub palettes: Vec<u32>,
}

impl PaletteSet {
    /// The palette that a hue picks, or `None` if the set is empty or the hue
    /// isn't a number from 0 to 1.
    ///
    /// This is the retail client's `PalSet::GetPaletteID`, according to ACE.
    pub fn palette_for_hue(&self, hue: f64) -> Option<u32> {
        // This also rejects NaN.
        if !(0.0..=1.0).contains(&hue) {
            return None;
        }
        let index = (self.palettes.len() as f64 - 0.000001) * hue;
        self.palettes.get(index as usize).copied()
    }
}

impl DatFileRead for PaletteSet {
    fn read<R: Read>(r: &mut R) -> Result<Self> {
        Ok(Self {
            palettes: read_plain_array_u32(r)?,
        })
    }
}
