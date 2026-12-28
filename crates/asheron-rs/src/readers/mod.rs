use crate::types::{PHashTable, PackableHashTable, PackableList};
use encoding_rs::WINDOWS_1252;
use std::cmp::Eq;
use std::collections::HashMap;
use std::error::Error;
use std::hash::Hash;
use std::io::{self, Read};

pub mod alignment;
pub mod traits;
pub use alignment::{align, align_dword, align_qword, align_word};
pub use traits::{ACDataType, ACReader};

/// The most items to allocate room for before reading any of them
///
/// Counts come from the data being read, so they can't be trusted. Collections
/// with more items than this grow as the items are read.
const MAX_INITIAL_CAPACITY: usize = 1024;

/// Capacity to start a collection with, given the count its data claims
fn initial_capacity(count: usize) -> usize {
    count.min(MAX_INITIAL_CAPACITY)
}

/// The most bytes to allocate before reading any of them, for the same reason
const MAX_INITIAL_BYTES: usize = 64 * 1024;

/// An empty buffer to read `len` bytes into, without trusting `len`
///
/// Most lengths fit in it, so the data can be read all at once.
pub(crate) fn initial_buffer(len: usize) -> Vec<u8> {
    Vec::with_capacity(len.min(MAX_INITIAL_BYTES))
}

/// Read exactly `len` bytes, without trusting `len` to be a sensible size
///
/// Past [`MAX_INITIAL_BYTES`], memory is only allocated for data that's really
/// there, so a length that's too big is an `UnexpectedEof` error instead of a panic or an abort.
pub(crate) fn read_bytes<R: Read>(reader: R, len: usize) -> io::Result<Vec<u8>> {
    let mut buf = initial_buffer(len);
    reader.take(len as u64).read_to_end(&mut buf)?;
    if buf.len() < len {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            format!("expected {len} bytes, but only {} were left", buf.len()),
        ));
    }
    Ok(buf)
}

/// Read an item of type T from the reader
pub fn read_item<T: ACDataType>(reader: &mut dyn ACReader) -> Result<T, Box<dyn Error>> {
    T::read(reader)
}

// Implement ACDataType for primitive types
impl ACDataType for u8 {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn Error>> {
        read_u8(reader)
    }
}

impl ACDataType for i8 {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn Error>> {
        read_i8(reader)
    }
}

impl ACDataType for u16 {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn Error>> {
        read_u16(reader)
    }
}

impl ACDataType for i16 {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn Error>> {
        read_i16(reader)
    }
}

impl ACDataType for u32 {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn Error>> {
        read_u32(reader)
    }
}

impl ACDataType for i32 {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn Error>> {
        read_i32(reader)
    }
}

impl ACDataType for u64 {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn Error>> {
        read_u64(reader)
    }
}

impl ACDataType for i64 {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn Error>> {
        read_i64(reader)
    }
}

impl ACDataType for f32 {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn Error>> {
        read_f32(reader)
    }
}

impl ACDataType for f64 {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn Error>> {
        read_f64(reader)
    }
}

impl ACDataType for bool {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn Error>> {
        read_bool(reader)
    }
}

impl ACDataType for String {
    fn read(reader: &mut dyn ACReader) -> Result<Self, Box<dyn Error>> {
        read_string(reader)
    }
}

/// Read a single byte (u8)
pub fn read_u8(reader: &mut dyn ACReader) -> Result<u8, Box<dyn Error>> {
    let mut buf = [0u8; 1];
    reader.read_exact(&mut buf)?;
    Ok(buf[0])
}

/// Read a signed byte (i8)
pub fn read_i8(reader: &mut dyn ACReader) -> Result<i8, Box<dyn Error>> {
    let mut buf = [0u8; 1];
    reader.read_exact(&mut buf)?;
    Ok(i8::from_le_bytes(buf))
}

/// Read a 16-bit unsigned integer (u16, little-endian)
pub fn read_u16(reader: &mut dyn ACReader) -> Result<u16, Box<dyn Error>> {
    let mut buf = [0u8; 2];
    reader.read_exact(&mut buf)?;
    Ok(u16::from_le_bytes(buf))
}

