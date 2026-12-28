use std::collections::HashSet;

#[derive(Debug)]
pub struct DatBlock {
    /// Pointer to the next block (8 bytes)
    pub next_block_offset: u32,
    /// The actual data content of this block
    pub data: Vec<u8>,
}

/// Checks the offsets of a file's blocks as they're followed
///
/// A file's size can't be trusted. If it's too big, reading would go on past the
/// last block.
#[derive(Default)]
pub(crate) struct BlockChain {
    visited: HashSet<u32>,
}

impl BlockChain {
    /// Checks the offset of the next block to read, which should have more data
    pub(crate) fn visit(&mut self, offset: u32) -> Result<(), &'static str> {
        // The last block's next offset is 0
        let is_past_the_end = offset == 0 && !self.visited.is_empty();
        if is_past_the_end || !self.visited.insert(offset) {
            return Err("The file is longer than its blocks");
        }
        Ok(())
    }
}
