use std::io::{Cursor, Read};

#[cfg(not(target_arch = "wasm32"))]
use std::fs::File;
#[cfg(not(target_arch = "wasm32"))]
use std::io::BufReader;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;

use crate::readers::read_bytes;

/// Represents a single packet from a pcap file
#[derive(Debug, Clone)]
pub struct Packet {
    /// Timestamp (seconds)
    pub ts_sec: u32,
    /// Timestamp (microseconds)
    pub ts_usec: u32,
    /// Captured packet data
    pub data: Vec<u8>,
}

/// Iterator over packets in a pcap file
///
/// Some captures have another file header partway through, as if two files were
/// joined together. These are skipped, so packets from the whole file are returned.
pub struct PcapIterator<R: Read> {
    reader: R,
    is_big_endian: bool,
}

impl<R: Read> PcapIterator<R> {
    /// Create a new pcap iterator from a reader
    pub fn new(mut reader: R) -> std::io::Result<Self> {
        // Read and parse pcap file header (24 bytes)
        let mut header = [0u8; 24];
        reader.read_exact(&mut header)?;

        let is_big_endian = magic_endianness(&header).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid pcap magic number")
        })?;

        Ok(PcapIterator {
            reader,
            is_big_endian,
        })
    }

    /// Create a new pcap iterator from a byte slice (WASM-compatible)
    pub fn from_bytes(bytes: &[u8]) -> std::io::Result<PcapIterator<Cursor<&[u8]>>> {
        let cursor = Cursor::new(bytes);
        PcapIterator::new(cursor)
    }

    fn read_u32(&self, bytes: &[u8]) -> u32 {
        let val = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        if self.is_big_endian {
            val.swap_bytes()
        } else {
            val
        }
    }
}

/// Returns whether a pcap file header is big-endian, or `None` if it isn't one
///
/// The magic bytes are always stored in the file's native endianness.
fn magic_endianness(header: &[u8]) -> Option<bool> {
    match u32::from_le_bytes([header[0], header[1], header[2], header[3]]) {
        0xa1b2c3d4 => Some(false),
        0xd4c3b2a1 => Some(true),
        _ => None,
    }
}

impl<R: Read> Iterator for PcapIterator<R> {
    type Item = std::io::Result<Packet>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut packet_header = [0u8; 16];
        let result = loop {
            let result = self.reader.read_exact(&mut packet_header);
            if result.is_err() {
                break result;
            }
            // As a timestamp, the magic number would be decades after these captures
            let Some(is_big_endian) = magic_endianness(&packet_header) else {
                break result;
            };
            self.is_big_endian = is_big_endian;
            // A file header is 8 bytes longer than a packet header
            if let Err(e) = self.reader.read_exact(&mut [0u8; 8]) {
                break Err(e);
            }
        };
        match result {
            Ok(()) => {
                let ts_sec = self.read_u32(&packet_header[0..4]);
                let ts_usec = self.read_u32(&packet_header[4..8]);
                let incl_len = self.read_u32(&packet_header[8..12]);

                // Read packet data
                match read_bytes(&mut self.reader, incl_len as usize) {
                    Ok(data) => Some(Ok(Packet {
                        ts_sec,
                        ts_usec,
                        data,
                    })),
                    Err(e) => Some(Err(e)),
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => None,
            Err(e) => Some(Err(e)),
        }
    }
}

/// Open a pcap file and return an iterator over its packets
///
/// This function is only available on non-WASM targets.
/// For WASM compatibility, use `PcapIterator::from_bytes()` instead.
#[cfg(not(target_arch = "wasm32"))]
pub fn open<P: AsRef<Path>>(path: P) -> std::io::Result<PcapIterator<BufReader<File>>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    PcapIterator::new(reader)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(big_endian: bool, packets: &[(u32, &[u8])]) -> Vec<u8> {
        let bytes = |value: u32| {
            if big_endian {
                value.to_be_bytes()
            } else {
                value.to_le_bytes()
            }
        };
        let mut file: Vec<u8> = [0xa1b2c3d4, 0x0002_0004, 0, 0, 65535, 1]
            .into_iter()
            .flat_map(bytes)
            .collect();
        for (ts_sec, data) in packets {
            let len = data.len() as u32;
            file.extend([*ts_sec, 0, len, len].into_iter().flat_map(bytes));
            file.extend(*data);
        }
        file
    }

    fn read(file: &[u8]) -> Vec<(u32, Vec<u8>)> {
        PcapIterator::new(file)
            .unwrap()
            .map(|packet| packet.unwrap())
            .map(|packet| (packet.ts_sec, packet.data))
            .collect()
    }

    #[test]
    fn reads_packets_after_another_file_header() {
        let joined = [
            file(false, &[(1, b"a")]),
            file(false, &[]),
            file(true, &[(2, b"bc")]),
        ]
        .concat();
        assert_eq!(read(&joined), [(1, b"a".to_vec()), (2, b"bc".to_vec())]);
    }

    #[test]
    fn stops_at_cut_off_file_header() {
        let mut joined = [file(false, &[(1, b"a")]), file(false, &[])].concat();
        joined.pop();
        assert_eq!(read(&joined), [(1, b"a".to_vec())]);
    }

    #[test]
    fn packet_longer_than_the_file_is_an_error() {
        let mut file = file(false, &[(1, b"a")]);
        // The packet's captured length, after its two timestamp fields
        file[32..36].copy_from_slice(&u32::MAX.to_le_bytes());
        let error = PcapIterator::new(&file[..])
            .unwrap()
            .next()
            .unwrap()
            .unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
    }

    #[test]
    fn rejects_other_files() {
        assert!(PcapIterator::new(&[0u8; 24][..]).is_err());
    }
}
