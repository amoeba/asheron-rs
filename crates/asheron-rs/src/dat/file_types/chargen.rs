use byteorder::{LittleEndian, ReadBytesExt};
use std::collections::BTreeMap;
use std::io::{Read, Result, Seek};

#[cfg(feature = "dat-export")]
use serde::Serialize;

use super::common::{
    invalid_data, read_ac_string, read_compressed_u32, read_smart_array, read_smart_array_i32,
    read_smart_array_u32,
};
use super::obj_desc::ObjDesc;

// ── Public serializable types ─────────────────────────────────────────────────

#[derive(Debug)]
#[cfg_attr(feature = "dat-export", derive(Serialize))]
pub struct Quaternion {
    #[cfg_attr(feature = "dat-export", serde(rename = "W"))]
    pub w: f32,
    #[cfg_attr(feature = "dat-export", serde(rename = "X"))]
    pub x: f32,
    #[cfg_attr(feature = "dat-export", serde(rename = "Y"))]
    pub y: f32,
    #[cfg_attr(feature = "dat-export", serde(rename = "Z"))]
    pub z: f32,
}

#[derive(Debug)]
#[cfg_attr(feature = "dat-export", derive(Serialize))]
pub struct Vector3 {
    #[cfg_attr(feature = "dat-export", serde(rename = "X"))]
    pub x: f32,
    #[cfg_attr(feature = "dat-export", serde(rename = "Y"))]
    pub y: f32,
    #[cfg_attr(feature = "dat-export", serde(rename = "Z"))]
    pub z: f32,
}

/// Orientation first (matches expected JSON field order), then origin.
#[derive(Debug)]
#[cfg_attr(feature = "dat-export", derive(Serialize))]
pub struct Frame {
    #[cfg_attr(feature = "dat-export", serde(rename = "Orientation"))]
    pub orientation: Quaternion,
    #[cfg_attr(feature = "dat-export", serde(rename = "Origin"))]
    pub origin: Vector3,
}

#[derive(Debug)]
#[cfg_attr(feature = "dat-export", derive(Serialize))]
pub struct Location {
    #[cfg_attr(feature = "dat-export", serde(rename = "CellId"))]
    pub cell_id: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "Frame"))]
    pub frame: Frame,
}

#[derive(Debug)]
#[cfg_attr(feature = "dat-export", derive(Serialize))]
pub struct StarterArea {
    #[cfg_attr(feature = "dat-export", serde(rename = "Name"))]
    pub name: String,
    #[cfg_attr(feature = "dat-export", serde(rename = "Locations"))]
    pub locations: Vec<Location>,
}

#[derive(Debug)]
#[cfg_attr(feature = "dat-export", derive(Serialize))]
pub struct SkillCost {
    #[cfg_attr(feature = "dat-export", serde(rename = "Id"))]
    pub id: String,
    #[cfg_attr(feature = "dat-export", serde(rename = "NormalCost"))]
    pub normal_cost: i32,
    #[cfg_attr(feature = "dat-export", serde(rename = "PrimaryCost"))]
    pub primary_cost: i32,
}

#[derive(Debug)]
#[cfg_attr(feature = "dat-export", derive(Serialize))]
pub struct TemplateCG {
    #[cfg_attr(feature = "dat-export", serde(rename = "Name"))]
    pub name: String,
    #[cfg_attr(feature = "dat-export", serde(rename = "IconId"))]
    pub icon_id: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "Title"))]
    pub title: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "Strength"))]
    pub strength: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "Endurance"))]
    pub endurance: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "Coordination"))]
    pub coordination: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "Quickness"))]
    pub quickness: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "Focus"))]
    pub focus: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "Self"))]
    pub self_stat: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "NormalSkills"))]
    pub normal_skills: Vec<u32>,
    #[cfg_attr(feature = "dat-export", serde(rename = "PrimarySkills"))]
    pub primary_skills: Vec<u32>,
}

/// Heritage group data as read from the file.
#[derive(Debug)]
#[cfg_attr(feature = "dat-export", derive(Serialize))]
pub struct HeritageGroupCG {
    #[cfg_attr(feature = "dat-export", serde(rename = "Name"))]
    pub name: String,
    #[cfg_attr(feature = "dat-export", serde(rename = "IconId"))]
    pub icon_id: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "AttributeCredits"))]
    pub attribute_credits: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "SkillCredits"))]
    pub skill_credits: u32,
    /// Keyed by skill name string; genders omitted from output (always empty).
    #[cfg_attr(feature = "dat-export", serde(rename = "Skills"))]
    pub skills: BTreeMap<String, SkillCost>,
    #[cfg_attr(feature = "dat-export", serde(rename = "Genders"))]
    pub genders: BTreeMap<String, ()>,
    #[cfg_attr(feature = "dat-export", serde(rename = "Templates"))]
    pub templates: Vec<TemplateCG>,
    #[cfg_attr(feature = "dat-export", serde(rename = "SetupId"))]
    pub setup_id: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "EnvironmentSetupId"))]
    pub env_setup_id: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "PrimaryStartAreas"))]
    pub primary_start_areas: Vec<i32>,
    #[cfg_attr(feature = "dat-export", serde(rename = "SecondaryStartAreas"))]
    pub secondary_start_areas: Vec<i32>,
}

