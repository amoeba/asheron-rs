pub mod chargen;
pub mod clothing_table;
pub(crate) mod common;
pub mod dat_file;
pub mod env_cell;
pub mod obj_desc;
pub mod palette_set;
pub mod spell_table;
pub mod texture;

// Re-export commonly used types
pub use chargen::{
    CharGen, CharGenLooks, EyeStripCG, FaceStripCG, GearCG, HairStyleCG, HeritageGroupLooks, SexCG,
};
pub use clothing_table::{
    CloObjectEffect, CloSubPalEffect, CloSubPalette, CloSubPaletteRange, CloTextureEffect,
    ClothingTable,
};
pub use dat_file::{DatFile, DatFileRead};
pub use env_cell::{CellFrame, CellPortal, EnvCell, StaticObject};
pub use obj_desc::{AnimationPartChange, ObjDesc, SubPalette, TextureMapChange};
pub use palette_set::PaletteSet;
pub use spell_table::SpellTable;
pub use texture::Texture;

#[cfg(feature = "dat-export")]
use std::io::Error;

/// Trait for DAT file types that can be exported to disk
#[cfg(feature = "dat-export")]
pub trait Exportable {
    /// Export the file to the given path
    fn export_to_path(&self, path: &str) -> Result<(), Error>;

    /// Get the file extension for this exportable type (e.g., "png", "bin")
    fn file_extension(&self) -> &str;
}
