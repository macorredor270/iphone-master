//! Apple SRP-6a (RFC 5054 2048-bit group, SHA-256, `rfc5054_enable()` + `no_username_in_x()`).
//! Verified bit-for-bit against `pysrp` (`cocagne/pysrp`) used by `pyicloud` / `icloudpy`.

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use hmac::Hmac;
use num_bigint::BigUint;
use pbkdf2::pbkdf2;
use rand::RngCore;
use sha2::{Digest, Sha256};

/// RFC 5054 2048-bit safe prime `N` (256 bytes big-endian).
const N_HEX: &str = "\
AC6BDB41324A9A9BF166DE5E1389582FAF72B6651987EE07FC3192943DB56050\
A37329CBB4A099ED8193E0757767A13DD52312AB4B03310DCD7F48A9DA04FD50\
E8083969EDB767B0CF6095179A163AB3661A05FBD5FAAAE82918A9962F0B93B8\
55F97993EC975EEAA80D740ADBF4FF747359D041D5C33EA71D281E446B14773B\
CA97B43A23FB801676BD207A436C6481F1D2B9078717461A5B9D32E688F87748\
544523B524B0D57D5EA77A2775D2ECFA032CFBDBF52FB3786160279004E57AE6\
AF874E7303CE53299CCC041C7BC308D82A5698F3A8D0C38271AE35F8E9DBFBB6\
94B5C803D89F7AE435DE236D525F54759B65E372FCD68EF20FA7111F9E4AFF73";

const N_BYTES: usize = 256;

pub struct SrpClient {
    n: BigUint,
    g: BigUint,
    a: BigUint,
    a_pub: BigUint,
}

pub struct SrpProof {
    pub m1_b64: String,
    pub m2_b64: String,
    pub session_key: [u8; 32],
}

impl Default for SrpClient {
    fn default() -> Self {
        Self::new()
    }
}

impl SrpClient {
    pub fn new() -> Self {
        let mut a_bytes = [0u8; 32];
        rand::rng().fill_bytes(&mut a_bytes);
        Self::with_ephemeral(&a_bytes)
    }

    pub fn with_ephemeral(a_bytes: &[u8]) -> Self {
        let n = BigUint::parse_bytes(N_HEX.as_bytes(), 16).expect("valid RFC5054 N");
        let g = BigUint::from(2u32);
        let a = BigUint::from_bytes_be(a_bytes);
        let a_pub = g.modpow(&a, &n);
        Self { n, g, a, a_pub }
    }

    /// `long_to_bytes(A)` base64-encoded for `/signin/init`.
    pub fn public_key_b64(&self) -> String {
        B64.encode(self.a_pub.to_bytes_be())
    }