/// Read a 16-bit signed integer (i16, little-endian)
pub fn read_i16(reader: &mut dyn ACReader) -> Result<i16, Box<dyn Error>> {
    let mut buf = [0u8; 2];
    reader.read_exact(&mut buf)?;
    Ok(i16::from_le_bytes(buf))
}

/// Read a 32-bit unsigned integer (u32, little-endian)
pub fn read_u32(reader: &mut dyn ACReader) -> Result<u32, Box<dyn Error>> {
    let mut buf = [0u8; 4];
    reader.read_exact(&mut buf)?;
    Ok(u32::from_le_bytes(buf))
}

/// Read a 32-bit signed integer (i32, little-endian)
pub fn read_i32(reader: &mut dyn ACReader) -> Result<i32, Box<dyn Error>> {
    let mut buf = [0u8; 4];
    reader.read_exact(&mut buf)?;
    Ok(i32::from_le_bytes(buf))
}

/// Read a 64-bit unsigned integer (u64, little-endian)
pub fn read_u64(reader: &mut dyn ACReader) -> Result<u64, Box<dyn Error>> {
    let mut buf = [0u8; 8];
    reader.read_exact(&mut buf)?;
    Ok(u64::from_le_bytes(buf))
}

/// Read a 64-bit signed integer (i64, little-endian)
pub fn read_i64(reader: &mut dyn ACReader) -> Result<i64, Box<dyn Error>> {
    let mut buf = [0u8; 8];
    reader.read_exact(&mut buf)?;
    Ok(i64::from_le_bytes(buf))
}

/// Read a 32-bit floating point number (f32, little-endian)
pub fn read_f32(reader: &mut dyn ACReader) -> Result<f32, Box<dyn Error>> {
    let mut buf = [0u8; 4];
    reader.read_exact(&mut buf)?;
    Ok(f32::from_le_bytes(buf))
}

/// Read a 64-bit floating point number (f64, little-endian)
pub fn read_f64(reader: &mut dyn ACReader) -> Result<f64, Box<dyn Error>> {
    let mut buf = [0u8; 8];
    reader.read_exact(&mut buf)?;
    Ok(f64::from_le_bytes(buf))
}

/// Read a boolean (represented as u32, 0 = false, anything else = true)
///
/// `write_bool` only writes 0 and 1, but emulators send other values for true. For a
/// fellow's `ShareLoot`, ACE sends 2 in `Fellowship_UpdateFellow` and 0x10 in
/// `Fellowship_FullUpdate`. Retail servers only sent 0 and 1 there: 4,257 captures from
/// January 2017 have 119,149 of these messages, checking the first fellow in each.
///
/// This means that a boolean can't show that a message has the wrong layout. Check
/// that all of the message was read instead.
pub fn read_bool(reader: &mut dyn ACReader) -> Result<bool, Box<dyn Error>> {
    Ok(read_u32(reader)? != 0)
}

/// Read a string (16-bit length-prefixed, aligned to 4-byte boundary)
/// Length is encoded as a fixed 2-byte signed integer (Int16)
/// If length is -1, reads a 32-bit length instead (special case for long strings)
pub fn read_string(reader: &mut dyn ACReader) -> Result<String, Box<dyn Error>> {
    let len_i16 = read_i16(reader)?;
    let len = if len_i16 == -1 {
        // Special case: -1 means read a 32-bit length
        let len_i32 = read_i32(reader)?;
        usize::try_from(len_i32)
            .map_err(|_| format!("Invalid string length: {len_i32} (must be >= 0)"))?
    } else if len_i16 < -1 {
        return Err(format!("Invalid string length: {} (must be -1 or >= 0)", len_i16).into());
    } else {
        len_i16 as usize
    };

    let buf = read_bytes(&mut *reader, len)?;

    // Calculate bytes read (including length prefix)
    let bytes_read = if len_i16 == -1 {
        2 + 4 + len // i16 + i32 + string bytes
    } else {
        2 + len // i16 + string bytes
    };

    // Read padding to align to 4 bytes
    let padding = (4 - (bytes_read % 4)) % 4;
    if padding > 0 {
        let mut pad_buf = vec![0u8; padding];
        reader.read_exact(&mut pad_buf)?;
    }

    // Convert from Windows-1252 encoding to UTF-8
    let (cow, _encoding_used, _had_errors) = WINDOWS_1252.decode(&buf);
    Ok(cow.into_owned())
}

