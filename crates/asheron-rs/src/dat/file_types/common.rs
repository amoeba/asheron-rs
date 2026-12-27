use byteorder::{LittleEndian, ReadBytesExt};
use std::collections::BTreeMap;
use std::io::{Error, ErrorKind, Read, Result, Seek, SeekFrom};

pub(crate) fn invalid_data(message: impl Into<String>) -> Error {
    Error::new(ErrorKind::InvalidData, message.into())
}

/// C# `ReadCompressedUInt32`: 1, 2, or 4 bytes depending on high bits.
pub(crate) fn read_compressed_u32<R: Read>(r: &mut R) -> Result<u32> {
    let b0 = r.read_u8()?;
    if (b0 & 0x80) == 0 {
        return Ok(b0 as u32);
    }
    let b1 = r.read_u8()?;
    if (b0 & 0x40) == 0 {
        return Ok((((b0 & 0x7F) as u32) << 8) | b1 as u32);
    }
    let hi = r.read_u16::<LittleEndian>()? as u32;
    Ok(((((b0 & 0x3F) as u32) << 8 | b1 as u32) << 16) | hi)
}

/// C# `BinaryReader.ReadString()`: 7-bit encoded length then UTF-8 bytes.
pub(crate) fn read_ac_string<R: Read>(r: &mut R) -> Result<String> {
    let mut len: u32 = 0;
    let mut shift = 0u32;
    loop {
        let b = r.read_u8()?;
        len |= ((b & 0x7F) as u32) << shift;
        if (b & 0x80) == 0 {
            break;
        }
        shift += 7;
        if shift >= u32::BITS {
            return Err(invalid_data("string length is longer than 5 bytes"));
        }
    }
    // Grows as bytes arrive, because the length can't be trusted.
    let mut buf = Vec::new();
    r.by_ref().take(len as u64).read_to_end(&mut buf)?;
    if buf.len() != len as usize {
        return Err(ErrorKind::UnexpectedEof.into());
    }
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// C# `ReadAsDataIDOfKnownType`: 2-byte or 4-byte partial ID added to base.
pub(crate) fn read_data_id_of_known_type<R: Read>(r: &mut R, known_type: u32) -> Result<u32> {
    let value = r.read_u16::<LittleEndian>()? as u32;
    if (value & 0x8000) != 0 {
        let lower = r.read_u16::<LittleEndian>()? as u32;
        let higher = (value & 0x3FFF) << 16;
        let partial = higher | lower;
        if partial > 0x00FF_FFFF {
            return Err(invalid_data(format!(
                "ID {partial:#x} doesn't fit in type {known_type:#010x}"
            )));
        }
        return Ok(known_type + partial);
    }
    Ok(known_type + value)
}

/// Align the stream to the next 4-byte boundary (C# `AlignBoundary`).
pub(crate) fn align_boundary<R: Read + Seek>(r: &mut R) -> Result<()> {
    let pos = r.stream_position()?;
    let delta = pos % 4;
    if delta != 0 {
        r.seek(SeekFrom::Current((4 - delta) as i64))?;
    }
    Ok(())
}

/// Reads `count` items. Nothing is allocated up front, because a count from the
/// file can't be trusted: a wrong one runs into the end of the file instead.
pub(crate) fn read_items<R, T, F>(r: &mut R, count: u32, mut read_item: F) -> Result<Vec<T>>
where
    F: FnMut(&mut R) -> Result<T>,
{
    let mut out = Vec::new();
    for _ in 0..count {
        out.push(read_item(r)?);
    }
    Ok(out)
}

/// `SmartArray`: compressed u32 count, then the items.
pub(crate) fn read_smart_array<R, T, F>(r: &mut R, read_item: F) -> Result<Vec<T>>
where
    R: Read,
    F: FnMut(&mut R) -> Result<T>,
{
    let count = read_compressed_u32(r)?;
    read_items(r, count, read_item)
}

pub(crate) fn read_smart_array_u32<R: Read>(r: &mut R) -> Result<Vec<u32>> {
    read_smart_array(r, |r| r.read_u32::<LittleEndian>())
}

pub(crate) fn read_smart_array_i32<R: Read>(r: &mut R) -> Result<Vec<i32>> {
    read_smart_array(r, |r| r.read_i32::<LittleEndian>())
}

/// Obfuscated string: u16 length, then bytes with nibbles swapped (C# `ReadObfuscatedString`).
pub(crate) fn read_obfuscated_string<R: Read>(r: &mut R) -> Result<String> {
    let len = r.read_u16::<LittleEndian>()? as usize;
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf)?;
    for b in &mut buf {
        *b = b.rotate_right(4);
    }
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// Packed hash table: u16 count, u16 bucket count (discarded), then count × (u32 key, value).
pub(crate) fn read_packed_hash_table<R, T, F>(
    r: &mut R,
    mut read_val: F,
) -> Result<BTreeMap<u32, T>>
where
    R: Read,
    F: FnMut(&mut R) -> Result<T>,
{
    let count = r.read_u16::<LittleEndian>()? as usize;
    let _bucket_count = r.read_u16::<LittleEndian>()?;
    let mut map = BTreeMap::new();
    for _ in 0..count {
        let key = r.read_u32::<LittleEndian>()?;
        let val = read_val(r)?;
        if map.insert(key, val).is_some() {
            return Err(invalid_data(format!("key {key:#x} is there twice")));
        }
    }
    Ok(map)
}

/// Plain array: u32 count, then the items (C# `List<T>.Unpack`).
pub(crate) fn read_plain_array<R, T, F>(r: &mut R, read_item: F) -> Result<Vec<T>>
where
    R: Read,
    F: FnMut(&mut R) -> Result<T>,
{
    let count = r.read_u32::<LittleEndian>()?;
    read_items(r, count, read_item)
}

pub(crate) fn read_plain_array_u32<R: Read>(r: &mut R) -> Result<Vec<u32>> {
    read_plain_array(r, |r| r.read_u32::<LittleEndian>())
}
