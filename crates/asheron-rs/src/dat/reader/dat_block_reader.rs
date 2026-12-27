use byteorder::{LittleEndian, ReadBytesExt};
use std::{
    collections::HashSet,
    error::Error,
    io::{Read, Seek, SeekFrom},
};

#[cfg(feature = "dat-tokio")]
use crate::dat::reader::range_reader::RangeReader;
use crate::readers::read_bytes;

/// Size of the offset of the next block, at the start of each block
const POINTER_SIZE: u32 = 4;

/// Returns how many bytes of data each block has room for
fn block_data_size(block_size: u32) -> Result<u32, Box<dyn Error>> {
    match block_size.checked_sub(POINTER_SIZE) {
        None | Some(0) => Err("block_size must be more than 4 bytes (for the pointer)".into()),
        Some(size) => Ok(size),
    }
}

#[derive(Debug)]
pub struct DatBlockReader {}

impl DatBlockReader {
    pub fn read<R: Read + Seek>(
        reader: &mut R,
        offset: u32,
        size: u32,
        block_size: u32,
    ) -> Result<Vec<u8>, Box<dyn Error>> {
        let block_data_size = block_data_size(block_size)?;
        // Grows as blocks are read, because the size can't be trusted
        let mut buffer = Vec::new();
        let mut left_to_read = size;
        let mut address = offset;
        let mut visited = HashSet::new();

        while left_to_read > 0 {
            if !visited.insert(address) {
                return Err("The file is longer than its blocks".into());
            }
            reader.seek(SeekFrom::Start(address as u64))?;
            address = reader.read_u32::<LittleEndian>()?;
            let data_size = left_to_read.min(block_data_size);
            buffer.extend(read_bytes(&mut *reader, data_size as usize)?);
            left_to_read -= data_size;
        }
        Ok(buffer)
    }

    #[cfg(feature = "dat-tokio")]
    pub async fn read_async<R: RangeReader>(
        reader: &mut R,
        offset: u32,
        size: u32,
        block_size: u32,
    ) -> Result<Vec<u8>, Box<dyn Error>> {
        let block_data_size = block_data_size(block_size)?;
        // Grows as blocks are read, because the size can't be trusted
        let mut buffer = Vec::new();
        let mut left_to_read = size;
        let mut address = offset;
        let mut visited = HashSet::new();

        while left_to_read > 0 {
            if !visited.insert(address) {
                return Err("The file is longer than its blocks".into());
            }
            let data_size = left_to_read.min(block_data_size);
            let block = reader
                .read_range(address, (POINTER_SIZE + data_size) as usize)
                .await?;
            let (next_address, data) = block
                .split_first_chunk()
                .filter(|(_, data)| data.len() == data_size as usize)
                .ok_or("The block is shorter than expected")?;
            address = u32::from_le_bytes(*next_address);
            buffer.extend(data);
            left_to_read -= data_size;
        }
        Ok(buffer)
    }
}