/// Read an ObjectId (u32)
pub fn read_object_id(reader: &mut dyn ACReader) -> Result<u32, Box<dyn Error>> {
    read_u32(reader)
}

/// Read a WString (variable-length Unicode string)
/// Length encoding: 1 byte if < 128, or 2 bytes if high bit set in first byte
/// String encoding: UTF-16LE
pub fn read_wstring(reader: &mut dyn ACReader) -> Result<String, Box<dyn Error>> {
    // Read length with variable encoding
    let first_byte = read_u8(reader)?;
    let length = if (first_byte & 0x80) != 0 {
        // High bit set: 2-byte length
        let second_byte = read_u8(reader)?;
        (((first_byte & 0x7f) as usize) << 8) | (second_byte as usize)
    } else {
        // Single byte length
        first_byte as usize
    };

    // Read UTF-16 bytes (2 bytes per character)
    let byte_count = length * 2;
    let buf = read_bytes(&mut *reader, byte_count)?;

    // Decode as UTF-16LE
    let u16_vec: Vec<u16> = buf
        .as_chunks::<2>()
        .0
        .iter()
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect();

    Ok(String::from_utf16(&u16_vec)?)
}

/// Read a String32L (complex packed string format used in Login header packets)
/// Format: u32 data length, followed by packed word string length, then string data
/// The data length includes the packed word's 1 or 2 bytes
pub fn read_string32l(reader: &mut dyn ACReader, pad: bool) -> Result<String, Box<dyn Error>> {
    let data_length = read_u32(reader)? as usize;
    if data_length == 0 {
        return Ok(String::new());
    }

    let length = read_packed_word(reader)? as usize;
    let packed_word_size = if length < 128 { 1 } else { 2 };
    if data_length != packed_word_size + length {
        return Err(format!(
            "String32L has a data length of {data_length} but a string length of {length}"
        )
        .into());
    }
    let bytes_read = 4 + data_length;

    // Read the string, which is in Windows-1252
    let buf = read_bytes(&mut *reader, length)?;
    let string = WINDOWS_1252.decode(&buf).0.into_owned();

    // Apply padding if requested
    if pad {
        let align = bytes_read % 4;
        if align > 0 {
            let mut pad_buf = vec![0u8; 4 - align];
            reader.read_exact(&mut pad_buf)?;
        }
    }

    Ok(string)
}

/// Read a PackedWORD (variable-length i16)
/// Format: 1 byte if value < 128, otherwise 2 bytes with high bit flag
pub fn read_packed_word(reader: &mut dyn ACReader) -> Result<i16, Box<dyn Error>> {
    let mut tmp = read_u8(reader)? as i16;
    if (tmp & 0x80) != 0 {
        tmp = ((tmp & 0x7f) << 8) | (read_u8(reader)? as i16);
    }
    Ok(tmp)
}

/// Read a PackedDWORD (variable-length u32)
/// Format: 2 bytes if high bit not set, otherwise 4 bytes
pub fn read_packed_dword(reader: &mut dyn ACReader) -> Result<u32, Box<dyn Error>> {
    let tmp = read_i16(reader)?;
    if tmp < 0 {
        // Check if high bit is set (negative when interpreted as i16)
        // High bit set: read another 2 bytes
        let high_part = ((tmp as u32) << 16) & 0x7FFF_FFFF;
        let low_part = read_u16(reader)? as u32;
        Ok(high_part | low_part)
    } else {
        Ok(tmp as u32)
    }
}

/// Read a 16-bit unsigned integer (big-endian)
pub fn read_u16_be(reader: &mut dyn ACReader) -> Result<u16, Box<dyn Error>> {
    let mut buf = [0u8; 2];
    reader.read_exact(&mut buf)?;
    Ok(u16::from_be_bytes(buf))
}

