//! The order of the entries in hash tables. Servers write them bucket by bucket,
//! and the retail client drops entries of a `PHashTable` that aren't in order.

use crate::enums::{
    EmoteCategory, PropertyBool, PropertyDataId, PropertyFloat, PropertyInstanceId, PropertyInt,
    PropertyInt64, PropertyPosition, PropertyString, SkillId,
};
use crate::types::{LayeredSpellId, ObjectId};
use std::cmp::Reverse;
use std::collections::HashMap;

/// How many buckets a `PHashTable` can have. The top byte of its size is an index
/// into this. From `g_bucketSizesBegin` in the retail client of 2015.
pub const BUCKET_SIZES: [u32; 23] = [
    11, 23, 47, 89, 191, 383, 761, 1531, 3067, 6143, 12281, 24571, 49139, 98299, 196597, 393209,
    786431, 1572853, 3145721, 6291449, 12582893, 25165813, 50331599,
];

/// A key of a hash table
pub trait HashKey {
    /// The number that decides the bucket: this modulo the number of buckets
    fn hash_key(&self) -> u32;
}

impl HashKey for u32 {
    fn hash_key(&self) -> u32 {
        *self
    }
}

impl HashKey for i32 {
    fn hash_key(&self) -> u32 {
        *self as u32
    }
}

impl HashKey for ObjectId {
    fn hash_key(&self) -> u32 {
        self.0
    }
}

impl HashKey for LayeredSpellId {
    fn hash_key(&self) -> u32 {
        u32::from(self.layer) << 16 | u32::from(self.id.0)
    }
}

/// The hash of the retail client's `AC1Legacy::PStringBase<char>::compute_hash`
impl HashKey for String {
    fn hash_key(&self) -> u32 {
        let (bytes, _, _) = encoding_rs::WINDOWS_1252.encode(self);
        bytes.iter().fold(0u32, |hash, &byte| {
            // Characters are signed there
            let hash = (hash << 4).wrapping_add(byte as i8 as u32);
            match hash & 0xF000_0000 {
                0 => hash,
                high => (hash ^ high >> 24) & 0x0FFF_FFFF,
            }
        })
    }
}

macro_rules! enum_keys {
    ($($key:ty),* $(,)?) => {
        $(impl HashKey for $key {
            fn hash_key(&self) -> u32 {
                self.clone() as u32
            }
        })*
    };
}

enum_keys!(
    EmoteCategory,
    PropertyBool,
    PropertyDataId,
    PropertyFloat,
    PropertyInstanceId,
    PropertyInt,
    PropertyInt64,
    PropertyPosition,
    PropertyString,
    SkillId,
);

/// How many buckets a `PHashTable` with this size has. An index after the last one
/// is the last one, like in the client.
pub(super) fn phash_buckets(packed_size: u32) -> u32 {
    let index = (packed_size >> 24) as usize;
    BUCKET_SIZES[index.min(BUCKET_SIZES.len() - 1)]
}

/// The entries in the order of their buckets. Within a bucket, the order depends on
/// how the server filled its table, and doesn't matter to the client. This has the
/// highest key first, as retail servers sent a player's own properties and skills.
pub(super) fn in_bucket_order<K: HashKey, V>(table: &HashMap<K, V>, buckets: u32) -> Vec<(&K, &V)> {
    let mut entries: Vec<_> = table.iter().collect();
    entries.sort_by_cached_key(|(key, _)| {
        let hash = key.hash_key();
        (hash % buckets.max(1), Reverse(hash))
    });
    entries
}
