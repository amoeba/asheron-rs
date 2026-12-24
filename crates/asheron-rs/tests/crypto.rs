//! Checks packet checksums and ISAAC keys against a real retail capture.
//!
//! The packet is from pkt_2017-1-29_1485716588_log.pcap (packets 2/3/9/10), by
//! way of Mag-nus/Mag-ACClient's RetailPacketTests.

use asheron_rs::enums::PacketHeaderFlags;
use asheron_rs::network::crypto::{Isaac, checksum};

fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

fn header_checksum(packet: &[u8]) -> u32 {
    let mut header = packet[0..20].to_vec();
    header[8..12].copy_from_slice(&0xbadd70dd_u32.to_le_bytes());
    checksum(&header)
}

fn payload_checksum(packet: &[u8]) -> u32 {
    let payload = &packet[20..];
    let mut offset = 0;
    let mut sum = 0u32;
    while offset < payload.len() {
        let size = u16::from_le_bytes([payload[offset + 10], payload[offset + 11]]) as usize;
        let frag = &payload[offset..offset + size];
        sum = sum.wrapping_add(checksum(&frag[0..16]));
        sum = sum.wrapping_add(checksum(&frag[16..]));
        offset += size;
    }
    assert_eq!(offset, payload.len());
    sum
}

/// The key a sender takes for packet `sequence`, starting at sequence 2.
fn key_at(seed: u32, sequence: u32) -> u32 {
    let mut isaac = Isaac::new(seed);
    for _ in 0..sequence - 2 {
        let _ = isaac.next_key();
    }
    isaac.next_key()
}

#[test]
fn retail_capture_verifies() {
    let packet =
        bytes("0300000006000000089d7f4f0b000300140002000700000008000b030100140000000500eaf70000");
    assert_eq!(packet.len(), 40);

    let sequence = u32::from_le_bytes(packet[0..4].try_into().unwrap());
    let flags = u32::from_le_bytes(packet[4..8].try_into().unwrap());
    let packet_checksum = u32::from_le_bytes(packet[8..12].try_into().unwrap());

    assert_eq!(
        flags,
        (PacketHeaderFlags::BLOB_FRAGMENTS | PacketHeaderFlags::ENCRYPTED_CHECKSUM).bits()
    );
    assert_eq!(sequence, 3);

    // The capture's server seed (from the accompanying connect request).
    let server_seed = 0x540D82BA;
    let key = key_at(server_seed, sequence);

    // Retail check: the key is (checksum - header) ^ payload.
    assert_eq!(
        (packet_checksum.wrapping_sub(header_checksum(&packet))) ^ payload_checksum(&packet),
        key,
        "captured packet must verify with our ISAAC keys"
    );
}

#[test]
fn isaac_is_deterministic_and_walks_256_keys() {
    let mut a = Isaac::new(0x540D82BA);
    let mut b = Isaac::new(0x540D82BA);
    for _ in 0..512 {
        assert_eq!(a.next_key(), b.next_key());
    }
}

#[test]
fn checksum_includes_length_and_trailing_bytes() {
    assert_eq!(checksum(&[]), 0);
    // Trailing bytes are added from the high byte down
    assert_eq!(checksum(&[1, 2, 3]), 0x0003_0000 + 0x0102_0300);
    assert_eq!(checksum(&[1, 0, 0, 0, 0xFF]), 0x0005_0000 + 1 + 0xFF00_0000);
}
