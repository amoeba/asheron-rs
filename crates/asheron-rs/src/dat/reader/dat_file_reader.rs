#[cfg(feature = "dat-tokio")]
use std::collections::HashSet;

#[cfg(feature = "dat-tokio")]
use crate::dat::reader::{range_reader::RangeReader, types::dat_block::DatBlock};

/// The main API entry point for reading block-based files
#[cfg(feature = "dat-tokio")]
#[derive(Debug)]
pub struct DatFileReader {
    pub size: usize,
    pub block_size: usize,
    pub left_to_read: usize,
}

#[cfg(feature = "dat-tokio")]
impl DatFileReader {
    pub fn new(size: usize, block_size: usize) -> Result<Self, Box<dyn std::error::Error>> {
        if block_size <= 4 {
            return Err("block_size must be more than 4 bytes (for the pointer)".into());
        }
        Ok(Self {
            size,
            block_size,
            left_to_read: size,
        })
    }

    /// Read a file starting at the given offset for the specified total size
    pub async fn read_file<R>(
        &mut self,
        reader: &mut R,
        start_offset: u32,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>>
    where
        R: RangeReader,
    {
        // Grows as blocks are read, because the size can't be trusted
        let mut buffer = Vec::new();
        let mut next_address = start_offset;
        let mut visited = HashSet::new();

        while self.left_to_read > 0 {
            if !visited.insert(next_address) {
                return Err("The file is longer than its blocks".into());
            }
            let block = self.read_block(reader, next_address).await?;
            buffer.extend_from_slice(&block.data);

            if self.left_to_read > 0 {
                next_address = block.next_block_offset
            }
        }

        Ok(buffer)
    }

    /// Read a single block from the given offset
    ///
    /// A block is [ next_offset, data ]. For the last block, the next_offset
    /// is 0
    async fn read_block<R>(
        &mut self,
        reader: &mut R,
        offset: u32,
    ) -> Result<DatBlock, Box<dyn std::error::Error>>
    where
        R: RangeReader,
    {
        // Determine the size of the next read. This is either an entire block
        // when we have more than a block worth of data to read or whatever is
        // left to read (+ 4 bytes for the pointer).
        let data_size = std::cmp::min(self.block_size - 4, self.left_to_read);
        let next_read_size = data_size + 4;
        self.left_to_read -= data_size;

        // Dispatch the read to the underlying read implementation
        let block_data = reader.read_range(offset, next_read_size).await?;

        // Readers can return less than they were asked for at the end of the .dat file.
        // This also means there's always room for the pointer
        if block_data.len() != next_read_size {
            return Err("The block is shorter than expected".into());
        }

        // Create and return the DatBlock
        let next_offset_bytes: [u8; 4] = block_data[0..4].try_into()?;
        let next_block_offset = u32::from_le_bytes(next_offset_bytes);
        let data: Vec<u8> = block_data[4..].to_vec();

        Ok(DatBlock {
            next_block_offset,
            data,
        })
    }
}