#[derive(Debug)]
#[cfg_attr(feature = "dat-export", derive(Serialize))]
pub struct CharGen {
    #[cfg_attr(feature = "dat-export", serde(rename = "Id"))]
    pub id: u32,
    #[cfg_attr(feature = "dat-export", serde(rename = "HeritageGroups"))]
    pub heritage_groups: Vec<HeritageGroupCG>,
    #[cfg_attr(feature = "dat-export", serde(rename = "StartingAreas"))]
    pub starting_areas: Vec<StarterArea>,
}

// ── Character looks ──────────────────────────────────────────────────────────

/// The looks that a player can pick when creating a character, by heritage group
/// and gender.
///
/// This comes from the same file as [`CharGen`] (`0x0E000002`), which leaves the
/// looks out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct CharGenLooks {
    pub id: u32,
    /// Keyed by the file's heritage group number, which is what clients send.
    pub heritage_groups: BTreeMap<u32, HeritageGroupLooks>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct HeritageGroupLooks {
    pub name: String,
    /// Keyed by the file's gender number, which is what clients send.
    pub genders: BTreeMap<i32, SexCG>,
}

/// The looks for one gender of a heritage group. The choices that clients send
/// are indexes into these lists, except for `clothing_colors`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SexCG {
    pub name: String,
    /// Size as a percentage: 100 is normal.
    pub scale: u32,
    pub setup_id: u32,
    pub sound_table: u32,
    pub icon_id: u32,
    pub base_palette: u32,
    /// A [`PaletteSet`](super::PaletteSet) that the skin hue picks from.
    pub skin_palette_set: u32,
    pub physics_table: u32,
    pub motion_table: u32,
    pub combat_table: u32,
    pub base_obj_desc: ObjDesc,
    /// Each is a [`PaletteSet`](super::PaletteSet) that the hair hue picks from.
    pub hair_colors: Vec<u32>,
    pub hair_styles: Vec<HairStyleCG>,
    /// Each is a palette, not a palette set.
    pub eye_colors: Vec<u32>,
    pub eye_strips: Vec<EyeStripCG>,
    pub nose_strips: Vec<FaceStripCG>,
    pub mouth_strips: Vec<FaceStripCG>,
    pub headgear: Vec<GearCG>,
    pub shirts: Vec<GearCG>,
    pub pants: Vec<GearCG>,
    pub footwear: Vec<GearCG>,
    /// The palette templates that garments can have, which are keys into their
    /// clothing tables. Clients send the palette template itself, not an index.
    pub clothing_colors: Vec<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HairStyleCG {
    pub icon_id: u32,
    /// Whether the eyes use [`EyeStripCG::obj_desc_bald`].
    pub bald: bool,
    /// Replaces [`SexCG::setup_id`].
    pub alternate_setup: Option<u32>,
    pub obj_desc: ObjDesc,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EyeStripCG {
    pub icon_id: u32,
    pub icon_id_bald: u32,
    pub obj_desc: ObjDesc,
    /// Used instead of `obj_desc` when the hair style is bald.
    pub obj_desc_bald: ObjDesc,
}

/// A nose or a mouth.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FaceStripCG {
    pub icon_id: u32,
    pub obj_desc: ObjDesc,
}

/// A garment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GearCG {
    pub name: String,
    /// The file that says how the garment looks, by setup and color.
    pub clothing_table: u32,
    /// The weenie class ID of the item that the player gets.
    pub weenie_default: u32,
}

impl CharGenLooks {
    /// Reads the looks, starting after the file's first 4 bytes, like
    /// [`CharGen::read`].
    pub fn read<R: Read + Seek>(r: &mut R) -> Result<Self> {
        let (_, looks) = read_file(r)?;
        Ok(looks)
    }
}

// ── Parsing ───────────────────────────────────────────────────────────────────