    pub fn compute_proof(
        &self,
        username: &str,
        password: &str,
        salt: &[u8],
        server_b_bytes: &[u8],
        iterations: u32,
        protocol: &str,
    ) -> Result<SrpProof, String> {
        let b_pub = BigUint::from_bytes_be(server_b_bytes);
        if (&b_pub % &self.n) == BigUint::from(0u32) {
            return Err("Valor B de servidor SRP inválido (0 mod N)".into());
        }

        let n_bytes = self.n.to_bytes_be();
        let g_pad = pad_be(&self.g, N_BYTES);
        let a_pad = pad_be(&self.a_pub, N_BYTES);
        let b_pad = pad_be(&b_pub, N_BYTES);

        // RFC 5054: k = H(N || pad_N(g))
        let k = BigUint::from_bytes_be(&sha256_concat(&[&n_bytes, &g_pad]));

        // RFC 5054: u = H(pad_N(A) || pad_N(B))
        let u = BigUint::from_bytes_be(&sha256_concat(&[&a_pad, &b_pad]));
        if u == BigUint::from(0u32) {
            return Err("Parámetro u SRP nulo".into());
        }

        // Apple password derivation (s2k / s2k_fo)
        let derived_pw = derive_apple_password(password, salt, iterations, protocol);

        // Apple SRP uses `no_username_in_x()`: x = H(salt || H(":" || derived_pw))
        let inner = sha256_concat(&[b":", &derived_pw]);
        let x = BigUint::from_bytes_be(&sha256_concat(&[salt, &inner]));

        // v = g^x mod N
        let v = self.g.modpow(&x, &self.n);
        // S = (B - k * v) ^ (a + u * x) mod N
        let kv = (&k * &v) % &self.n;
        let base = if b_pub >= kv {
            (&b_pub - &kv) % &self.n
        } else {
            (&self.n + &b_pub - &kv) % &self.n
        };
        let exp = &self.a + (&u * &x);
        let s = base.modpow(&exp, &self.n);

        // pysrp: K = H(long_to_bytes(S))
        let s_bytes = s.to_bytes_be();
        let session_key = sha256_concat(&[&s_bytes]);

        // pysrp RFC 5054 HNxorg: H(long_to_bytes(N)) XOR H(pad_N(g))
        let h_n = sha256_concat(&[&n_bytes]);
        let h_g = sha256_concat(&[&g_pad]);
        let mut h_xor = [0u8; 32];
        for i in 0..32 {
            h_xor[i] = h_n[i] ^ h_g[i];
        }

        // pysrp calculate_M: H(HNxorg || H(I) || salt || long_to_bytes(A) || long_to_bytes(B) || K)
        let a_bytes = self.a_pub.to_bytes_be();
        let b_bytes = b_pub.to_bytes_be();
        let h_user = sha256_concat(&[username.as_bytes()]);
        let m1 = sha256_concat(&[&h_xor, &h_user, salt, &a_bytes, &b_bytes, &session_key]);

        // pysrp calculate_H_AMK: H(long_to_bytes(A) || M1 || K)
        let m2 = sha256_concat(&[&a_bytes, &m1, &session_key]);

        Ok(SrpProof {
            m1_b64: B64.encode(m1),
            m2_b64: B64.encode(m2),
            session_key,
        })
    }
}

pub fn derive_apple_password(
    password: &str,
    salt: &[u8],
    iterations: u32,
    protocol: &str,
) -> [u8; 32] {
    let pw_hash = sha256_concat(&[password.as_bytes()]);
    let mut out = [0u8; 32];
    if protocol == "s2k_fo" {
        let hex_pw = hex_lower(&pw_hash);
        let _ = pbkdf2::<Hmac<Sha256>>(hex_pw.as_bytes(), salt, iterations, &mut out);
    } else {
        let _ = pbkdf2::<Hmac<Sha256>>(&pw_hash, salt, iterations, &mut out);
    }
    out
}

fn pad_be(num: &BigUint, len: usize) -> Vec<u8> {
    let raw = num.to_bytes_be();
    if raw.len() >= len {
        raw[raw.len() - len..].to_vec()
    } else {
        let mut out = vec![0u8; len - raw.len()];
        out.extend_from_slice(&raw);
        out
    }
}

fn sha256_concat(parts: &[&[u8]]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    for p in parts {
        hasher.update(p);
    }
    hasher.finalize().into()
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srp_proof_matches_pysrp_golden_vector_bit_for_bit() {
        let client = SrpClient::with_ephemeral(&[7u8; 32]);
        assert!(client
            .public_key_b64()
            .starts_with("OmSeHBVagLvgA2TUWoTg1/am5iMGKraMFZ0Qk18U"));

        let salt = b"0123456789abcdef";
        let server_b = [9u8; 256];
        let p1 = client
            .compute_proof("user@icloud.com", "secret", salt, &server_b, 2000, "s2k")
            .unwrap();
        assert_eq!(p1.m1_b64, "es8JCYkgvRrNASE+59hAY5/kx49YZyEC1IGgP3kb9Ew=");
        assert_eq!(p1.m2_b64, "A25L5E44WBXwqJsJhuSFr38BVqD/fCt7DKrm5ZPRAwo=");

        let p2 = client
            .compute_proof("user@icloud.com", "secret", salt, &server_b, 2000, "s2k_fo")
            .unwrap();
        assert_eq!(B64.decode(&p2.m1_b64).unwrap().len(), 32);
        assert_ne!(p1.m1_b64, p2.m1_b64);
    }
}
