pub mod enums;
pub mod file_types;
pub mod reader;

#[cfg(feature = "dat-core")]
pub mod utils;

#[cfg(feature = "dat-export")]
pub mod icon;

// Re-export commonly used types
pub use enums::*;
pub use file_types::{
    AnimationPartChange, CellFrame, CellPortal, CharGen, CharGenLooks, CloObjectEffect,
    CloSubPalEffect, CloSubPalette, CloSubPaletteRange, CloTextureEffect, ClothingTable, DatFile,
    DatFileRead, EnvCell, EyeStripCG, FaceStripCG, GearCG, HairStyleCG, HeritageGroupLooks,
    ObjDesc, PaletteSet, SexCG, SpellTable, StaticObject, SubPalette, Texture, TextureMapChange,
};
pub use reader::{
    DatBlock, DatDatabase, DatDatabaseHeader, DatDirectory, DatDirectoryEntry, DatDirectoryHeader,
};

#[cfg(feature = "dat-core")]
pub use utils::find_file_by_id;

#[cfg(feature = "dat-export")]
pub use icon::{Icon, IconBuilder};

#[cfg(feature = "dat-export")]
pub use file_types::Exportable;
