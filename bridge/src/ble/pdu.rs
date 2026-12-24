// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Link layer packets of LE 1M (Bluetooth Core, volume 6 part B): preamble,
//! access address, header, payload, CRC. The CRC bytes are 0: the medium
//! decides which frames are broken.

pub const US: u64 = 1_000_000;
pub const MS: u64 = 1_000 * US;
/// Time between two frames of one exchange.
pub const T_IFS: u64 = 150 * US;
pub const RATE_BPS: u64 = 1_000_000;
/// Access address of the advertising channels.
pub const ADV_AA: u32 = 0x8e89_bed6;
/// Bytes around the payload: preamble, access address, header, CRC.
const OVERHEAD: usize = 1 + 4 + 2 + 3;
/// Largest payload with and without data length extension.
pub const MAX_OCTETS: u8 = 251;
pub const MIN_OCTETS: u8 = 27;

/// Advertising channel PDU types.
pub const ADV_IND: u8 = 0;
pub const ADV_DIRECT_IND: u8 = 1;
pub const ADV_NONCONN_IND: u8 = 2;
pub const SCAN_REQ: u8 = 3;
pub const SCAN_RSP: u8 = 4;
pub const CONNECT_IND: u8 = 5;
pub const ADV_SCAN_IND: u8 = 6;

/// Airtime in ps of a frame with `n` payload bytes.
pub const fn airtime(n: usize) -> u64 {
    (OVERHEAD + n) as u64 * 8 * US
}

/// Airtime in us of a data frame with `octets` payload and an integrity
/// check (4 bytes), as HCI and the link layer count it.
pub(super) const fn data_time(octets: u16) -> u16 {
    (octets + 14) * 8
}

/// Little endian value at `at`.
pub(super) fn word(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

/// A device address as on the air (little endian); `random`: address type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Address {
    pub random: bool,
    pub bytes: [u8; 6],
}

impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [a, b, c, d, e, g] = self.bytes;
        write!(f, "{g:02x}:{e:02x}:{d:02x}:{c:02x}:{b:02x}:{a:02x}")
    }
}

/// One frame: access address, first header byte, payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub aa: u32,
    pub header: u8,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = vec![0xaa];
        out.extend(self.aa.to_le_bytes());
        out.extend([self.header, self.payload.len() as u8]);
        out.extend(&self.payload);
        out.extend([0; 3]);
        out
    }

    /// `None`: not a frame of this layout.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let aa = u32::from_le_bytes(bytes.get(1..5)?.try_into().ok()?);
        let (&header, &len) = (bytes.get(5)?, bytes.get(6)?);
        if bytes.len() != OVERHEAD + usize::from(len) {
            return None;
        }
        Some(Self {
            aa,
            header,
            payload: bytes.get(7..7 + usize::from(len))?.to_vec(),
        })
    }

    /// Advertising channel frame from `own`, `peer` the target if any.
    pub fn advertising(kind: u8, own: Address, peer: Option<Address>, rest: &[u8]) -> Self {
        let mut payload = own.bytes.to_vec();
        let mut header = kind | u8::from(own.random) << 6;
        if let Some(peer) = peer {
            header |= u8::from(peer.random) << 7;
            payload.extend(peer.bytes);
        }
        payload.extend(rest);
        Self {
            aa: ADV_AA,
            header,
            payload,
        }
    }

    pub const fn kind(&self) -> u8 {
        self.header & 15
    }

    /// First address of an advertising channel frame (the sender).
    pub fn sender(&self) -> Option<Address> {
        self.address(0, 6)
    }

    /// Second address (the target).
    pub fn target(&self) -> Option<Address> {
        self.address(6, 7)
    }

    fn address(&self, at: usize, bit: u8) -> Option<Address> {
        Some(Address {
            random: self.header >> bit & 1 != 0,
            bytes: self.payload.get(at..at + 6)?.try_into().ok()?,
        })
    }
}

/// Connection parameters of `CONNECT_IND` (its `LLData`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkData {
    pub aa: u32,
    pub crc_init: [u8; 3],
    pub win_size: u8,
    /// Units of 1.25 ms, like `interval`.
    pub win_offset: u16,
    pub interval: u16,
    pub latency: u16,
    /// Units of 10 ms.
    pub timeout: u16,
    pub channels: [u8; 5],
    pub hop: u8,
}

