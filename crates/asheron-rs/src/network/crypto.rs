//! Packet checksums and the keys used to encrypt them.
//!
//! Every packet header has a checksum, which is the sum of two parts:
//!
//! - **The header's**: the [`checksum`] of the 20-byte header, with
//!   `0xBADD70DD` in place of the checksum field.
//! - **The payload's**: the [`checksum`] of the optional headers, if there are
//!   any, plus those of each fragment's 16-byte header and of its data.
//!
//! If the packet has the
//! [`ENCRYPTED_CHECKSUM`](crate::enums::PacketHeaderFlags::ENCRYPTED_CHECKSUM)
//! flag, the payload's part is XORed with a key before it's added:
//!
//! ```text
//! plain:      header + payload
//! encrypted:  header + (payload ^ key)
//! ```
//!
//! All additions wrap at 32 bits.
//!
//! # Keys
//!
//! Keys come from [`Isaac`], a random number generator that always gives the
//! same sequence for the same seed. The server sends the seeds in its
//! [connect request](crate::types::ConnectRequestHeader), one for each
//! direction, so both sides can generate the same keys without sending them.
//! Each new encrypted packet uses the next key in its direction's sequence. A
//! packet that's sent again keeps the key it had.
//!
//! Packets can arrive out of order, so a receiver may need to skip ahead and
//! remember the keys it skipped. [`Isaac`] doesn't do this itself.
//!
//! # Security
//!
//! This doesn't keep anything private, or stop someone who can see the traffic
//! from forging packets:
//!
//! - Only the checksum is encrypted, so messages can be read by anyone.
//! - The seeds are sent unencrypted, and give away every key.
//! - Even without the seeds, a packet gives away its own key, which is
//!   `(checksum - header) ^ payload`.
//!
//! It only makes forging packets harder for someone who can't see the traffic.
//!
//! # Example
//!
//! Checking a packet a retail server sent, using the seed from its connect
//! request:
//!
//! ```
//! use asheron_rs::network::crypto::{Isaac, checksum};
//!
//! let packet = [
//!     // Packet header
//!     0x03, 0x00, 0x00, 0x00, // sequence: 3
//!     0x06, 0x00, 0x00, 0x00, // flags: ENCRYPTED_CHECKSUM | BLOB_FRAGMENTS
//!     0x08, 0x9d, 0x7f, 0x4f, // checksum
//!     0x0b, 0x00, 0x03, 0x00, 0x14, 0x00, 0x02, 0x00,
//!     // Fragment header
//!     0x07, 0x00, 0x00, 0x00, 0x08, 0x00, 0x0b, 0x03,
//!     0x01, 0x00, 0x14, 0x00, 0x00, 0x00, 0x05, 0x00,
//!     // Fragment data
//!     0xea, 0xf7, 0x00, 0x00,
//! ];
//!
//! let mut header: [u8; 20] = packet[..20].try_into().unwrap();
//! let expected = u32::from_le_bytes(header[8..12].try_into().unwrap());
//! header[8..12].copy_from_slice(&0xBADD70DD_u32.to_le_bytes());
//!
//! let payload = checksum(&packet[20..36]).wrapping_add(checksum(&packet[36..]));
//!
//! let mut keys = Isaac::new(0x540D82BA);
//! keys.next_key(); // Used by the packet before this one
//! let key = keys.next_key();
//!
//! assert_eq!(checksum(&header).wrapping_add(payload ^ key), expected);
//! ```

