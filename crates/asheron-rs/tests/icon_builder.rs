//! Tests that `IconBuilder` reads textures from the blocks of a .dat file
#![cfg(all(feature = "dat-export", feature = "dat-tokio"))]

use asheron_rs::dat::reader::FileRangeReader;
use asheron_rs::dat::reader::types::dat_database_header::DAT_HEADER_OFFSET;
use asheron_rs::dat::reader::types::dat_directory::DAT_DIRECTORY_HEADER_OBJECT_SIZE;
use asheron_rs::dat::{DatDatabase, IconBuilder, SurfacePixelFormat, Texture};
use std::path::Path;
use tokio_util::compat::TokioAsyncReadCompatExt;

const BLOCK_SIZE: usize = 256;
const ICON_ID: u32 = 0x0600_0001;
const UNDERLAY_ID: u32 = 0x0600_0002;

/// Adds a file to a .dat file, returning the offset of its first block
///
/// The last block is added first, so the blocks aren't in order.
fn add_file(dat: &mut Vec<u8>, data: &[u8]) -> u32 {
    let mut next_offset = 0u32;
    for chunk in data.chunks(BLOCK_SIZE - 4).rev() {
        let offset = dat.len() as u32;
        dat.extend(next_offset.to_le_bytes());
        dat.extend(chunk);
        dat.resize(offset as usize + BLOCK_SIZE, 0xEE);
        next_offset = offset;
    }
    next_offset
}

/// A texture file, and the pixels in it
fn texture(id: u32, [width, height]: [u32; 2]) -> (Vec<u8>, Vec<u8>) {
    let pixels: Vec<u8> = (0..width * height * 4)
        .map(|i| (i * 7 + id) as u8)
        .collect();
    let format = SurfacePixelFormat::PFID_A8R8G8B8 as u32;
    let fields = [id, 6, width, height, format, pixels.len() as u32];
    let mut file = fields.map(u32::to_le_bytes).concat();
    file.extend(&pixels);
    (file, pixels)
}

/// Makes a .dat file with only these files in it
fn dat_file(files: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut dat = vec![0; BLOCK_SIZE * 2];

    // No subdirectories, then the count and the entries
    let mut directory = vec![0; 62 * 4];
    directory.extend((files.len() as u32).to_le_bytes());
    for (id, data) in files {
        let offset = add_file(&mut dat, data);
        let entry = [0, *id, offset, data.len() as u32, 0, 0];
        directory.extend(entry.map(u32::to_le_bytes).concat());
    }
    directory.resize(DAT_DIRECTORY_HEADER_OBJECT_SIZE as usize, 0);
    let directory_offset = add_file(&mut dat, &directory);

    let header = DAT_HEADER_OFFSET as usize;
    dat[header + 4..header + 8].copy_from_slice(&(BLOCK_SIZE as u32).to_le_bytes());
    dat[header + 32..header + 36].copy_from_slice(&directory_offset.to_le_bytes());
    dat
}

fn check(texture: &Texture, [width, height]: [i32; 2], pixels: &[u8]) {
    assert_eq!([texture.width, texture.height], [width, height]);
    assert_eq!(texture.format, SurfacePixelFormat::PFID_A8R8G8B8);
    assert_eq!(texture.data, pixels);
}

#[tokio::test]
async fn textures_are_read_from_their_blocks() {
    // The icon has several blocks, and the underlay has one
    let (icon_file, icon_pixels) = texture(ICON_ID, [16, 12]);
    let (underlay_file, underlay_pixels) = texture(UNDERLAY_ID, [4, 3]);
    assert!(icon_file.len() > BLOCK_SIZE * 2 && underlay_file.len() < BLOCK_SIZE);
    let dat = dat_file(&[(ICON_ID, icon_file), (UNDERLAY_ID, underlay_file)]);

    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("icon_builder.dat");
    std::fs::write(&path, dat).unwrap();
    let file = tokio::fs::File::open(&path).await.unwrap();
    let database = DatDatabase::read_async(&mut FileRangeReader::new(file.compat()))
        .await
        .unwrap();

    let icon = IconBuilder::new(ICON_ID)
        .with_underlay(UNDERLAY_ID)
        .build(&database, path.to_str().unwrap())
        .await
        .unwrap();
    assert_eq!([icon.width, icon.height], [16, 12]);
    check(&icon.icon, [16, 12], &icon_pixels);
    check(&icon.underlay.unwrap(), [4, 3], &underlay_pixels);
}