/// Read a `List<T>` with a custom element reader function
/// Format: u32 count followed by count items read by the provided function
pub fn read_list_with<T>(
    reader: &mut dyn ACReader,
    mut read_element: impl FnMut(&mut dyn ACReader) -> Result<T, Box<dyn Error>>,
) -> Result<Vec<T>, Box<dyn Error>> {
    let count = read_u32(reader)? as usize;
    let mut list = Vec::with_capacity(initial_capacity(count));
    for _ in 0..count {
        list.push(read_element(reader)?);
    }
    Ok(list)
}

/// Read a `List<T>` where T implements ACDataType
/// Format: u32 count followed by count items
pub fn read_list<T: ACDataType>(reader: &mut dyn ACReader) -> Result<Vec<T>, Box<dyn Error>> {
    let count = read_u32(reader)? as usize;
    let mut list = Vec::with_capacity(initial_capacity(count));
    for _ in 0..count {
        list.push(read_item::<T>(reader)?);
    }
    Ok(list)
}

/// Read a vector of T with a custom element reader function and specified count
/// Format: count items read by the provided function
pub fn read_vec_with<T>(
    reader: &mut dyn ACReader,
    count: usize,
    mut read_element: impl FnMut(&mut dyn ACReader) -> Result<T, Box<dyn Error>>,
) -> Result<Vec<T>, Box<dyn Error>> {
    let mut vec = Vec::with_capacity(initial_capacity(count));
    for _ in 0..count {
        vec.push(read_element(reader)?);
    }
    Ok(vec)
}

/// Read a vector of T where T implements ACDataType and specified count
pub fn read_vec<T: ACDataType>(
    reader: &mut dyn ACReader,
    count: usize,
) -> Result<Vec<T>, Box<dyn Error>> {
    let mut vec = Vec::with_capacity(initial_capacity(count));
    for _ in 0..count {
        vec.push(read_item::<T>(reader)?);
    }
    Ok(vec)
}

/// Read a `PackableList<T>` with a custom element reader function
/// Format: u32 count followed by count items read by the provided function
pub fn read_packable_list_with<T>(
    reader: &mut dyn ACReader,
    mut read_element: impl FnMut(&mut dyn ACReader) -> Result<T, Box<dyn Error>>,
) -> Result<PackableList<T>, Box<dyn Error>> {
    let mut count_buf = [0u8; 4];
    reader.read_exact(&mut count_buf)?;
    let count = u32::from_le_bytes(count_buf) as usize;
    let mut list = Vec::with_capacity(initial_capacity(count));
    for _ in 0..count {
        list.push(read_element(reader)?);
    }
    Ok(PackableList {
        count: count as u32,
        list,
    })
}

/// Read a `PackableList<T>` where T implements ACDataType
/// Format: u32 count followed by count items
pub fn read_packable_list<T: ACDataType>(
    reader: &mut dyn ACReader,
) -> Result<PackableList<T>, Box<dyn Error>> {
    let count = read_u32(reader)? as usize;
    let mut list = Vec::with_capacity(initial_capacity(count));
    for _ in 0..count {
        list.push(read_item::<T>(reader)?);
    }
    Ok(PackableList {
        count: count as u32,
        list,
    })
}

/// Read a PackableHashTable<K, V> with custom key and value reader functions
/// Format: i16 count, i16 max_size, followed by count key-value pairs
/// Note: Matches C# behavior which reads as int16 and ignores max_size validation
pub fn read_packable_hash_table_with<K, V>(
    reader: &mut dyn ACReader,
    mut read_key: impl FnMut(&mut dyn ACReader) -> Result<K, Box<dyn Error>>,
    mut read_value: impl FnMut(&mut dyn ACReader) -> Result<V, Box<dyn Error>>,
) -> Result<PackableHashTable<K, V>, Box<dyn Error>>
where
    K: Eq + Hash,
{
    let mut count_buf = [0u8; 2];
    reader.read_exact(&mut count_buf)?;
    let count = i16::from_le_bytes(count_buf);
    let count = usize::try_from(count)
        .map_err(|_| format!("Invalid PackableHashTable count: {count} (must be >= 0)"))?;

    let mut max_size_buf = [0u8; 2];
    reader.read_exact(&mut max_size_buf)?;
    let max_size = i16::from_le_bytes(max_size_buf) as u16;

    let mut table = HashMap::with_capacity(initial_capacity(count));
    for _ in 0..count {
        let key = read_key(reader)?;
        let value = read_value(reader)?;
        table.insert(key, value);
    }
    Ok(PackableHashTable {
        count: count as u16,
        max_size,
        table,
    })
}