/// Calculates AC's checksum of some data.
///
/// This is the sum of:
///
/// - the length of the data, shifted left by 16 bits
/// - each 4 bytes of data, as a little-endian `u32`
/// - any bytes left over, starting from the *high* byte of a `u32`
///
/// A packet's checksum combines several of these. See the
/// [module documentation](self) for how.
///
/// # Example
///
/// ```
/// use asheron_rs::network::crypto::checksum;
///
/// let sum = checksum(&[0x01, 0x00, 0x00, 0x00, 0xFF]);
/// assert_eq!(sum, (5 << 16) + 0x0000_0001 + 0xFF00_0000);
/// ```
pub fn checksum(data: &[u8]) -> u32 {
    let mut sum = (data.len() as u32) << 16;
    let (words, trailing) = data.as_chunks();
    for word in words {
        sum = sum.wrapping_add(u32::from_le_bytes(*word));
    }
    for (i, byte) in trailing.iter().enumerate() {
        sum = sum.wrapping_add(u32::from(*byte) << (24 - i * 8));
    }
    sum
}

/// Generates the keys used in encrypted packet checksums.
///
/// This is [ISAAC], a random number generator published by Bob Jenkins in 1996,
/// with AC's own way of seeding it. See the [module documentation](self) for
/// how the keys are used.
///
/// # Example
///
/// The same seed always gives the same keys:
///
/// ```
/// use asheron_rs::network::crypto::Isaac;
///
/// let mut server = Isaac::new(0x540D82BA);
/// let mut client = Isaac::new(0x540D82BA);
///
/// assert_eq!(server.next_key(), client.next_key());
/// assert_eq!(server.next_key(), client.next_key());
/// ```
///
/// Each call to [`next_key`](Self::next_key) moves on to the next key, so both
/// sides need to match keys to packets in the order they were first sent.
///
/// # How it works
///
/// ISAAC stands for *indirection, shift, accumulate, add and count*, after the
/// operations it uses. Its state is:
///
/// - `mm`, 256 numbers of internal memory
/// - `a`, `b` and `c`, three running values
/// - 256 results, waiting to be handed out
///
/// It makes keys in batches of 256. [`next_key`](Self::next_key) hands them out
/// from the last to the first, then makes another batch.
///
/// To make a batch, it adds 1 to `c`, then adds `c` to `b`. This is the *count*,
/// which guarantees that the sequence doesn't repeat too soon. Then, for each `i` from 0
/// to 255:
///
/// ```text
/// x         = mm[i]
/// a         = (a ^ shifted a) + mm[(i + 128) % 256]
/// y         = mm[(x >> 2) % 256] + a + b
/// mm[i]     = y
/// b         = mm[(y >> 10) % 256] + x
/// result[i] = b
/// ```
///
/// `shifted a` is `a << 13`, `a >> 6`, `a << 2` and `a >> 16` in turn.
///
/// The *indirection* is that `x` and `y` choose which slots of `mm` are read.
/// Working backwards from the results is hard because it takes knowing which
/// slots were read, and that depends on memory that's never revealed.
///
/// # Differences from other implementations
///
/// Other implementations, such as the `rand_isaac` crate, give different keys
/// because they're seeded differently:
///
/// | | `mm` | `a`, `b` and `c` |
/// |---|---|---|
/// | Standard ISAAC | Mixed with the seed | 0 |
/// | AC | Mixed with zeros | The seed |
///
/// So in AC, `mm` starts out the same for every connection, and the seed first
/// affects it when the first batch is made.
///
/// [ISAAC]: https://burtleburtle.net/bob/rand/isaacafa.html
#[derive(Debug, Clone)]
pub struct Isaac {
    /// Internal memory
    mm: [u32; 256],
    /// The current batch of keys
    rand_rsl: [u32; 256],
    /// Index of the next key in `rand_rsl`, counting down
    offset: u32,
    a: u32,
    b: u32,
    c: u32,
}

impl Isaac {
    /// Creates a generator from one of the seeds in the connect request.
    ///
    /// The seeds are named from the server's side: `outgoing_seed` is for
    /// packets from the server, and `incoming_seed` for packets from the client.
    pub fn new(seed: u32) -> Self {
        let mut isaac = Isaac {
            mm: [0u32; 256],
            rand_rsl: [0u32; 256],
            offset: 255u32,
            a: 0,
            b: 0,
            c: 0,
        };
        isaac.initialize(seed.to_le_bytes());
        isaac
    }

