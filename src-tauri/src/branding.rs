// DWOrigins Super — Created by Timotius | Copyright (c) 2026 Timotius. All Rights Reserved.

use serde::Serialize;
use std::fs::{create_dir_all, OpenOptions};
use std::io::Write;
use std::path::Path;

pub const BINARY_IP_SIGNATURE_STR: &str =
    "DWORIGINS_SUPER_IP_SIGNATURE::CREATED_BY_TIMOTIUS::COPYRIGHT_2026_TIMOTIUS::ALL_RIGHTS_RESERVED";

/// Immutable compiled binary fingerprint retained in `.rdata` across release optimizations.
#[used]
#[no_mangle]
pub static DWORIGINS_SUPER_IP_SIGNATURE: [u8; BINARY_IP_SIGNATURE_STR.len()] =
    *b"DWORIGINS_SUPER_IP_SIGNATURE::CREATED_BY_TIMOTIUS::COPYRIGHT_2026_TIMOTIUS::ALL_RIGHTS_RESERVED";

pub const EMBEDDED_LICENSE_TEXT: &str = include_str!("../../LICENSE");
pub const EMBEDDED_NOTICE_TEXT: &str = include_str!("../../NOTICE");

#[derive(Debug, Clone, Serialize)]
pub struct AppOwnershipMeta {
    pub app_name: String,
    pub created_by: String,
    pub copyright: String,
    pub trademark: String,
    pub license_type: String,
    pub version: String,
    pub binary_signature: String,
    pub signature_sha256: String,
    pub license_text: String,
    pub notice_text: String,
}

/// Computes an authentic lowercase hex SHA-256 digest using pure Rust.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0x00);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = String::with_capacity(64);
    for word in h {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{word:08x}");
    }
    out
}

pub fn get_ownership_meta() -> AppOwnershipMeta {
    let sig_ref = std::hint::black_box(&DWORIGINS_SUPER_IP_SIGNATURE);
    let sig_digest = sha256_hex(sig_ref);
    AppOwnershipMeta {
        app_name: "DWOrigins Super".to_string(),
        created_by: "Timotius".to_string(),
        copyright: "Copyright (c) 2026 Timotius. All Rights Reserved.".to_string(),
        trademark: "DWOrigins Super™ — Exclusive IP of Timotius".to_string(),
        license_type: "Proprietary — All Rights Reserved".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        binary_signature: BINARY_IP_SIGNATURE_STR.to_string(),
        signature_sha256: sig_digest,
        license_text: EMBEDDED_LICENSE_TEXT.to_string(),
        notice_text: EMBEDDED_NOTICE_TEXT.to_string(),
    }
}

/// Stamps session initialization provenance directly into `./logs/launcher-audit.jsonl`.
pub fn write_audit_session_watermark(audit_log_path: &Path) {
    if let Some(parent) = audit_log_path.parent() {
        let _ = create_dir_all(parent);
    }
    if let Ok(mut f) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(audit_log_path)
    {
        let _ = writeln!(
            f,
            r#"{{"app":"DWOrigins Super","created_by":"Timotius","copyright":"© 2026 Timotius. All Rights Reserved."}}"#
        );
    }
}