/// Read a PackableHashTable<K, V> where K and V implement ACDataType
/// Format: i16 count, i16 max_size, followed by count key-value pairs
/// Note: Matches C# behavior which reads as int16 and ignores max_size validation
pub fn read_packable_hash_table<K: ACDataType + Eq + Hash, V: ACDataType>(
    reader: &mut dyn ACReader,
) -> Result<PackableHashTable<K, V>, Box<dyn Error>> {
    let mut count_buf = [0u8; 2];
    reader.read_exact(&mut count_buf)?;
    let count = i16::from_le_bytes(count_buf);
    let count = usize::try_from(count)
        .map_err(|_| format!("Invalid PackableHashTable count: {count} (must be >= 0)"))?;

    let mut max_size_buf = [0u8; 2];
    reader.read_exact(&mut max_size_buf)?;
    let max_size = i16::from_le_bytes(max_size_buf) as u16;

    let mut table = HashMap::with_capacity(initial_capacity(count));
    for _ in 0..count {
        let key = read_item::<K>(reader)?;
        let value = read_item::<V>(reader)?;
        table.insert(key, value);
    }
    Ok(PackableHashTable {
        count: count as u16,
        max_size,
        table,
    })
}

/// Read a PHashTable<K, V> with custom key and value reader functions
/// Format: u32 packed_size (with count in lower 24 bits), followed by count key-value pairs
pub fn read_phash_table_with<K, V>(
    reader: &mut dyn ACReader,
    mut read_key: impl FnMut(&mut dyn ACReader) -> Result<K, Box<dyn Error>>,
    mut read_value: impl FnMut(&mut dyn ACReader) -> Result<V, Box<dyn Error>>,
) -> Result<PHashTable<K, V>, Box<dyn Error>>
where
    K: Eq + Hash,
{
    let mut packed_size_buf = [0u8; 4];
    reader.read_exact(&mut packed_size_buf)?;
    let packed_size = u32::from_le_bytes(packed_size_buf);
    let count = (packed_size & 0xFFFFFF) as usize;

    // C# reference implementation does not validate upper byte
    // Upper byte may contain flags or metadata and can legitimately exceed 0x7F
    let _upper_byte = (packed_size >> 24) & 0xFF;

    let mut table = HashMap::with_capacity(initial_capacity(count));
    for _ in 0..count {
        let key = read_key(reader)?;
        let value = read_value(reader)?;
        table.insert(key, value);
    }
    Ok(PHashTable { packed_size, table })
}

