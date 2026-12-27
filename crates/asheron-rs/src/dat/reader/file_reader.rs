#[cfg(feature = "dat-tokio")]
use futures::io::{AsyncRead, AsyncReadExt, AsyncSeek, AsyncSeekExt, SeekFrom};

#[cfg(feature = "dat-tokio")]
use crate::dat::reader::range_reader::RangeReader;
#[cfg(feature = "dat-tokio")]
use crate::readers::initial_buffer;

/// File-based implementation of RangeReader using seek
#[cfg(feature = "dat-tokio")]
pub struct FileRangeReader<R> {
    reader: R,
}

#[cfg(feature = "dat-tokio")]
impl<R> FileRangeReader<R>
where
    R: AsyncRead + AsyncSeek + Unpin + Send,
{
    pub fn new(reader: R) -> Self {
        Self { reader }
    }
}

#[cfg(feature = "dat-tokio")]
impl<R> RangeReader for FileRangeReader<R>
where
    R: AsyncRead + AsyncSeek + Unpin + Send,
{
    async fn read_range(
        &mut self,
        offset: u32,
        length: usize,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        // Seek to the position
        self.reader.seek(SeekFrom::Start(offset.into())).await?;

        // Read exactly the requested bytes, without trusting the length
        let mut buffer = initial_buffer(length);
        (&mut self.reader)
            .take(length as u64)
            .read_to_end(&mut buffer)
            .await?;
        if buffer.len() < length {
            return Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof).into());
        }

        Ok(buffer)
    }
}
