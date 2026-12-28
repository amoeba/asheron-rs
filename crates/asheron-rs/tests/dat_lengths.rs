//! Tests that lengths in .dat files that are wrong are errors, instead of panics or
//! allocations for data that isn't there

use asheron_rs::dat::reader::dat_block_reader::DatBlockReader;
use asheron_rs::dat::reader::range_reader::RangeReaderSync;
use asheron_rs::dat::reader::sync_dat_file_reader::SyncDatFileReader;
use asheron_rs::dat::reader::sync_file_reader::SyncFileRangeReader;
use asheron_rs::dat::{DatFileRead, Texture};
use std::io::{Cursor, ErrorKind};

const BLOCK_SIZE: u32 = 16;

/// Blocks of 12 bytes of data each, which start with the offset of the next one
fn blocks(next_offsets: &[u32]) -> Vec<u8> {
    let mut file = Vec::new();
    for (index, next) in next_offsets.iter().enumerate() {
        file.extend(next.to_le_bytes());
        file.extend([index as u8; 12]);
    }
    file
}

/// Reads a file that starts at the first block, with each of the readers
fn read(file: &[u8], size: u32, block_size: u32) -> Vec<Result<Vec<u8>, String>> {
    read_at(file, 0, size, block_size)
}

fn read_at(file: &[u8], offset: u32, size: u32, block_size: u32) -> Vec<Result<Vec<u8>, String>> {
    let read_file = || {
        SyncDatFileReader::new(size as usize, block_size as usize)?
            .read_file(&mut SyncFileRangeReader::new(Cursor::new(file)), offset)
    };
    let results = [
        DatBlockReader::read(&mut Cursor::new(file), offset, size, block_size),
        read_file(),
    ];
    #[cfg(feature = "dat-tokio")]
    let results = results
        .into_iter()
        .chain(read_async(file, offset, size, block_size));
    results
        .into_iter()
        .map(|result| result.map_err(|e| e.to_string()))
        .collect()
}

#[cfg(feature = "dat-tokio")]
fn read_async(
    file: &[u8],
    offset: u32,
    size: u32,
    block_size: u32,
) -> [Result<Vec<u8>, Box<dyn std::error::Error>>; 2] {
    use asheron_rs::dat::reader::{DatFileReader, FileRangeReader};

    let mut reader = FileRangeReader::new(futures::io::Cursor::new(file));
    futures::executor::block_on(async {
        let blocks = DatBlockReader::read_async(&mut reader, offset, size, block_size).await;
        let file = match DatFileReader::new(size as usize, block_size as usize) {
            Ok(mut file_reader) => file_reader.read_file(&mut reader, offset).await,
            Err(e) => Err(e),
        };
        [blocks, file]
    })
}

fn texture(length: i32, data: &[u8]) -> Vec<u8> {
    // Unknown, width, height and PFID_A8R8G8B8
    let mut file = [0, 1, 1, 21, length].map(i32::to_le_bytes).concat();
    file.extend(data);
    file
}

#[test]
fn files_are_read_across_blocks() {
    let file = blocks(&[32, 0, 16]);
    let expected = [[0; 12], [2; 12], [1; 12]].concat();
    for size in 1..=36 {
        for result in read(&file, size, BLOCK_SIZE) {
            assert_eq!(result.unwrap(), expected[..size as usize], "size {size}");
        }
    }
}

#[test]
fn files_longer_than_their_blocks_are_errors() {
    // The last block's next offset is 0, which is the first block here
    for next_offsets in [&[16, 0][..], &[0], &[16, 16], &[16, 1000]] {
        for result in read(&blocks(next_offsets), u32::MAX, BLOCK_SIZE) {
            assert!(result.is_err());
        }
    }
}

#[test]
fn the_last_block_has_no_next_block() {
    // The file is only the second block. Its next offset of 0 isn't the first block
    let file = blocks(&[0, 0]);
    for result in read_at(&file, 16, 12, BLOCK_SIZE) {
        assert_eq!(result.unwrap(), [1; 12]);
    }
    for result in read_at(&file, 16, 13, BLOCK_SIZE) {
        assert!(result.is_err());
    }
}

#[test]
fn blocks_without_room_for_data_are_errors() {
    for block_size in 0..=4 {
        for result in read(&blocks(&[16, 0]), 20, block_size) {
            assert!(result.is_err());
        }
    }
}

#[test]
fn blocks_longer_than_the_file_are_errors() {
    for result in read(&blocks(&[16, 0]), u32::MAX - 4, u32::MAX) {
        assert!(result.is_err());
    }
}

#[test]
fn texture_lengths_are_checked() {
    let data = [1, 2, 3, 4];
    let result = Texture::read(&mut &texture(4, &data)[..]).unwrap();
    assert_eq!(result.data, data);

    let error = Texture::read(&mut &texture(-1, &data)[..]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    let error = Texture::read(&mut &texture(i32::MAX, &data)[..]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::UnexpectedEof);
}

/// Returns fewer bytes than it's asked for at the end of the file, like an HTTP server
struct ShortReader(Vec<u8>);

impl ShortReader {
    fn read(&self, offset: u32, length: usize) -> Vec<u8> {
        let rest = self.0.iter().skip(offset as usize);
        rest.take(length).copied().collect()
    }
}

impl RangeReaderSync for ShortReader {
    fn read_range(
        &mut self,
        offset: u32,
        length: usize,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        Ok(self.read(offset, length))
    }
}

#[cfg(feature = "dat-tokio")]
impl asheron_rs::dat::reader::range_reader::RangeReader for ShortReader {
    async fn read_range(
        &mut self,
        offset: u32,
        length: usize,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        Ok(self.read(offset, length))
    }
}

#[test]
fn blocks_cut_short_are_errors() {
    let mut file = blocks(&[16, 0]);
    file.truncate(27);
    let mut reader = ShortReader(file);
    // The second block has 7 bytes of data left. Sizes near the largest one shouldn't
    // overflow, which sizes in .dat files can reach on 32-bit targets
    for (size, is_ok) in [(19, true), (20, false), (usize::MAX, false)] {
        let mut file_reader = SyncDatFileReader::new(size, BLOCK_SIZE as usize).unwrap();
        let result = file_reader.read_file(&mut reader, 0);
        assert_eq!(result.is_ok(), is_ok, "size {size}");

        #[cfg(feature = "dat-tokio")]
        futures::executor::block_on(async {
            use asheron_rs::dat::reader::DatFileReader;

            let mut file_reader = DatFileReader::new(size, BLOCK_SIZE as usize).unwrap();
            let result = file_reader.read_file(&mut reader, 0).await;
            assert_eq!(result.is_ok(), is_ok, "size {size}");
            let result = DatBlockReader::read_async(&mut reader, 0, size as u32, BLOCK_SIZE).await;
            assert_eq!(result.is_ok(), is_ok, "size {size}");
        });
    }
}
