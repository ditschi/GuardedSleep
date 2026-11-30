//! The wire format: decoding a Binding request and encoding the success response (RFC 5389
//! sections 6, 7.3 and 15.2). The decoder never panics: it reads through `get`, and the unit tests
//! feed it arbitrary bytes.

use std::net::{IpAddr, SocketAddr};

const HEADER_LEN: usize = 20;
const MAGIC_COOKIE: u32 = 0x2112_A442;
const BINDING_REQUEST: u16 = 0x0001;
const BINDING_SUCCESS: u16 = 0x0101;
const XOR_MAPPED_ADDRESS: u16 = 0x0020;
/// Datagrams larger than this are not STUN requests worth parsing.
pub(super) const MAX_REQUEST_LEN: usize = 548;

/// The largest response: header plus an IPv6 XOR-MAPPED-ADDRESS.
pub const MAX_RESPONSE_LEN: usize = 44;
/// Amplification bound as a ratio: the response is at most 22/10 = 2.2 times the request.
const AMPLIFICATION_NUM: usize = 22;
const AMPLIFICATION_DEN: usize = 10;

/// The 12-byte transaction id of a Binding request, echoed in the response.
#[derive(Debug, Clone, Copy)]
struct TransactionId([u8; 12]);

/// The bytes of one UDP datagram, as received or about to be sent.
#[derive(Clone, Copy)]
struct Datagram<'a>(&'a [u8]);

impl Datagram<'_> {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn header(&self) -> Option<Header> {
        let buf = self.0;
        Some(Header {
            msg_type: u16::from_be_bytes([*buf.first()?, *buf.get(1)?]),
            msg_len: usize::from(u16::from_be_bytes([*buf.get(2)?, *buf.get(3)?])),
            cookie: u32::from_be_bytes([*buf.get(4)?, *buf.get(5)?, *buf.get(6)?, *buf.get(7)?]),
        })
    }

    fn transaction_id(&self) -> Option<TransactionId> {
        let txid: [u8; 12] = self.0.get(8..HEADER_LEN)?.try_into().ok()?;
        Some(TransactionId(txid))
    }

    /// Type-length-value structure only; the content of attributes is not interpreted.
    fn attributes_well_formed(&self) -> bool {
        let mut attrs = self.0.get(HEADER_LEN..).unwrap_or_default();
        while !attrs.is_empty() {
            let Some(&[hi, lo]) = attrs.get(2..4).and_then(|b| <&[u8; 2]>::try_from(b).ok()) else {
                return false;
            };
            let len = usize::from(u16::from_be_bytes([hi, lo]));
            let padded = (len + 3) & !3;
            let Some(rest) = attrs.get(4 + padded..) else {
                return false;
            };
            attrs = rest;
        }
        true
    }

    /// The transaction id of a well-formed Binding request, else `None`.
    fn decode_binding_request(&self) -> Option<TransactionId> {
        if self.len() < HEADER_LEN || self.len() > MAX_REQUEST_LEN {
            return None;
        }
        let header = self.header()?;
        if !header.is_binding_request() || !header.length_is_aligned() {
            return None;
        }
        if self.len() != HEADER_LEN + header.msg_len {
            return None;
        }
        self.attributes_well_formed()
            .then(|| self.transaction_id())?
    }
}

/// The fixed fields of the 20-byte header.
struct Header {
    msg_type: u16,
    msg_len: usize,
    cookie: u32,
}

impl Header {
    /// The two top bits of a STUN message are zero and the cookie is fixed; together with the
    /// type this keeps RTP/DTLS off the port.
    fn is_binding_request(&self) -> bool {
        self.msg_type == BINDING_REQUEST && self.cookie == MAGIC_COOKIE
    }

    fn length_is_aligned(&self) -> bool {
        self.msg_len.is_multiple_of(4)
    }
}

/// `Some(response)` for a well-formed Binding request that may be answered within the
/// amplification bound, else `None`.
pub fn respond(request: &[u8], src: SocketAddr) -> Option<Vec<u8>> {
    let request = Datagram(request);
    let txid = request.decode_binding_request()?;
    let response = encode_success(txid, src);
    within_bound(request, Datagram(&response)).then_some(response)
}