/// Read a PHashTable<K, V> where K and V implement ACDataType
/// Format: u32 packed_size (with count in lower 24 bits), followed by count key-value pairs
pub fn read_phash_table<K: ACDataType + Eq + Hash, V: ACDataType>(
    reader: &mut dyn ACReader,
) -> Result<PHashTable<K, V>, Box<dyn Error>> {
    let packed_size = read_u32(reader)?;
    let count = (packed_size & 0xFFFFFF) as usize;

    // C# reference implementation does not validate upper byte
    // Upper byte may contain flags or metadata and can legitimately exceed 0x7F
    let _upper_byte = (packed_size >> 24) & 0xFF;

    let mut table = HashMap::with_capacity(initial_capacity(count));
    for _ in 0..count {
        let key = read_item::<K>(reader)?;
        let value = read_item::<V>(reader)?;
        table.insert(key, value);
    }
    Ok(PHashTable { packed_size, table })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::writers::{write_string, write_string32l, write_wstring};
    use std::io::Cursor;

    fn read<T>(
        data: &[u8],
        read: impl FnOnce(&mut dyn ACReader) -> Result<T, Box<dyn Error>>,
    ) -> Result<T, String> {
        read(&mut Cursor::new(data)).map_err(|e| e.to_string())
    }

    #[test]
    fn test_bool_is_true_for_any_nonzero_value() {
        // Retail servers sent 0 and 1. ACE also sends 2 and 0x10
        for (value, expected) in [(0u32, false), (1, true), (2, true), (0x10, true)] {
            let bytes = value.to_le_bytes();
            assert_eq!(read_bool(&mut Cursor::new(bytes)).unwrap(), expected);
        }
    }

    #[test]
    fn strings_longer_than_the_data_are_errors() {
        // -1, then an i32 length
        let mut long = vec![0xFF, 0xFF];
        long.extend(i32::MAX.to_le_bytes());
        long.extend(b"short");
        assert!(read(&long, read_string).is_err());

        assert!(read(&[0xFF, 0x7F, b'a'], read_string).is_err());
        assert!(read(&[0xFF, 0xFF, b'a', 0], read_wstring).is_err());
        assert!(read(&[0xFF; 32], |r| read_string32l(r, false)).is_err());
    }

    #[test]
    fn bytes_are_read_all_at_once() {
        struct CountReads(usize);
        impl Read for CountReads {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.0 += 1;
                Ok(buf.len())
            }
        }
        let mut reader = CountReads(0);
        assert_eq!(read_bytes(&mut reader, 1024).unwrap().len(), 1024);
        assert_eq!(reader.0, 1);
    }

    #[test]
    fn negative_lengths_are_errors() {
        let error = read(&[0xFF; 32], read_string).unwrap_err();
        assert!(error.contains("Invalid string length: -1"), "{error}");

        let error = read(&[0xFF; 32], read_packable_hash_table::<u32, u32>).unwrap_err();
        assert!(error.contains("count: -1"), "{error}");
        let error = read(&[0xFF; 32], |r| {
            read_packable_hash_table_with(r, read_u32, read_u32)
        })
        .unwrap_err();
        assert!(error.contains("count: -1"), "{error}");
    }

    #[test]
    fn collections_longer_than_the_data_are_errors() {
        let data = [0xFF; 32];
        assert!(read(&data, read_list::<u64>).is_err());
        assert!(read(&data, |r| read_list_with(r, read_u64)).is_err());
        // Asking for this much capacity up front would panic
        assert!(read(&data, |r| read_vec::<u64>(r, usize::MAX)).is_err());
        assert!(read(&data, |r| read_vec_with(r, usize::MAX, read_u64)).is_err());
        assert!(read(&data, read_packable_list::<u64>).is_err());
        assert!(read(&data, |r| read_packable_list_with(r, read_u64)).is_err());
        assert!(read(&data, read_phash_table::<u32, u32>).is_err());
        assert!(read(&data, |r| read_phash_table_with(r, read_u32, read_u32)).is_err());
    }

    #[test]
    fn long_strings_are_read_in_full() {
        // Past i16::MAX, so read_string's i32 length is used
        let value = "a".repeat(40_000);
        let mut writer = Cursor::new(Vec::new());
        write_string(&mut writer, &value).unwrap();
        assert_eq!(read(writer.get_ref(), read_string).unwrap(), value);

        let value = "a".repeat(1_000);
        let mut writer = Cursor::new(Vec::new());
        write_wstring(&mut writer, &value).unwrap();
        assert_eq!(read(writer.get_ref(), read_wstring).unwrap(), value);

        let mut writer = Cursor::new(Vec::new());
        write_string32l(&mut writer, &value, true).unwrap();
        let result = read(writer.get_ref(), |r| read_string32l(r, true));
        assert_eq!(result.unwrap(), value);
    }

    #[test]
    fn collections_over_the_initial_capacity_are_read_in_full() {
        let items: Vec<u32> = (0..MAX_INITIAL_CAPACITY as u32 * 3).collect();
        let mut data = (items.len() as u32).to_le_bytes().to_vec();
        data.extend(items.iter().flat_map(|item| item.to_le_bytes()));

        assert_eq!(read(&data, read_list::<u32>).unwrap(), items);
        assert_eq!(read(&data, read_packable_list::<u32>).unwrap().list, items);
    }
}