fn read_location<R: Read>(r: &mut R) -> Result<Location> {
    let cell_id = r.read_u32::<LittleEndian>()?;
    let ox = r.read_f32::<LittleEndian>()?;
    let oy = r.read_f32::<LittleEndian>()?;
    let oz = r.read_f32::<LittleEndian>()?;
    let qw = r.read_f32::<LittleEndian>()?;
    let qx = r.read_f32::<LittleEndian>()?;
    let qy = r.read_f32::<LittleEndian>()?;
    let qz = r.read_f32::<LittleEndian>()?;
    Ok(Location {
        cell_id,
        frame: Frame {
            orientation: Quaternion {
                w: qw,
                x: qx,
                y: qy,
                z: qz,
            },
            origin: Vector3 {
                x: ox,
                y: oy,
                z: oz,
            },
        },
    })
}

fn read_starter_area<R: Read>(r: &mut R) -> Result<StarterArea> {
    let name = read_ac_string(r)?;
    let locations = read_smart_array(r, read_location)?;
    Ok(StarterArea { name, locations })
}

fn skill_id_to_name(id: u32) -> String {
    use crate::enums::SkillId;
    SkillId::try_from(id as i32)
        .map(|s| format!("{}", s))
        .unwrap_or_else(|_| format!("Skill_{}", id))
}

fn read_skill_cg<R: Read>(r: &mut R) -> Result<(String, SkillCost)> {
    let skill_num = r.read_u32::<LittleEndian>()?;
    let normal_cost = r.read_i32::<LittleEndian>()?;
    let primary_cost = r.read_i32::<LittleEndian>()?;
    let name = skill_id_to_name(skill_num);
    Ok((
        name.clone(),
        SkillCost {
            id: name,
            normal_cost,
            primary_cost,
        },
    ))
}

fn read_template_cg<R: Read>(r: &mut R) -> Result<TemplateCG> {
    let name = read_ac_string(r)?;
    let icon_id = r.read_u32::<LittleEndian>()?;
    let title = r.read_u32::<LittleEndian>()?;
    let strength = r.read_u32::<LittleEndian>()?;
    let endurance = r.read_u32::<LittleEndian>()?;
    let coordination = r.read_u32::<LittleEndian>()?;
    let quickness = r.read_u32::<LittleEndian>()?;
    let focus = r.read_u32::<LittleEndian>()?;
    let self_stat = r.read_u32::<LittleEndian>()?;
    let normal_skills = read_smart_array_u32(r)?;
    let primary_skills = read_smart_array_u32(r)?;
    Ok(TemplateCG {
        name,
        icon_id,
        title,
        strength,
        endurance,
        coordination,
        quickness,
        focus,
        self_stat,
        normal_skills,
        primary_skills,
    })
}

fn read_hair_style_cg<R: Read + Seek>(r: &mut R) -> Result<HairStyleCG> {
    let icon_id = r.read_u32::<LittleEndian>()?;
    let bald = r.read_u8()? != 0;
    let alternate_setup = r.read_u32::<LittleEndian>()?;
    Ok(HairStyleCG {
        icon_id,
        bald,
        alternate_setup: (alternate_setup != 0).then_some(alternate_setup),
        obj_desc: ObjDesc::read(r)?,
    })
}

fn read_eye_strip_cg<R: Read + Seek>(r: &mut R) -> Result<EyeStripCG> {
    Ok(EyeStripCG {
        icon_id: r.read_u32::<LittleEndian>()?,
        icon_id_bald: r.read_u32::<LittleEndian>()?,
        obj_desc: ObjDesc::read(r)?,
        obj_desc_bald: ObjDesc::read(r)?,
    })
}

fn read_face_strip_cg<R: Read + Seek>(r: &mut R) -> Result<FaceStripCG> {
    Ok(FaceStripCG {
        icon_id: r.read_u32::<LittleEndian>()?,
        obj_desc: ObjDesc::read(r)?,
    })
}

fn read_gear_cg<R: Read>(r: &mut R) -> Result<GearCG> {
    Ok(GearCG {
        name: read_ac_string(r)?,
        clothing_table: r.read_u32::<LittleEndian>()?,
        weenie_default: r.read_u32::<LittleEndian>()?,
    })
}