    /// Returns the key for the next encrypted packet.
    ///
    /// This moves on to the next key, so keep the result if the packet might be
    /// sent again.
    pub fn next_key(&mut self) -> u32 {
        let key = self.rand_rsl[self.offset as usize];
        if self.offset > 0 {
            self.offset -= 1;
        } else {
            self.scramble();
            self.offset = 255u32;
        }
        key
    }

    /// Fills `mm` without using the seed, then sets `a`, `b` and `c` to it.
    fn initialize(&mut self, key_bytes: [u8; 4]) {
        self.mm = [0u32; 256];
        self.rand_rsl = [0u32; 256];

        let mut abcdefgh = [0x9E37_79B9u32; 8];

        for _ in 0..4 {
            Self::shuffle(&mut abcdefgh);
        }

        for i in 0..2 {
            let mut j = 0;
            while j < 256 {
                for (k, slot) in abcdefgh.iter_mut().enumerate() {
                    *slot = slot.wrapping_add(if i < 1 {
                        self.rand_rsl[j + k]
                    } else {
                        self.mm[j + k]
                    });
                }
                Self::shuffle(&mut abcdefgh);
                self.mm[j..(j + 8)].copy_from_slice(&abcdefgh);
                j += 8;
            }
        }

        self.a = u32::from_le_bytes(key_bytes);
        self.b = self.a;
        self.c = self.a;

        self.scramble();
    }

    /// Makes the next batch of 256 keys.
    fn scramble(&mut self) {
        self.c = self.c.wrapping_add(1);
        self.b = self.b.wrapping_add(self.c);
        for i in 0..256usize {
            let x = self.mm[i];
            match i & 3 {
                0 => self.a ^= self.a << 0x0D,
                1 => self.a ^= self.a >> 0x06,
                2 => self.a ^= self.a << 0x02,
                _ => self.a ^= self.a >> 0x10,
            }
            self.a = self.a.wrapping_add(self.mm[(i + 128) & 0xFF]);
            let y = self.mm[(x >> 2) as usize & 0xFF]
                .wrapping_add(self.a)
                .wrapping_add(self.b);
            self.mm[i] = y;
            self.b = self.mm[(y >> 10) as usize & 0xFF].wrapping_add(x);
            self.rand_rsl[i] = self.b;
        }
    }

    /// Mixes 8 numbers together, so that each affects the others.
    fn shuffle(x: &mut [u32; 8]) {
        x[0] ^= x[1] << 0x0B;
        x[3] = x[3].wrapping_add(x[0]);
        x[1] = x[1].wrapping_add(x[2]);
        x[1] ^= x[2] >> 0x02;
        x[4] = x[4].wrapping_add(x[1]);
        x[2] = x[2].wrapping_add(x[3]);
        x[2] ^= x[3] << 0x08;
        x[5] = x[5].wrapping_add(x[2]);
        x[3] = x[3].wrapping_add(x[4]);
        x[3] ^= x[4] >> 0x10;
        x[6] = x[6].wrapping_add(x[3]);
        x[4] = x[4].wrapping_add(x[5]);
        x[4] ^= x[5] << 0x0A;
        x[7] = x[7].wrapping_add(x[4]);
        x[5] = x[5].wrapping_add(x[6]);
        x[5] ^= x[6] >> 0x04;
        x[0] = x[0].wrapping_add(x[5]);
        x[6] = x[6].wrapping_add(x[7]);
        x[6] ^= x[7] << 0x08;
        x[1] = x[1].wrapping_add(x[6]);
        x[7] = x[7].wrapping_add(x[0]);
        x[7] ^= x[0] >> 0x09;
        x[2] = x[2].wrapping_add(x[7]);
        x[0] = x[0].wrapping_add(x[1]);
    }
}