/// Whether the response stays within the byte ceiling and 2.2 times the request.
fn within_bound(request: Datagram, response: Datagram) -> bool {
    response.len() <= MAX_RESPONSE_LEN
        && response.len().saturating_mul(AMPLIFICATION_DEN)
            <= request.len().saturating_mul(AMPLIFICATION_NUM)
}

/// The value of an XOR-MAPPED-ADDRESS attribute for `src`.
fn xor_mapped_value(txid: TransactionId, src: SocketAddr) -> Vec<u8> {
    let cookie = MAGIC_COOKIE.to_be_bytes();
    let port = src.port() ^ (MAGIC_COOKIE >> 16) as u16;
    let ip = src.ip().to_canonical();
    let mut value = vec![0u8, if ip.is_ipv4() { 0x01 } else { 0x02 }];
    value.extend_from_slice(&port.to_be_bytes());
    match ip {
        IpAddr::V4(a) => {
            value.extend(a.octets().iter().zip(cookie).map(|(b, k)| b ^ k));
        }
        IpAddr::V6(a) => {
            let mask: Vec<u8> = cookie.iter().chain(txid.0.iter()).copied().collect();
            value.extend(a.octets().iter().zip(mask).map(|(b, k)| b ^ k));
        }
    }
    value
}

fn encode_success(txid: TransactionId, src: SocketAddr) -> Vec<u8> {
    let value = xor_mapped_value(txid, src);
    let mut out = Vec::with_capacity(HEADER_LEN + 4 + value.len());
    out.extend_from_slice(&BINDING_SUCCESS.to_be_bytes());
    out.extend_from_slice(&((4 + value.len()) as u16).to_be_bytes());
    out.extend_from_slice(&MAGIC_COOKIE.to_be_bytes());
    out.extend_from_slice(&txid.0);
    out.extend_from_slice(&XOR_MAPPED_ADDRESS.to_be_bytes());
    out.extend_from_slice(&(value.len() as u16).to_be_bytes());
    out.extend_from_slice(&value);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(attrs: &[u8]) -> Vec<u8> {
        let mut b = vec![0x00, 0x01];
        b.extend_from_slice(&(attrs.len() as u16).to_be_bytes());
        b.extend_from_slice(&MAGIC_COOKIE.to_be_bytes());
        b.extend_from_slice(&[
            0xb7, 0xe7, 0xa7, 0x01, 0xbc, 0x34, 0xd6, 0x86, 0xfa, 0x87, 0xdf, 0xae,
        ]);
        b.extend_from_slice(attrs);
        b
    }

    fn v4() -> SocketAddr {
        "192.0.2.1:32853".parse().unwrap()
    }

    fn padding(len: usize) -> Vec<u8> {
        // A SOFTWARE-like attribute of `len` value bytes (multiple of 4).
        let mut a = vec![0x80, 0x22];
        a.extend_from_slice(&(len as u16).to_be_bytes());
        a.extend(std::iter::repeat_n(b'x', len));
        a
    }

    #[test]
    fn answers_with_the_rfc_5769_mapped_address() {
        let req = request(&padding(16));
        let resp = respond(&req, v4()).unwrap();
        assert!(resp.len() <= req.len());
        assert_eq!(&resp[0..2], &[0x01, 0x01]);
        assert_eq!(&resp[2..4], &[0x00, 0x0c]);
        assert_eq!(&resp[4..8], &MAGIC_COOKIE.to_be_bytes());
        assert_eq!(&resp[8..20], &req[8..20], "transaction id echoed");
        // XOR-MAPPED-ADDRESS, IPv4, port 0xA147, address e1 12 a6 43 (RFC 5769 section 2.2).
        assert_eq!(
            &resp[20..],
            &[
                0x00, 0x20, 0x00, 0x08, 0x00, 0x01, 0xa1, 0x47, 0xe1, 0x12, 0xa6, 0x43
            ]
        );
    }

    #[test]
    fn answers_ipv6_with_the_transaction_id_in_the_mask() {
        let src: SocketAddr = "[2001:db8:1234:5678:11:2233:4455:6677]:32853"
            .parse()
            .unwrap();
        let req = request(&padding(32));
        let resp = respond(&req, src).unwrap();
        assert_eq!(resp.len(), 44);
        assert!(resp.len() <= req.len());
        assert_eq!(&resp[20..26], &[0x00, 0x20, 0x00, 0x14, 0x00, 0x02]);
        let mask: Vec<u8> = MAGIC_COOKIE
            .to_be_bytes()
            .iter()
            .chain(&req[8..20])
            .copied()
            .collect();
        let plain: Vec<u8> = resp[28..].iter().zip(&mask).map(|(a, b)| a ^ b).collect();
        let want: std::net::Ipv6Addr = "2001:db8:1234:5678:11:2233:4455:6677".parse().unwrap();
        assert_eq!(plain, want.octets());
    }

    #[test]
    fn a_bare_20_byte_request_is_answered_within_the_amplification_bound() {
        let bare = request(&[]);
        assert_eq!(bare.len(), 20);
        let resp = respond(&bare, v4()).expect("a bare request is answered");
        assert_eq!(resp.len(), 32);
        let v6: SocketAddr = "[2001:db8::1]:1".parse().unwrap();
        let resp = respond(&bare, v6).expect("a bare request over IPv6 is answered");
        assert_eq!(resp.len(), MAX_RESPONSE_LEN);
        assert!(resp.len() * 10 <= bare.len() * 22, "at most 2.2 times");
    }

    #[test]
    fn a_response_beyond_the_bound_is_not_sent() {
        // 44 bytes is the ceiling and exactly 2.2 times the smallest request.
        assert!(within_bound(Datagram(&[0; 20]), Datagram(&[0; 44])));
        assert!(within_bound(Datagram(&[0; 20]), Datagram(&[0; 32])));
        assert!(
            !within_bound(Datagram(&[0; 20]), Datagram(&[0; 45])),
            "above the byte ceiling"
        );
        assert!(
            !within_bound(Datagram(&[0; 19]), Datagram(&[0; 44])),
            "above 2.2 times the request"
        );
        assert!(
            !within_bound(Datagram(&[0; 100]), Datagram(&[0; 45])),
            "the ceiling holds for large requests"
        );
        assert!(within_bound(Datagram(&[0; 100]), Datagram(&[0; 44])));
    }

    #[test]
    fn only_binding_requests_are_answered() {
        for msg_type in [0x0101u16, 0x0111, 0x0003, 0x0000, 0x4001] {
            let mut r = request(&[]);
            r[0..2].copy_from_slice(&msg_type.to_be_bytes());
            assert!(respond(&r, v4()).is_none(), "type {msg_type:#06x}");
        }
        let mut bad_cookie = request(&[]);
        bad_cookie[4] ^= 1;
        assert!(respond(&bad_cookie, v4()).is_none());
    }

    #[test]
    fn malformed_lengths_and_attributes_are_dropped() {
        let mut short = request(&padding(8));
        short.truncate(25);
        assert!(respond(&short, v4()).is_none());
        let mut unaligned = request(&padding(8));
        unaligned[3] = 11;
        assert!(respond(&unaligned, v4()).is_none());
        // Attribute claims more bytes than the message holds.
        let mut overlong = request(&[0x80, 0x22, 0x00, 0x40, 1, 2, 3, 4]);
        assert!(respond(&overlong, v4()).is_none());
        overlong.extend(std::iter::repeat_n(0, 600));
        assert!(respond(&overlong, v4()).is_none());
        assert!(respond(&[], v4()).is_none());
        assert!(respond(&[0u8; 19], v4()).is_none());
        // Zero-length attributes are fine.
        assert!(respond(&request(&[0x80, 0x22, 0x00, 0x00]), v4()).is_some());
        assert!(
            respond(
                &request(&[0x80, 0x22, 0x00, 0x00, 0x80, 0x22, 0x00, 0x00]),
                v4()
            )
            .is_some()
        );
    }

    #[test]
    fn arbitrary_bytes_never_panic() {
        let mut x = 0x1234_5678_9abc_def0u64;
        for len in 0..120usize {
            for _ in 0..200 {
                let mut buf: Vec<u8> = (0..len)
                    .map(|_| {
                        x ^= x << 13;
                        x ^= x >> 7;
                        x ^= x << 17;
                        x as u8
                    })
                    .collect();
                if len >= 8 && x.is_multiple_of(2) {
                    buf[0] = 0;
                    buf[1] = 1;
                    buf[4..8].copy_from_slice(&MAGIC_COOKIE.to_be_bytes());
                }
                let _ = respond(&buf, v4());
            }
        }
    }
}