fn read_sex_cg<R: Read + Seek>(r: &mut R) -> Result<SexCG> {
    Ok(SexCG {
        name: read_ac_string(r)?,
        scale: r.read_u32::<LittleEndian>()?,
        setup_id: r.read_u32::<LittleEndian>()?,
        sound_table: r.read_u32::<LittleEndian>()?,
        icon_id: r.read_u32::<LittleEndian>()?,
        base_palette: r.read_u32::<LittleEndian>()?,
        skin_palette_set: r.read_u32::<LittleEndian>()?,
        physics_table: r.read_u32::<LittleEndian>()?,
        motion_table: r.read_u32::<LittleEndian>()?,
        combat_table: r.read_u32::<LittleEndian>()?,
        base_obj_desc: ObjDesc::read(r)?,
        hair_colors: read_smart_array_u32(r)?,
        hair_styles: read_smart_array(r, read_hair_style_cg)?,
        eye_colors: read_smart_array_u32(r)?,
        eye_strips: read_smart_array(r, read_eye_strip_cg)?,
        nose_strips: read_smart_array(r, read_face_strip_cg)?,
        mouth_strips: read_smart_array(r, read_face_strip_cg)?,
        headgear: read_smart_array(r, read_gear_cg)?,
        shirts: read_smart_array(r, read_gear_cg)?,
        pants: read_smart_array(r, read_gear_cg)?,
        footwear: read_smart_array(r, read_gear_cg)?,
        clothing_colors: read_smart_array_u32(r)?,
    })
}

fn read_heritage_group<R: Read + Seek>(r: &mut R) -> Result<(HeritageGroupCG, HeritageGroupLooks)> {
    let name = read_ac_string(r)?;
    let icon_id = r.read_u32::<LittleEndian>()?;
    let setup_id = r.read_u32::<LittleEndian>()?;
    let env_setup_id = r.read_u32::<LittleEndian>()?;
    let attribute_credits = r.read_u32::<LittleEndian>()?;
    let skill_credits = r.read_u32::<LittleEndian>()?;

    let primary_start_areas = read_smart_array_i32(r)?;
    let secondary_start_areas = read_smart_array_i32(r)?;

    let n_skills = read_compressed_u32(r)? as usize;
    let mut skills = BTreeMap::new();
    for _ in 0..n_skills {
        let (name, cost) = read_skill_cg(r)?;
        skills.insert(name, cost);
    }

    let templates = read_smart_array(r, read_template_cg)?;

    // Skip 1 unknown byte (ACE comment: "0x01 byte here, not sure what/why")
    r.read_u8()?;

    // Genders (SmartArray<i32 key, SexCG value>)
    let mut looks = HeritageGroupLooks {
        name: name.clone(),
        genders: BTreeMap::new(),
    };
    for _ in 0..read_compressed_u32(r)? {
        let key = r.read_i32::<LittleEndian>()?;
        if looks.genders.insert(key, read_sex_cg(r)?).is_some() {
            return Err(invalid_data(format!("{name} has gender {key} twice")));
        }
    }

    let group = HeritageGroupCG {
        name,
        icon_id,
        attribute_credits,
        skill_credits,
        skills,
        genders: BTreeMap::new(), // always empty in output
        templates,
        setup_id,
        env_setup_id,
        primary_start_areas,
        secondary_start_areas,
    };
    Ok((group, looks))
}

fn read_file<R: Read + Seek>(r: &mut R) -> Result<(CharGen, CharGenLooks)> {
    // The outer DatFile wrapper already consumed the first 4 bytes (file ID).
    // The chargen file then stores the same ID again as the first field.
    let id = r.read_u32::<LittleEndian>()?;

    let starting_areas = read_smart_array(r, read_starter_area)?;

    // Skip 1 byte before heritage groups (ACE: "Not sure what this byte is")
    r.read_u8()?;

    // Heritage groups (SmartArray<u32 key, HeritageGroupCG value>)
    let mut heritage_groups = Vec::new();
    let mut looks = CharGenLooks {
        id,
        heritage_groups: BTreeMap::new(),
    };
    for _ in 0..read_compressed_u32(r)? {
        let key = r.read_u32::<LittleEndian>()?;
        let (group, group_looks) = read_heritage_group(r)?;
        heritage_groups.push(group);
        if looks.heritage_groups.insert(key, group_looks).is_some() {
            return Err(invalid_data(format!("heritage group {key} is there twice")));
        }
    }

    let chargen = CharGen {
        id,
        heritage_groups,
        starting_areas,
    };
    Ok((chargen, looks))
}

impl CharGen {
    /// Reads the file, starting after its first 4 bytes. They hold the file's ID,
    /// which the file then repeats.
    ///
    /// This leaves out what players can look like. See [`CharGenLooks`].
    pub fn read<R: Read + Seek>(r: &mut R) -> Result<Self> {
        let (chargen, _) = read_file(r)?;
        Ok(chargen)
    }
}

#[cfg(feature = "dat-export")]
impl super::Exportable for CharGen {
    fn export_to_path(&self, path: &str) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(path, json)
    }

    fn file_extension(&self) -> &str {
        "json"
    }
}