impl LinkData {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = self.aa.to_le_bytes().to_vec();
        out.extend(self.crc_init);
        out.push(self.win_size);
        for value in [self.win_offset, self.interval, self.latency, self.timeout] {
            out.extend(value.to_le_bytes());
        }
        out.extend(self.channels);
        out.push(self.hop & 31);
        out
    }

    /// `None`: wrong length, or values the link cannot run with.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != 22 {
            return None;
        }
        let data = Self {
            aa: u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?),
            crc_init: bytes.get(4..7)?.try_into().ok()?,
            win_size: bytes[7],
            win_offset: word(bytes, 8),
            interval: word(bytes, 10),
            latency: word(bytes, 12),
            timeout: word(bytes, 14),
            channels: bytes.get(16..21)?.try_into().ok()?,
            hop: bytes[21] & 31,
        };
        let sound = (6..=3200).contains(&data.interval)
            && (10..=3200).contains(&data.timeout)
            && (5..=16).contains(&data.hop)
            && used(&data.channels).len() >= 2;
        sound.then_some(data)
    }
}

/// Data channels set in a channel map.
pub fn used(map: &[u8; 5]) -> Vec<u8> {
    (0..37)
        .filter(|&c| map[usize::from(c / 8)] >> (c % 8) & 1 != 0)
        .collect()
}

/// Channel of a connection event from the unmapped channel (channel
/// selection algorithm #1).
pub fn map_channel(unmapped: u8, map: &[u8; 5]) -> u8 {
    let used = used(map);
    if used.is_empty() || used.contains(&unmapped) {
        return unmapped;
    }
    used[usize::from(unmapped) % used.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_round_trip_and_have_the_airtime_of_le_1m() {
        let own = Address {
            random: true,
            bytes: [1, 2, 3, 4, 5, 6],
        };
        let peer = Address {
            random: false,
            bytes: [7, 8, 9, 10, 11, 12],
        };
        let frame = Frame::advertising(SCAN_REQ, own, Some(peer), &[]);
        let bytes = frame.encode();
        // SCAN_REQ: 176 us on LE 1M.
        assert_eq!(airtime(12), 176 * US);
        assert_eq!(bytes.len() as u64 * 8 * US, 176 * US);
        let back = Frame::decode(&bytes).unwrap();
        assert_eq!(back, frame);
        assert_eq!((back.kind(), back.sender()), (SCAN_REQ, Some(own)));
        assert_eq!(back.target(), Some(peer));
        assert_eq!(own.to_string(), "06:05:04:03:02:01");
    }

    #[test]
    fn broken_frames_are_none() {
        let bytes = Frame::advertising(ADV_IND, Address::default(), None, &[1, 2]).encode();
        assert_eq!(Frame::decode(&bytes[..bytes.len() - 1]), None);
        assert_eq!(Frame::decode(&[]), None);
        let short = Frame {
            aa: ADV_AA,
            header: CONNECT_IND,
            payload: vec![0; 5],
        };
        assert_eq!((short.sender(), short.target()), (None, None));
    }

    #[test]
    fn link_data_round_trips_and_refuses_unusable_values() {
        let data = LinkData {
            aa: 0x1234_5678,
            crc_init: [1, 2, 3],
            win_size: 1,
            win_offset: 3,
            interval: 24,
            latency: 0,
            timeout: 400,
            channels: [0xff, 0xff, 0xff, 0xff, 0x1f],
            hop: 7,
        };
        assert_eq!(LinkData::decode(&data.encode()), Some(data));
        for bad in [
            LinkData {
                interval: 0,
                ..data
            },
            LinkData { timeout: 0, ..data },
            LinkData { hop: 4, ..data },
            LinkData {
                channels: [1, 0, 0, 0, 0],
                ..data
            },
        ] {
            assert_eq!(LinkData::decode(&bad.encode()), None);
        }
        assert_eq!(LinkData::decode(&data.encode()[..21]), None);
    }

    #[test]
    fn unused_channels_are_mapped_to_used_ones() {
        let map = [0b0000_0110, 0, 0, 0, 0b0001_0000];
        assert_eq!(used(&map), [1, 2, 36]);
        assert_eq!(map_channel(2, &map), 2);
        assert_eq!(map_channel(5, &map), 36);
        assert_eq!(map_channel(6, &map), 1);
    }
}
