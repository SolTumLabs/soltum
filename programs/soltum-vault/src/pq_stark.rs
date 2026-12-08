use crate::wots::keccak256_bytes;

/// Goldilocks prime: p = 2^64 - 2^32 + 1
pub const GOLDILOCKS_MOD: u64 = 0xFFFF_FFFF_0000_0001u64;
/// 2^32-th primitive root of unity in F_p (7^((p-1)/2^32) mod p)
pub const ROOT_2_32: u64 = 0x1856_29dc_da58_878cu64;
/// Coset offset & non-residue for F_{p^2} = F_p[u] / (u^2 - 7)
pub const COSET_OFFSET: u64 = 7u64;

pub const TREE_DEPTH: usize = 20;
pub const BLOWUP: usize = 16;
pub const NUM_QUERIES: usize = 28;
pub const BLIND_COEFFS: usize = 48;
pub const FRI_FINAL_DOMAIN: usize = 128;
pub const FRI_REMAINDER_LEN: usize = 12;
pub const FRI_POW_BITS: usize = 16;
pub const NUM_COMP_CHUNKS: usize = 8;

/// Precomputed Depth-20 Poseidon2 zero-subtree hashes (eliminates runtime zero-hash CUs on Solana).
pub const POSEIDON2_ZERO_HASHES: [[u8; 32]; TREE_DEPTH + 1] = [
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x2e, 0x30, 0x5f, 0xc0, 0x83, 0x21, 0xaa, 0x4a, 0xbd, 0x3f, 0x66, 0x27, 0x82, 0xbd, 0x83, 0x4a, 0x83, 0x9e, 0x95, 0xe9, 0x34, 0x53, 0x1f, 0x54, 0xe3, 0x24, 0x33, 0x6f, 0x68, 0xcf, 0xba, 0x8d],
    [0xbe, 0xfc, 0xb2, 0xf6, 0x07, 0x4b, 0x52, 0x73, 0x1d, 0xee, 0x01, 0x61, 0x33, 0xec, 0xeb, 0xa0, 0xa1, 0xde, 0x11, 0x9a, 0xc6, 0x56, 0x51, 0x40, 0x50, 0xaf, 0x90, 0x63, 0x9e, 0x08, 0xeb, 0xa5],
    [0x9e, 0x81, 0xac, 0xdd, 0x9e, 0xaf, 0xed, 0xf8, 0x80, 0xa5, 0xe2, 0xd8, 0x5c, 0x5d, 0x66, 0x6c, 0xac, 0x7b, 0x12, 0xbc, 0xf9, 0xda, 0x36, 0x46, 0x36, 0x88, 0x7d, 0xd8, 0x11, 0x46, 0xbc, 0x63],
    [0x1f, 0xd0, 0x9c, 0x1a, 0x2d, 0x36, 0xa8, 0x22, 0xea, 0xcf, 0xe7, 0x8b, 0x25, 0xae, 0x23, 0xc7, 0xfd, 0x95, 0x14, 0x6d, 0x41, 0x34, 0x20, 0x7c, 0xe4, 0x77, 0xa8, 0xd8, 0x15, 0xd2, 0xe4, 0x49],
    [0x12, 0xb2, 0xf8, 0xe6, 0xd3, 0x2d, 0x0d, 0x19, 0x73, 0x8e, 0x6c, 0x00, 0xd8, 0x78, 0x1d, 0x9e, 0x0f, 0xae, 0x41, 0xa3, 0x0a, 0x55, 0xe5, 0x64, 0x67, 0xc4, 0x8c, 0x32, 0xe4, 0xdd, 0xc9, 0x9b],
    [0xb8, 0xb7, 0xad, 0xdb, 0xaf, 0xec, 0xdc, 0xd4, 0x24, 0xd7, 0x7d, 0x54, 0x5e, 0xe0, 0x5d, 0xd4, 0xe3, 0xa7, 0xb7, 0xdf, 0x3f, 0x9e, 0x13, 0x7d, 0x61, 0x4e, 0xc5, 0x51, 0xdd, 0xbc, 0xe3, 0x35],
    [0x10, 0x4d, 0xba, 0xa4, 0xe7, 0x78, 0xa5, 0x40, 0x58, 0x4c, 0x1d, 0x6d, 0x8a, 0xd4, 0x6a, 0x0d, 0x81, 0x91, 0x45, 0xeb, 0x97, 0xb4, 0xb8, 0x67, 0xaf, 0x6e, 0x50, 0xcd, 0x3c, 0x6e, 0x34, 0x98],
    [0x48, 0x30, 0xeb, 0xda, 0x60, 0x98, 0x84, 0x62, 0x92, 0xa3, 0xc1, 0x1e, 0x86, 0x56, 0x5f, 0xea, 0x55, 0x06, 0xe9, 0x03, 0xb9, 0xd2, 0x3f, 0xa8, 0xc3, 0x9d, 0x76, 0x6c, 0xa0, 0xab, 0x3c, 0xbf],
    [0x86, 0xee, 0x0a, 0x12, 0x21, 0xc1, 0xcc, 0x04, 0x33, 0xe9, 0xc9, 0xaf, 0x7b, 0x33, 0xbd, 0x3d, 0x36, 0xca, 0x39, 0xff, 0x09, 0x04, 0xc5, 0x77, 0x09, 0x7a, 0x93, 0xa0, 0x13, 0x6e, 0x76, 0x86],
    [0x46, 0xbe, 0x01, 0x8e, 0xee, 0xf5, 0xab, 0x84, 0x2b, 0x1e, 0x5f, 0xcc, 0x93, 0x7e, 0x54, 0x30, 0x49, 0x82, 0x85, 0x32, 0xb7, 0xb2, 0x8e, 0x97, 0x20, 0x69, 0xce, 0x8a, 0x93, 0xf5, 0xc3, 0xd7],
    [0x97, 0x24, 0xd5, 0x96, 0x5b, 0x87, 0xe3, 0xb0, 0x6b, 0xe2, 0x28, 0xb1, 0xd2, 0x11, 0xce, 0xb6, 0x84, 0x8e, 0xcd, 0xe8, 0x89, 0x57, 0xe2, 0x8a, 0x34, 0x54, 0x98, 0x6a, 0xaa, 0xb5, 0xca, 0xd5],
    [0x51, 0x2d, 0x03, 0x1e, 0xcf, 0x6d, 0x66, 0x6e, 0x91, 0x36, 0x56, 0xc9, 0xc6, 0x06, 0x01, 0x1a, 0xa5, 0x8e, 0xe8, 0x7a, 0x77, 0x16, 0xb4, 0x86, 0x1e, 0x7f, 0x9e, 0xf9, 0x34, 0x5f, 0x9c, 0x54],
    [0xcd, 0x81, 0xb9, 0xf5, 0xe2, 0x0b, 0xef, 0xef, 0x34, 0xba, 0x10, 0x22, 0x96, 0xdf, 0x07, 0xdc, 0x63, 0xa4, 0x67, 0x11, 0x19, 0x68, 0x31, 0xe0, 0x86, 0xd7, 0xa5, 0x81, 0xf9, 0x6d, 0xad, 0x93],
    [0xe4, 0x7b, 0x97, 0x8f, 0x61, 0x51, 0xe2, 0x72, 0x25, 0x37, 0x5f, 0xa5, 0xd7, 0x55, 0x64, 0x01, 0x43, 0xae, 0x36, 0x7a, 0x55, 0xd8, 0xad, 0xf8, 0xcd, 0xc8, 0xef, 0xbb, 0x82, 0x73, 0x64, 0x4b],
    [0x98, 0x79, 0x57, 0x23, 0xea, 0x34, 0xb6, 0x97, 0xce, 0x79, 0xdd, 0x52, 0xc7, 0x71, 0x9d, 0xaa, 0x1e, 0x9d, 0x3f, 0xf1, 0xab, 0x6f, 0x51, 0x69, 0x89, 0x16, 0x1d, 0x3e, 0x44, 0xb1, 0x57, 0xa6],
    [0x84, 0x60, 0x09, 0x6a, 0x9b, 0x2c, 0x2f, 0x8e, 0x11, 0x89, 0x3e, 0xe2, 0xdc, 0xfc, 0xf1, 0x52, 0xa7, 0x0a, 0x28, 0x60, 0x3f, 0x8c, 0xc3, 0xe9, 0x2b, 0x68, 0x23, 0x70, 0xd9, 0xc8, 0x95, 0x1f],
    [0x6a, 0x32, 0xd8, 0x68, 0x6d, 0x16, 0xdf, 0xc1, 0x39, 0x7a, 0xab, 0x25, 0xd7, 0x68, 0x44, 0xe0, 0xdb, 0x5d, 0x7e, 0x0a, 0x05, 0x7d, 0x8b, 0xc6, 0x6d, 0x1f, 0x0b, 0x5a, 0xd7, 0x60, 0x8e, 0xd5],
    [0xe1, 0x6c, 0x45, 0x00, 0x46, 0xfc, 0x78, 0x63, 0x8c, 0x6b, 0x42, 0xc2, 0xfa, 0xf2, 0x9d, 0xdf, 0x6b, 0x1f, 0xff, 0x31, 0x47, 0x71, 0x50, 0x5b, 0x51, 0x8e, 0xb9, 0x3c, 0xb4, 0xda, 0x20, 0x6e],
    [0x76, 0x7a, 0x59, 0xcc, 0xe1, 0xbf, 0xc9, 0xd2, 0x5c, 0x48, 0x29, 0xab, 0x81, 0x81, 0x91, 0x7a, 0x55, 0x03, 0x76, 0x20, 0x2e, 0x44, 0x26, 0x85, 0x48, 0x0f, 0xbe, 0xfe, 0x7e, 0x60, 0xdf, 0xa1],
    [0x55, 0x64, 0x74, 0x77, 0xb1, 0x33, 0xd3, 0x8a, 0x86, 0x34, 0x8b, 0x1c, 0x2b, 0x8c, 0x95, 0xa3, 0x59, 0x6c, 0xf3, 0xad, 0x0d, 0x44, 0x41, 0xc2, 0xec, 0x0b, 0xf9, 0xe5, 0xae, 0x97, 0x7d, 0x88],
];

pub const DOMAIN_PK: u64 = 1;
pub const DOMAIN_UTXO: u64 = 2;
pub const DOMAIN_NULL: u64 = 3;
pub const DOMAIN_MERKLE: u64 = 4;

pub const WITHDRAW_N: usize = 1024;
pub const WITHDRAW_COLS: usize = 28;
pub const WITHDRAW_NUM_ALPHAS: usize = 512;

pub const BATCH_N: usize = 2048;
pub const BATCH_COLS: usize = 46;
pub const BATCH_NUM_ALPHAS: usize = 1500;
pub const MAX_BATCH_INPUTS: usize = 2;
pub const MAX_BATCH_OUTPUTS: usize = 4;
pub const RANGE_BITS: usize = 60;

/// Poseidon2 width t = 12 (8 rate + 4 domain/capacity = 256-bit post-quantum capacity)
pub const P2_WIDTH: usize = 12;
pub const BLOCK_ROWS: usize = 32;

// ---------------------------------------------------------------------------
// 1. Goldilocks Field F_p & Quadratic Extension F_{p^2} (u^2 = 7)
// ---------------------------------------------------------------------------

#[inline(always)]
pub fn fp_add(a: u64, b: u64) -> u64 {
    // a, b < GOLDILOCKS_MOD (< 2^64). 2^64 ≡ EPSILON (0xFFFF_FFFF) mod p.
    let (mut s, ov) = a.overflowing_add(b);
    if ov {
        s = s.wrapping_add(0xFFFF_FFFF);
    }
    if s >= GOLDILOCKS_MOD {
        s -= GOLDILOCKS_MOD;
    }
    s
}

#[inline(always)]
pub fn fp_sub(a: u64, b: u64) -> u64 {
    if a >= b {
        a - b
    } else {
        GOLDILOCKS_MOD - b + a
    }
}

/// Fast branchless Goldilocks (p = 2^64 - 2^32 + 1) reduction using 2^64 = 2^32 - 1 and 2^96 = -1 (mod p).
/// Eliminates slow `__udivti3` 128-bit software division inside Solana's sBPF VM (~50x faster).
#[inline(always)]
pub fn fold_goldilocks(x: u128) -> u64 {
    const EPSILON: u64 = 0xFFFF_FFFF;
    let x_lo = x as u64;
    let x_hi_full = (x >> 64) as u64;
    let x_mid = x_hi_full & EPSILON;
    let x_hi = x_hi_full >> 32;

    let (mut d, borrow) = x_lo.overflowing_sub(x_hi);
    if borrow {
        d = d.wrapping_sub(EPSILON);
    }
    let e = (x_mid << 32).wrapping_sub(x_mid);
    let (mut res, carry) = d.overflowing_add(e);
    if carry {
        res = res.wrapping_add(EPSILON);
    }
    if res >= GOLDILOCKS_MOD {
        res -= GOLDILOCKS_MOD;
    }
    res
}

/// Pure 64-bit Goldilocks multiply avoiding u128 `__multi3` software emulation on sBPF.
#[inline(always)]
pub fn fp_mul(a: u64, b: u64) -> u64 {
    const EPSILON: u64 = 0xFFFF_FFFF;
    let a0 = (a as u32) as u64;
    let a1 = a >> 32;
    let b0 = (b as u32) as u64;
    let b1 = b >> 32;

    let lo = a0.wrapping_mul(b0);
    let mid1 = a0.wrapping_mul(b1);
    let mid2 = a1.wrapping_mul(b0);
    let hi = a1.wrapping_mul(b1);

    let (mid, mid_c) = mid1.overflowing_add(mid2);
    let (x_lo, c1) = lo.overflowing_add(mid << 32);
    let x_hi_full = hi
        .wrapping_add(mid >> 32)
        .wrapping_add((mid_c as u64) << 32)
        .wrapping_add(c1 as u64);

    let x_mid = x_hi_full & EPSILON;
    let x_hi = x_hi_full >> 32;

    let (mut d, borrow) = x_lo.overflowing_sub(x_hi);
    if borrow {
        d = d.wrapping_sub(EPSILON);
    }
    let e = (x_mid << 32).wrapping_sub(x_mid);
    let (mut res, carry) = d.overflowing_add(e);
    if carry {
        res = res.wrapping_add(EPSILON);
    }
    if res >= GOLDILOCKS_MOD {
        res -= GOLDILOCKS_MOD;
    }
    res
}

#[inline(always)]
fn fp_mul_small(a: u64, d: u64) -> u64 {
    const EPSILON: u64 = 0xFFFF_FFFF;
    let lo = ((a as u32) as u64).wrapping_mul(d);
    let hi = (a >> 32).wrapping_mul(d);
    let (x_lo, c1) = lo.overflowing_add(hi << 32);
    let x_mid = (hi >> 32).wrapping_add(c1 as u64);
    let e = (x_mid << 32).wrapping_sub(x_mid);
    let (mut res, carry) = x_lo.overflowing_add(e);
    if carry {
        res = res.wrapping_add(EPSILON);
    }
    if res >= GOLDILOCKS_MOD {
        res -= GOLDILOCKS_MOD;
    }
    res
}

pub fn fp_pow7(x: u64) -> u64 {
    let x2 = fp_mul(x, x);
    let x4 = fp_mul(x2, x2);
    let x6 = fp_mul(x4, x2);
    fp_mul(x6, x)
}

pub fn fp_pow(mut base: u64, mut exp: u64) -> u64 {
    let mut res = 1u64;
    base %= GOLDILOCKS_MOD;
    while exp > 0 {
        if exp & 1 == 1 {
            res = fp_mul(res, base);
        }
        base = fp_mul(base, base);
        exp >>= 1;
    }
    res
}

pub fn fp_inv(a: u64) -> u64 {
    if a == 0 {
        return 0;
    }
    fp_pow(a, GOLDILOCKS_MOD - 2)
}

pub fn root_of_unity(n: usize) -> u64 {
    assert!(n.is_power_of_two() && n >= 1);
    let log2 = n.trailing_zeros();
    fp_pow(ROOT_2_32, 1u64 << (32 - log2))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Fp2 {
    pub c0: u64,
    pub c1: u64,
}

impl Fp2 {
    pub const ZERO: Self = Self { c0: 0, c1: 0 };
    pub const ONE: Self = Self { c0: 1, c1: 0 };

    #[inline(always)]
    pub fn from_fp(x: u64) -> Self {
        Self {
            c0: reduce_u64(x),
            c1: 0,
        }
    }

    #[inline(always)]
    pub fn add(self, o: Self) -> Self {
        Self {
            c0: fp_add(self.c0, o.c0),
            c1: fp_add(self.c1, o.c1),
        }
    }

    #[inline(always)]
    pub fn sub(self, o: Self) -> Self {
        Self {
            c0: fp_sub(self.c0, o.c0),
            c1: fp_sub(self.c1, o.c1),
        }
    }

    /// Karatsuba multiplication in F_{p^2} = F_p[u]/(u^2 - 7): 3 general fp_mul + 1 small mul.
    #[inline(never)]
    pub fn mul(self, o: Self) -> Self {
        let a0b0 = fp_mul(self.c0, o.c0);
        let a1b1 = fp_mul(self.c1, o.c1);
        let s_a = fp_add(self.c0, self.c1);
        let s_b = fp_add(o.c0, o.c1);
        let mid = fp_mul(s_a, s_b);
        Self {
            c0: fp_add(a0b0, fp_mul_small(a1b1, COSET_OFFSET)),
            c1: fp_sub(fp_sub(mid, a0b0), a1b1),
        }
    }

    pub fn mul_fp(self, s: u64) -> Self {
        Self {
            c0: fp_mul(self.c0, s),
            c1: fp_mul(self.c1, s),
        }
    }

    pub fn mul_fp_small(self, s: u64) -> Self {
        Self {
            c0: fp_mul_small(self.c0, s),
            c1: fp_mul_small(self.c1, s),
        }
    }

    pub fn pow(mut self, mut exp: u64) -> Self {
        let mut res = Self::ONE;
        while exp > 0 {
            if exp & 1 == 1 {
                res = res.mul(self);
            }
            self = self.mul(self);
            exp >>= 1;
        }
        res
    }

    pub fn pow7(self) -> Self {
        let x2 = self.mul(self);
        let x4 = x2.mul(x2);
        let x6 = x4.mul(x2);
        x6.mul(self)
    }

    pub fn inv(self) -> Self {
        let norm = fp_sub(
            fp_mul(self.c0, self.c0),
            fp_mul(COSET_OFFSET, fp_mul(self.c1, self.c1)),
        );
        let inv_norm = fp_inv(norm);
        Self {
            c0: fp_mul(self.c0, inv_norm),
            c1: fp_mul(fp_sub(0, self.c1), inv_norm),
        }
    }

    pub fn to_bytes(self) -> [u8; 16] {
        let mut out = [0u8; 16];
        out[..8].copy_from_slice(&self.c0.to_le_bytes());
        out[8..].copy_from_slice(&self.c1.to_le_bytes());
        out
    }

    pub fn from_bytes(b: &[u8]) -> Option<Self> {
        if b.len() < 16 {
            return None;
        }
        let c0 = u64::from_le_bytes(b[..8].try_into().ok()?);
        let c1 = u64::from_le_bytes(b[8..16].try_into().ok()?);
        if c0 >= GOLDILOCKS_MOD || c1 >= GOLDILOCKS_MOD {
            return None;
        }
        Some(Self { c0, c1 })
    }
}

fn batch_inv_fp2_in_place(vals: &mut [Fp2]) {
    let n = vals.len();
    if n == 0 {
        return;
    }
    let mut prods = vec![Fp2::ONE; n];
    let mut acc = Fp2::ONE;
    for i in 0..n {
        acc = acc.mul(vals[i]);
        prods[i] = acc;
    }
    let mut inv_acc = acc.inv();
    for i in (0..n).rev() {
        let prev = if i > 0 { prods[i - 1] } else { Fp2::ONE };
        let orig = vals[i];
        vals[i] = inv_acc.mul(prev);
        inv_acc = inv_acc.mul(orig);
    }
}

fn batch_inv_fp2(vals: &[Fp2]) -> Vec<Fp2> {
    let mut out = vals.to_vec();
    batch_inv_fp2_in_place(&mut out);
    out
}

pub fn is_canonical_felts_bytes32(bytes: &[u8; 32]) -> bool {
    for i in 0..4 {
        let v = u64::from_le_bytes(bytes[i * 8..(i + 1) * 8].try_into().unwrap());
        if v >= GOLDILOCKS_MOD {
            return false;
        }
    }
    true
}

#[inline(always)]
fn reduce_u64(v: u64) -> u64 {
    // GOLDILOCKS_MOD > 2^63, so any u64 satisfies v < 2 * GOLDILOCKS_MOD.
    if v >= GOLDILOCKS_MOD {
        v - GOLDILOCKS_MOD
    } else {
        v
    }
}

pub fn bytes32_to_felts(bytes: &[u8; 32]) -> [u64; 4] {
    let mut out = [0u64; 4];
    for i in 0..4 {
        let v = u64::from_le_bytes(bytes[i * 8..(i + 1) * 8].try_into().unwrap());
        out[i] = reduce_u64(v);
    }
    out
}

pub fn felts_to_bytes32(felts: &[u64; 4]) -> [u8; 32] {
    let mut out = [0u8; 32];
    for i in 0..4 {
        out[i * 8..(i + 1) * 8].copy_from_slice(&reduce_u64(felts[i]).to_le_bytes());
    }
    out
}

// ---------------------------------------------------------------------------
// 2. Deterministic Poseidon2 (t = 12) over Goldilocks
// ---------------------------------------------------------------------------

const INTERNAL_DIAG: [u64; P2_WIDTH] = [1, 2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31];

const P2_RC: [[u64; P2_WIDTH]; 32] = [
    [0x0e98c88735a3a6d5, 0x842fc9cfffda1aad, 0xf63760c50759d7f5, 0x33b26896b30f705d, 0x0b9c8e317d71c6a5, 0x3d1a244219d04195, 0xce07d99e316583eb, 0x837d987de6432fda, 0x5deefb7f4368d251, 0x1fbebb043eaba733, 0xb14362791b05e23b, 0x76c414f0567d6027],
    [0x7673c7268db9d1e1, 0x763bb306a341fd31, 0x320c5a5b5e2688c0, 0x27fb695885247e54, 0x26fa89cd4597f45d, 0x52de35b27f4e846e, 0xeee6e27d908ded47, 0x54c4b60429b79ff6, 0xf677c5bef10bf222, 0x98e3ef31216f0f33, 0xa470ca844d286506, 0x0809feb839cfcde0],
    [0xafda6c2d8f7cc79d, 0xcfd1db65c305d66d, 0x9dface012ba8bbaf, 0xd7f7b89c8bd9353a, 0xa680744370c304ca, 0xa1ca08ad23aa075e, 0xa52651b9db41d193, 0x6d59127bb67a6ae2, 0xd3a87d4f7f475ba6, 0x76c352b7448a000a, 0x39e6ed401f183db8, 0x211b31b6ef7df6da],
    [0xa89b30544b32f6bc, 0x088b259c80a6e955, 0x298bf38d1e9a77ed, 0x3988910c7d0577a5, 0x0bd126fbc5f4e7e3, 0x0bedea72438aada3, 0x5869dce235aa948c, 0x8d5ef3271d1f51df, 0xa02b59af28ee52ef, 0x0505672efe9ad99f, 0x775f5fcb998a5323, 0xd57d773b99279a25],
    [0xbf0c40349b9bbf89, 0xd0bf86588ec3a8fa, 0x3d49a584def3ef3e, 0x4365402f65aa2085, 0xb6c2f7e2534d36b0, 0xdd1030adca758d5a, 0x7ef464d22fd68370, 0xde5f1533e733526a, 0xb6d646451a93a49e, 0x8a6de79af6528995, 0x7ca2716c45bb85ea, 0x95b115d570e9b3ab],
    [0x68dba22871c19d2b, 0x0e8dce4df22b06a6, 0x3599b9ff2e99e16a, 0xd0efb32aa7c44000, 0x227dee27ca1fdfa4, 0xe573eb224dd53498, 0xfe8cb0cdfa0d5b90, 0xaacae6eeb3d71569, 0xe82ec2fb0ae0a1ab, 0x13254ee18d7e933b, 0x6046fc2fa9e37d85, 0x9091869e3b3abd60],
    [0xb181e487c50c8c9b, 0x1535d535b43a10b2, 0x08f3dea2419d1015, 0x215ba5f001ba81f7, 0x1d1e8c4aa2db5c97, 0xb8b3182d3fbf6d96, 0x6be71d67faa2122a, 0xf7bf36224f1f20c2, 0x99b0e02843967072, 0xcf96ba0ff193b8bb, 0xd86eafea8ef42a2d, 0xe51c01bf76f3ce3e],
    [0xfcce0922eb3317b5, 0x0ff332b375cb5954, 0xec0cb8a63a4e13d4, 0x133f6699327274fe, 0xd3a60e711bfa1ff2, 0xd7ddf11f591bebac, 0xf52fad26a945d895, 0xae28bc4b79f6883f, 0x7a9dc56272749a68, 0xb67c76483c08e212, 0x30100e89fa0f8c3f, 0x368dec7829522dd3],
    [0x2478bfd96771932c, 0xf3ba03bc0323bdfb, 0xc3815a557f459cfc, 0xdb16ab23dd970a23, 0x1999927b18540e3b, 0x8e6df7abc4542baa, 0xbc6f0754aea9ef7e, 0x927a8cf0f7d8c42f, 0x86ca0615885c9103, 0xe61a68fd13fd5cb5, 0xc5e4f62139fc6b07, 0x8f658ce283af508b],
    [0x9813826d390d01db, 0x4641866248015b59, 0x894cc04c4e30b89b, 0xbb0e22d0c5bd710a, 0x354b0d54c14b8487, 0x971d3ea33cc372fe, 0xf90d66058137554b, 0x776bd1a3b9859067, 0x23a2a4e3677d2fa2, 0xd378c9e681983713, 0x4c023ff51a66ab77, 0x1c452f5978c0c771],
    [0x451765c1477a01f7, 0xdc4c2aef344de5fa, 0x8b3941dfc3b16a16, 0x7b1b8b831900b615, 0x0cec3e500f80ba74, 0x43c982fd34ca9527, 0x63719b95c1885111, 0xdae7e44c5f6baa43, 0x403f87168f047d7d, 0x29105cc87e7cd5a6, 0x9a0130c425e59a47, 0x399b083082e07773],
    [0xc3461a93ddb72ca1, 0x1bb224827fb87958, 0xc2d3e4b460b77f33, 0xcd3ec75c59027f1a, 0x9af92caaaea1c4e2, 0x09f58ae040bf73fb, 0x0a99fa812badf6e3, 0x84caed68311a5a58, 0xa2f059dff2d0faa6, 0x104becaad3adb6f7, 0xff6f122e34cf3796, 0xe46519fd6f80a1b0],
    [0x97a77214c72f91ed, 0x459d8763c9403d8b, 0x5316f55d05e3ec76, 0x3716ce63933c1abb, 0x0a94f2bc151ea763, 0xee837932ede7d37f, 0x20d34fec8e0095ed, 0xcb97f0a603da0fe1, 0xcb47ab84dad58af1, 0x0144d0ae0f79700d, 0xdf1728fddef535b6, 0x52bfa27d28b5f69a],
    [0x00c14249da06f0fe, 0xbba31d8a23e2d1ec, 0x368dff2679b18283, 0x12148f8684541075, 0xdb867741a831b9c0, 0x0d7db94340baaf74, 0x765f268da413ec2b, 0xbb3ca5d3ba117ad7, 0xb9dd0c50886c5725, 0xd8e427b1d1924777, 0xfbc4e202888a04a3, 0xcff1be9758bf7985],
    [0x34d30d762860a3d9, 0x4e787f88785c1ef5, 0x4388794f84798b5f, 0xde26dca5675689eb, 0x83ffa64ea8750f17, 0xa688091bfcc4451c, 0xf4b456ce154b694e, 0x654c2e00d0e1e897, 0xfbf94b27bf3a4bcf, 0x3f80dfda1267cdae, 0x0de3bc47f1fa2557, 0x4dc5c76f310d39e9],
    [0x9411c1b8be9ff2cb, 0xbc0673a39be52f94, 0xe78a50f2020b2c07, 0x7f0129c19836a8b4, 0xc060800a48ad4e18, 0xfa65c4f682938f1b, 0x0cae6aa573cb9f09, 0xf0d9b52187a573d8, 0x12b6a69f69727a74, 0x48484eae7845afe4, 0x9dad499525990086, 0x59ba826a9f15f037],
    [0xc6234198f69d4fab, 0x416714b9fa0d84ee, 0x0143bc8ae64e9d34, 0x3c9893c6681168d6, 0x45fb175edf33788a, 0x2f4fc39cce5b83da, 0xafd4c1a24e030fee, 0xee5c00e7b2aba397, 0x6a85e4fedf4655c4, 0x41a5c88e945b6163, 0x49164408ba4e14af, 0x353b5a89a114a66b],
    [0x54e70187537d16f7, 0xcd1a24540dedf1d9, 0x9953cf22f674a108, 0xc8c7f5483500d658, 0xb67bcb33555e3d2d, 0xd993518cb32c6d36, 0x0a5053fb1873b87e, 0x91f7c0d85503286e, 0xa8a894d3f5e7bca2, 0xb59ccc8bd665f241, 0xbe98ecd8deef960a, 0xc0fddd891305a6bc],
    [0xed90565504fdfe55, 0xc050b5de1737d41b, 0x4fe861b64cc99b8d, 0xa600f63992e09e96, 0x6b1d46afd033bcb4, 0xe91290a7962461e5, 0x0f0db69319461ed1, 0x819b6b32d5486cde, 0xd7e01fba93ef935a, 0xfc01421ded6f1372, 0x0ed57c205ec1d2b3, 0x9258b6eca8fc9355],
    [0xbfe8d756d477ac67, 0x2e3c7f58aecb9186, 0x7f212ca2e3726e26, 0x19d3209eae5d1c8b, 0xce1d4f80ddcfd9c2, 0x0d1faeb2e51050fc, 0xda948bf4a97b4087, 0xbac7b2c0ae051a14, 0x2b3f43646b756a84, 0x04c02c646f13df18, 0xe503d8088ec57d75, 0xde3ea2d3bdccdb64],
    [0xc0cc49f73dd1ccc0, 0x8c996a3dc2f12fc7, 0x36a6f24636ed07e0, 0x87ea6af659074e20, 0x5e43599b6ab5be54, 0xff74d1717b51ab94, 0xa6f95ee71592d319, 0xdb7ea6addf37588b, 0x13749bd010774a0b, 0x72f4b0bf0b33cd52, 0xf325aa90e2f1f318, 0xc92d04cdff89bb84],
    [0x6c57a66427538fca, 0xb08eb5e57ee03315, 0x03c78a81435e6ffb, 0x81a1d9474d773933, 0xac4e4665dffff1d1, 0x40eb21c59d1d7b96, 0xfd0fd6dfc729cf56, 0xbba40eb789c8429b, 0x03843dddd1abb906, 0x981d53cc717618ab, 0xd954a18e1f8be705, 0x582fa59858ac2938],
    [0x66b94179b1a74abe, 0x0a5fa5c4709a389d, 0xefaf9fc6ff6af4ce, 0xd07bbfdef652519e, 0x97ee143455c53819, 0xd5890394d86c8878, 0x5c3f64dd32fcf608, 0x070023532cf98d36, 0x4f010cf00c005f9a, 0x6e6570d9d6fde47d, 0xe3618aaf76e4cf7d, 0xac7764ef6136ecbb],
    [0xce510a37e181092a, 0x24923b243acd6e2e, 0xd2c75e47ad953c78, 0xd3c3c54922231531, 0x4b18ee7d156a29ac, 0xd1f15e21991f07bc, 0x48b3261cfb50acb8, 0x0976a88a0c68460e, 0xf3fe043b499d955a, 0xcf39943ad79f26b9, 0xe7413549b33a78a0, 0x39b35907964e6efb],
    [0x67c2408e37df3fd9, 0x194e7ea8ac2cce0e, 0xa365c0da4841d61f, 0x95f82d0184a782a3, 0x3cfdf697e6dc777b, 0xd330aa2b14eedcba, 0x3b8f6806c6389415, 0x7ab430eafc8f9b51, 0x06dde1b7424403a7, 0x30d56679d7814a7e, 0x6f5700bc6b23614d, 0x4bfe2d977235156e],
    [0xb5d4533fa4428ea2, 0x7afc6c1ea992b0df, 0xc4112258c6dd4857, 0x9ca800c0033eebec, 0x7ed269f6f7fcb51b, 0x532ded7836831639, 0x33560aab00474985, 0xe394a3921dab345a, 0x5dda2adf7f7a6e3d, 0x9ff31adf905f85ed, 0xb7bbc52827061403, 0x2807699fb7a387b6],
    [0x01574a06b52439da, 0x036c05cefdf28c86, 0x76dff7130a544ccc, 0xd7f25eab029b5e0f, 0x40af86acec76f0cb, 0x929a7dbab376aa66, 0x87fe3e9c8bc63eed, 0x723b84800974f244, 0x489285bcdc4845b4, 0xc45b0fce19166740, 0xa6e4c1442c8ae87b, 0x8b133fdd68bd060e],
    [0xf935764df8aab0d2, 0xbfc6a00045c1253c, 0xf167db3cfd602ecf, 0xda55cbb56854b5fc, 0x97cc91c025e75d75, 0x0bcd9d5ce54b4ea5, 0x6321dbb05682b75a, 0xfc8ad3de8b012add, 0x71ac6948ea63d7b0, 0x40381da82bc2a18a, 0xdf3a976a43536178, 0x885a6dbcdc5e94c2],
    [0x45f8dd6fac1850d4, 0xc6bda95634f7b3e9, 0x0ac427bce6d21511, 0xf1728539583a5b6a, 0xc371f51c29ef097c, 0x9772d935b4ab4208, 0x2aa45a223433bf17, 0xdd344cfc03cc5a20, 0x8b502029c30de8cd, 0x936a70331c733e2a, 0x89b58eaf7768f729, 0xb91a089c4c3e4643],
    [0x22e218da8fc4bf92, 0xc5c23fb6b16b30d2, 0x456eca47c55f830d, 0xcd0743d9944fcfee, 0x0501ebab25171997, 0xb5667c8c59cd3265, 0x0ee28ffcb91ebd8c, 0x74a0a5e3b1ad41b9, 0x6b2bf982c372a324, 0x79e3dbcd1578b3d3, 0x111f2f032eb3ba65, 0x7b9e8f57493b5b33],
    [0x75e5eebb0e98633b, 0xb6aabb821c844c8f, 0xad5c7d46d64ed13f, 0xaedfec2ef808251a, 0xb6fd9fabe69dc85b, 0x51eeaf9223e6ffc1, 0xaeb710ae54419e69, 0x8d9970b773406791, 0x1ecb46864b34a9ba, 0x4714bb1ddcc2ee04, 0x14ea364275fb2b52, 0xbf2ac40f96d112ae],
    [0xbf6e513a8fcdd096, 0x817baa659b459c8f, 0x82048d2397d55abe, 0xda8556a5e4be41b9, 0xa4a69c7f4601df1a, 0xa79fff0f401c7fea, 0xbd383e37b946b1bb, 0x053117b4aaaa96cf, 0xfa19ace9c46b9278, 0x7a7538ff29bbcc0e, 0x019e5200939b49b1, 0x664d21303a52179e],
];

#[inline(always)]
fn p2_rc_word(round_idx: usize, col: usize) -> u64 {
    P2_RC[round_idx][col]
}

#[inline(always)]
fn apply_m4(x: &mut [u64; 4]) {
    let t0 = fp_add(x[0], x[1]);
    let t1 = fp_add(x[2], x[3]);
    let t2 = fp_add(fp_add(x[1], x[1]), t1);
    let t3 = fp_add(fp_add(x[3], x[3]), t0);
    let t1_4 = fp_add(fp_add(t1, t1), fp_add(t1, t1));
    let t0_4 = fp_add(fp_add(t0, t0), fp_add(t0, t0));
    let t4 = fp_add(t1_4, t3);
    let t5 = fp_add(t0_4, t2);
    let t6 = fp_add(t3, t5);
    let t7 = fp_add(t2, t4);
    x[0] = t6;
    x[1] = t5;
    x[2] = t7;
    x[3] = t4;
}

pub fn apply_external_mds(state: &mut [u64; P2_WIDTH]) {
    for chunk in (0..P2_WIDTH).step_by(4) {
        let mut blk = [
            state[chunk],
            state[chunk + 1],
            state[chunk + 2],
            state[chunk + 3],
        ];
        apply_m4(&mut blk);
        state[chunk..chunk + 4].copy_from_slice(&blk);
    }
    let mut stored = [0u64; 4];
    for j in 0..4 {
        stored[j] = fp_add(fp_add(state[j], state[j + 4]), state[j + 8]);
    }
    for i in 0..P2_WIDTH {
        state[i] = fp_add(state[i], stored[i % 4]);
    }
}

pub fn apply_external_mds_fp2(state: &mut [Fp2; P2_WIDTH]) {
    let apply_m4_fp2 = |x: &mut [Fp2; 4]| {
        let t0 = x[0].add(x[1]);
        let t1 = x[2].add(x[3]);
        let t2 = x[1].add(x[1]).add(t1);
        let t3 = x[3].add(x[3]).add(t0);
        let t1_4 = t1.mul_fp(4);
        let t0_4 = t0.mul_fp(4);
        let t4 = t1_4.add(t3);
        let t5 = t0_4.add(t2);
        let t6 = t3.add(t5);
        let t7 = t2.add(t4);
        x[0] = t6;
        x[1] = t5;
        x[2] = t7;
        x[3] = t4;
    };
    for chunk in (0..P2_WIDTH).step_by(4) {
        let mut blk = [
            state[chunk],
            state[chunk + 1],
            state[chunk + 2],
            state[chunk + 3],
        ];
        apply_m4_fp2(&mut blk);
        state[chunk..chunk + 4].copy_from_slice(&blk);
    }
    let mut stored = [Fp2::ZERO; 4];
    for j in 0..4 {
        stored[j] = state[j].add(state[j + 4]).add(state[j + 8]);
    }
    for i in 0..P2_WIDTH {
        state[i] = state[i].add(stored[i % 4]);
    }
}

pub fn apply_internal_mds(state: &mut [u64; P2_WIDTH]) {
    let mut sum = 0u64;
    for i in 0..P2_WIDTH {
        sum = fp_add(sum, state[i]);
    }
    for i in 0..P2_WIDTH {
        state[i] = fp_add(sum, fp_mul_small(state[i], INTERNAL_DIAG[i]));
    }
}

pub fn apply_internal_mds_fp2(state: &mut [Fp2; P2_WIDTH]) {
    let mut sum = Fp2::ZERO;
    for i in 0..P2_WIDTH {
        sum = sum.add(state[i]);
    }
    for i in 0..P2_WIDTH {
        state[i] = sum.add(state[i].mul_fp_small(INTERNAL_DIAG[i]));
    }
}

#[cfg(not(target_os = "solana"))]
pub fn poseidon2_trace_block(init_state: [u64; P2_WIDTH]) -> [[u64; P2_WIDTH]; BLOCK_ROWS] {
    let mut rows = [[0u64; P2_WIDTH]; BLOCK_ROWS];
    rows[0] = init_state;
    let mut cur = init_state;

    apply_external_mds(&mut cur);
    rows[1] = cur;

    for step in 1..=4 {
        for j in 0..P2_WIDTH {
            cur[j] = fp_pow7(fp_add(cur[j], p2_rc_word(step, j)));
        }
        apply_external_mds(&mut cur);
        rows[step + 1] = cur;
    }

    for step in 5..=26 {
        cur[0] = fp_pow7(fp_add(cur[0], p2_rc_word(step, 0)));
        apply_internal_mds(&mut cur);
        rows[step + 1] = cur;
    }

    for step in 27..=30 {
        for j in 0..P2_WIDTH {
            cur[j] = fp_pow7(fp_add(cur[j], p2_rc_word(step, j)));
        }
        apply_external_mds(&mut cur);
        rows[step + 1] = cur;
    }

    rows
}

pub fn poseidon2_compress(domain: u64, left: &[u64; 4], right: &[u64; 4]) -> [u64; 4] {
    let mut cur = [0u64; P2_WIDTH];
    cur[0..4].copy_from_slice(left);
    cur[4..8].copy_from_slice(right);
    cur[8] = domain % GOLDILOCKS_MOD;

    apply_external_mds(&mut cur);
    for step in 1..=4 {
        for j in 0..P2_WIDTH {
            cur[j] = fp_pow7(fp_add(cur[j], p2_rc_word(step, j)));
        }
        apply_external_mds(&mut cur);
    }
    for step in 5..=26 {
        cur[0] = fp_pow7(fp_add(cur[0], p2_rc_word(step, 0)));
        apply_internal_mds(&mut cur);
    }
    for step in 27..=30 {
        for j in 0..P2_WIDTH {
            cur[j] = fp_pow7(fp_add(cur[j], p2_rc_word(step, j)));
        }
        apply_external_mds(&mut cur);
    }
    [cur[0], cur[1], cur[2], cur[3]]
}

pub fn poseidon2_compress_bytes(domain: u64, left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let l = bytes32_to_felts(left);
    let r = bytes32_to_felts(right);
    felts_to_bytes32(&poseidon2_compress(domain, &l, &r))
}

pub fn derive_note_pk(spend_secret: &[u64; 4]) -> [u64; 4] {
    poseidon2_compress(DOMAIN_PK, spend_secret, &[0u64; 4])
}

pub fn derive_utxo_commitment(
    note_pk: &[u64; 4],
    amount_lamports: u64,
    blinding: &[u64; 3],
) -> [u64; 4] {
    poseidon2_compress(
        DOMAIN_UTXO,
        note_pk,
        &[
            amount_lamports % GOLDILOCKS_MOD,
            blinding[0] % GOLDILOCKS_MOD,
            blinding[1] % GOLDILOCKS_MOD,
            blinding[2] % GOLDILOCKS_MOD,
        ],
    )
}

pub fn derive_nullifier(spend_secret: &[u64; 4], leaf_index: u64) -> [u64; 4] {
    poseidon2_compress(
        DOMAIN_NULL,
        spend_secret,
        &[leaf_index % GOLDILOCKS_MOD, 0, 0, 0],
    )
}

#[cfg(not(target_os = "solana"))]
pub fn poseidon2_zero_hashes() -> [[u8; 32]; TREE_DEPTH + 1] {
    POSEIDON2_ZERO_HASHES
}

pub fn compute_merkle_root_from_branch(
    leaf: &[u64; 4],
    siblings: &[[u64; 4]; TREE_DEPTH],
    leaf_index: u64,
) -> [u64; 4] {
    let mut cur = *leaf;
    for d in 0..TREE_DEPTH {
        let bit = (leaf_index >> d) & 1;
        cur = if bit == 0 {
            poseidon2_compress(DOMAIN_MERKLE, &cur, &siblings[d])
        } else {
            poseidon2_compress(DOMAIN_MERKLE, &siblings[d], &cur)
        };
    }
    cur
}

// ---------------------------------------------------------------------------
// 3. NTT / INTT & Keccak Merkle Tree for FRI-STARK
// ---------------------------------------------------------------------------

fn bit_reverse(mut x: usize, log_n: u32) -> usize {
    let mut r = 0;
    for _ in 0..log_n {
        r = (r << 1) | (x & 1);
        x >>= 1;
    }
    r
}

pub fn ntt_fp(vals: &mut [u64], inverse: bool) {
    let n = vals.len();
    assert!(n.is_power_of_two());
    let log_n = n.trailing_zeros();
    for i in 0..n {
        let j = bit_reverse(i, log_n);
        if i < j {
            vals.swap(i, j);
        }
    }
    let mut w_base = root_of_unity(n);
    if inverse {
        w_base = fp_inv(w_base);
    }
    let mut len = 2;
    while len <= n {
        let step = n / len;
        let w_len = fp_pow(w_base, step as u64);
        let half = len / 2;
        for i in (0..n).step_by(len) {
            let mut w = 1u64;
            for j in 0..half {
                let u = vals[i + j];
                let v = fp_mul(vals[i + j + half], w);
                vals[i + j] = fp_add(u, v);
                vals[i + j + half] = fp_sub(u, v);
                w = fp_mul(w, w_len);
            }
        }
        len <<= 1;
    }
    if inverse {
        let inv_n = fp_inv(n as u64);
        for v in vals.iter_mut() {
            *v = fp_mul(*v, inv_n);
        }
    }
}

pub fn ntt_fp2(vals: &mut [Fp2], inverse: bool) {
    let n = vals.len();
    assert!(n.is_power_of_two());
    let log_n = n.trailing_zeros();
    for i in 0..n {
        let j = bit_reverse(i, log_n);
        if i < j {
            vals.swap(i, j);
        }
    }
    let mut w_base = root_of_unity(n);
    if inverse {
        w_base = fp_inv(w_base);
    }
    let mut len = 2;
    while len <= n {
        let step = n / len;
        let w_len = fp_pow(w_base, step as u64);
        let half = len / 2;
        for i in (0..n).step_by(len) {
            let mut w = 1u64;
            for j in 0..half {
                let u = vals[i + j];
                let v = vals[i + j + half].mul_fp(w);
                vals[i + j] = u.add(v);
                vals[i + j + half] = u.sub(v);
                w = fp_mul(w, w_len);
            }
        }
        len <<= 1;
    }
    if inverse {
        let inv_n = fp_inv(n as u64);
        for v in vals.iter_mut() {
            *v = v.mul_fp(inv_n);
        }
    }
}

#[cfg(not(target_os = "solana"))]
fn eval_poly_fp_on_coset(coeffs: &[u64], lde_size: usize) -> Vec<u64> {
    let mut buf = vec![0u64; lde_size];
    let mut scale = 1u64;
    for (i, &c) in coeffs.iter().enumerate() {
        buf[i] = fp_mul(c, scale);
        scale = fp_mul(scale, COSET_OFFSET);
    }
    ntt_fp(&mut buf, false);
    buf
}

#[cfg(not(target_os = "solana"))]
fn eval_poly_fp2_on_coset(coeffs: &[Fp2], lde_size: usize) -> Vec<Fp2> {
    let mut buf = vec![Fp2::ZERO; lde_size];
    let mut scale = 1u64;
    for (i, &c) in coeffs.iter().enumerate() {
        buf[i] = c.mul_fp(scale);
        scale = fp_mul(scale, COSET_OFFSET);
    }
    ntt_fp2(&mut buf, false);
    buf
}

fn eval_poly_at_fp2(coeffs: &[Fp2], z: Fp2) -> Fp2 {
    let mut acc = Fp2::ZERO;
    for &c in coeffs.iter().rev() {
        acc = acc.mul(z).add(c);
    }
    acc
}

fn eval_fp_poly_at_fp2(coeffs: &[u64], z: Fp2) -> Fp2 {
    let mut acc = Fp2::ZERO;
    for &c in coeffs.iter().rev() {
        acc = acc.mul(z).add(Fp2::from_fp(c));
    }
    acc
}

#[cfg(not(target_os = "solana"))]
struct KeccakMerkleTree {
    nodes: Vec<[u8; 32]>,
    n: usize,
}

#[cfg(not(target_os = "solana"))]
impl KeccakMerkleTree {
    fn build(leaves: Vec<[u8; 32]>) -> Self {
        let n = leaves.len();
        assert!(n.is_power_of_two());
        let mut nodes = vec![[0u8; 32]; 2 * n];
        for i in 0..n {
            nodes[n + i] = leaves[i];
        }
        for i in (1..n).rev() {
            let mut pair = [0u8; 64];
            pair[..32].copy_from_slice(&nodes[2 * i]);
            pair[32..].copy_from_slice(&nodes[2 * i + 1]);
            nodes[i] = keccak256_bytes(&pair);
        }
        Self { nodes, n }
    }

    fn root(&self) -> [u8; 32] {
        self.nodes[1]
    }

    fn open(&self, idx: usize) -> Vec<[u8; 32]> {
        let mut branch = Vec::new();
        let mut pos = self.n + idx;
        while pos > 1 {
            branch.push(self.nodes[pos ^ 1]);
            pos >>= 1;
        }
        branch
    }
}

fn verify_merkle_leaf_raw(
    root: &[u8; 32],
    leaf: &[u8; 32],
    branch_bytes: &[u8],
    branch_len: usize,
    mut idx: usize,
    n: usize,
) -> bool {
    if branch_len >= 32
        || branch_bytes.len() != branch_len * 32
        || (1usize << branch_len) != n
        || idx >= n
    {
        return false;
    }
    let mut cur = *leaf;
    for lvl in 0..branch_len {
        let sib = &branch_bytes[lvl * 32..(lvl + 1) * 32];
        let mut pair = [0u8; 64];
        if idx & 1 == 0 {
            pair[..32].copy_from_slice(&cur);
            pair[32..].copy_from_slice(sib);
        } else {
            pair[..32].copy_from_slice(sib);
            pair[32..].copy_from_slice(&cur);
        }
        cur = keccak256_bytes(&pair);
        idx >>= 1;
    }
    &cur == root
}

#[cfg(not(target_os = "solana"))]
fn verify_merkle_leaf(
    root: &[u8; 32],
    leaf: &[u8; 32],
    branch: &[[u8; 32]],
    mut idx: usize,
    n: usize,
) -> bool {
    if 1usize << branch.len() != n || idx >= n {
        return false;
    }
    let mut cur = *leaf;
    for sib in branch {
        let mut pair = [0u8; 64];
        if idx & 1 == 0 {
            pair[..32].copy_from_slice(&cur);
            pair[32..].copy_from_slice(sib);
        } else {
            pair[..32].copy_from_slice(sib);
            pair[32..].copy_from_slice(&cur);
        }
        cur = keccak256_bytes(&pair);
        idx >>= 1;
    }
    &cur == root
}

#[inline(always)]
fn hash_fp_row(row: &[u64]) -> [u8; 32] {
    let mut stack = [0u8; 512];
    let needed = row.len() * 8;
    if needed <= stack.len() {
        for (i, &v) in row.iter().enumerate() {
            stack[i * 8..(i + 1) * 8].copy_from_slice(&v.to_le_bytes());
        }
        return keccak256_bytes(&stack[..needed]);
    }
    let mut buf = Vec::with_capacity(needed);
    for &v in row {
        buf.extend_from_slice(&v.to_le_bytes());
    }
    keccak256_bytes(&buf)
}

#[inline(always)]
fn hash_fp2_row(row: &[Fp2]) -> [u8; 32] {
    let mut stack = [0u8; 256];
    let needed = row.len() * 16;
    if needed <= stack.len() {
        for (i, &v) in row.iter().enumerate() {
            stack[i * 16..(i + 1) * 16].copy_from_slice(&v.to_bytes());
        }
        return keccak256_bytes(&stack[..needed]);
    }
    let mut buf = Vec::with_capacity(needed);
    for &v in row {
        buf.extend_from_slice(&v.to_bytes());
    }
    keccak256_bytes(&buf)
}

#[inline(always)]
fn hash_fri_pair(a: Fp2, b: Fp2) -> [u8; 32] {
    let mut buf = [0u8; 32];
    buf[..16].copy_from_slice(&a.to_bytes());
    buf[16..].copy_from_slice(&b.to_bytes());
    keccak256_bytes(&buf)
}

// ---------------------------------------------------------------------------
// 4. Fiat-Shamir Keccak-256 Transcript
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct FsTranscript {
    state: [u8; 32],
}

impl FsTranscript {
    fn new(domain: &[u8]) -> Self {
        Self {
            state: keccak256_bytes(domain),
        }
    }

    fn absorb(&mut self, data: &[u8]) {
        let mut stack = [0u8; 512];
        let needed = 32 + data.len();
        if needed <= stack.len() {
            stack[..32].copy_from_slice(&self.state);
            stack[32..needed].copy_from_slice(data);
            self.state = keccak256_bytes(&stack[..needed]);
            return;
        }
        let mut buf = Vec::with_capacity(needed);
        buf.extend_from_slice(&self.state);
        buf.extend_from_slice(data);
        self.state = keccak256_bytes(&buf);
    }

    fn challenge_fp2(&mut self, tag: u64) -> Fp2 {
        let mut buf = [0u8; 40];
        buf[..32].copy_from_slice(&self.state);
        buf[32..].copy_from_slice(&tag.to_le_bytes());
        self.state = keccak256_bytes(&buf);
        let mut c0 = u64::from_le_bytes(self.state[..8].try_into().unwrap());
        if c0 >= GOLDILOCKS_MOD {
            c0 -= GOLDILOCKS_MOD;
        }
        let mut c1 = u64::from_le_bytes(self.state[8..16].try_into().unwrap());
        if c1 >= GOLDILOCKS_MOD {
            c1 -= GOLDILOCKS_MOD;
        }
        Fp2 { c0, c1 }
    }

    fn challenge_index(&mut self, tag: u64, bound: usize) -> usize {
        let mut buf = [0u8; 40];
        buf[..32].copy_from_slice(&self.state);
        buf[32..].copy_from_slice(&tag.to_le_bytes());
        self.state = keccak256_bytes(&buf);
        let v = u64::from_le_bytes(self.state[..8].try_into().unwrap());
        (v as usize) % bound
    }
}

// ---------------------------------------------------------------------------
// 5. Public Input & Witness Types
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WithdrawPublicInputs {
    pub state_root: [u8; 32],
    pub nullifier: [u8; 32],
    pub recipient_binding: [u8; 32],
    pub amount_lamports: u64,
}

impl WithdrawPublicInputs {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(104);
        b.extend_from_slice(&self.state_root);
        b.extend_from_slice(&self.nullifier);
        b.extend_from_slice(&self.recipient_binding);
        b.extend_from_slice(&self.amount_lamports.to_le_bytes());
        b
    }
}

#[derive(Clone, Debug)]
pub struct WithdrawWitness {
    pub spend_secret: [u64; 4],
    pub blinding: [u64; 3],
    pub leaf_index: u64,
    pub siblings: [[u64; 4]; TREE_DEPTH],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchPublicInputs {
    pub input_state_root: [u8; 32],
    pub active_flags: [u8; MAX_BATCH_INPUTS],
    pub nullifiers: [[u8; 32]; MAX_BATCH_INPUTS],
    pub output_commitments: [[u8; 32]; MAX_BATCH_OUTPUTS],
    pub dummy_mask: [u8; MAX_BATCH_OUTPUTS],
}

impl BatchPublicInputs {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(32 + 2 + 64 + 128 + 4);
        b.extend_from_slice(&self.input_state_root);
        b.extend_from_slice(&self.active_flags);
        for n in &self.nullifiers {
            b.extend_from_slice(n);
        }
        for c in &self.output_commitments {
            b.extend_from_slice(c);
        }
        b.extend_from_slice(&self.dummy_mask);
        b
    }
}

#[derive(Clone, Debug)]
pub struct BatchInputWitness {
    pub spend_secret: [u64; 4],
    pub amount_lamports: u64,
    pub blinding: [u64; 3],
    pub leaf_index: u64,
    pub siblings: [[u64; 4]; TREE_DEPTH],
}

#[derive(Clone, Debug)]
pub struct BatchOutputWitness {
    pub note_pk: [u64; 4],
    pub amount_lamports: u64,
    pub blinding: [u64; 3],
}

#[derive(Clone, Debug)]
pub struct BatchWitness {
    pub inputs: [BatchInputWitness; MAX_BATCH_INPUTS],
    pub outputs: [BatchOutputWitness; MAX_BATCH_OUTPUTS],
}

// ---------------------------------------------------------------------------
// 6. Periodic Round Constant Evaluator & Constraint Evaluators
// ---------------------------------------------------------------------------

const P2_RC_NTT: [[u64; BLOCK_ROWS]; P2_WIDTH] = [
    [0x0dd7abcd594d16a3, 0x62ba7b59221c68d1, 0xb98b052b076bc1bd, 0x7ddb54b04c9de943, 0x03a46b3ac09abc25, 0x815a02b67ac65703, 0x63a2f4fc0762f1ca, 0xcb9fc14c7f8665fe, 0x6d136cfba2e576b9, 0xba67972977f1231a, 0x04f983ac929ef6cf, 0x1297e9ed282ee5b8, 0x586323de3d94aaab, 0x7d1a2066afe1fcc0, 0x03d54ec830eb0e87, 0x08d50a3812c9f778, 0x787c2bbdec23bae9, 0xa0bbcfcc1c27ea81, 0xd78d8ad6cbcd1b26, 0xb8ab64cd15bf1808, 0x255c999bbc5489c8, 0xa77d382889309e62, 0xf69403d37bec7ed4, 0xf80f1605342b9fa2, 0xa466b7fefab29ece, 0x1ec8fa75c36d5b66, 0x567820c2131b31cb, 0xa4d777b66dd10699, 0xff0b9d6495579ab9, 0x9add9dc882188cea, 0x0789c662b60e8440, 0xcc4af0f0b115f009],
    [0x5cd224d78c292564, 0x714c509e7c6d2471, 0x4c91bc7cde3b84bb, 0x627fc729335715b1, 0xf7b128baa59814b2, 0x94a4ae33bcb1aa79, 0xe2bb4080b798e0b2, 0x375d50e171fdf2b7, 0x3b390fee1f47578a, 0xb50a9efc55376660, 0x9cac43c701c79ce1, 0xd8d7b719d60abc0c, 0x8b661ecae5a92a85, 0xdcfdc31d9b62677d, 0x038d3423f66af8f1, 0x7a5d269f107f8a0a, 0xe03c4acc0fcc5718, 0x11916232f026fb6f, 0x6342bae3c8b086c8, 0xa8fe107ab9a92812, 0x579a661150bc8b45, 0x54a9fd1c4b938563, 0xaae39dafbb25e3f2, 0x12fcf463520c0e35, 0xef42f0b443e7cab7, 0xddc2455884ce0cf1, 0x15abe5ebf89ace9f, 0x9f16c6242e569809, 0x326bba5acf2ba1b4, 0xd77b11ef38770743, 0x7acae39dc82d9050, 0xa5ce82399a42fc4d],
    [0x92e8d5d214b551eb, 0x3cdcc9ab7c97575e, 0xcad2caab6afe6422, 0x730f1982d9b2e25d, 0x5549ac197559e909, 0xbf6f91f85ef896b6, 0xd27553ac1606b0cb, 0x76cf960bfce80eb1, 0xd7d996b6a8d34798, 0xb603340d479560cc, 0xa00660a4c084d63b, 0x9051eb9dbfc10b8e, 0xd61db99634df15e6, 0xeecf43e80b7a37e7, 0x82e22681f3fce05b, 0xda8dfb82591a173c, 0x5db256de54eba31e, 0x1af8ca765a67913e, 0x6b2ad866eff4d221, 0x689198d4db75e31c, 0x197b4175650a5103, 0xb34ee44bd16580fd, 0x1ddc56c09a6e8d45, 0x961fa88117a7b4b9, 0x7d90fa43a4849f7e, 0xb9a47dc9d0202ae7, 0x4e05776558a23bae, 0xc8c79f3a7b32b675, 0x0cb0294d270fce03, 0xfc1bdb238414e094, 0xcce7b47870fbd9f1, 0xb91b7f8b841d96cb],
    [0x36d5c37010446ff3, 0x421db9f84c03e465, 0x39c75b3f264c4163, 0x87626f4cbe426919, 0x5e979ca4fecb1f22, 0xedfabba36a579c48, 0xb2d670d6f4a1919b, 0xfc34bdba78a0ee12, 0xfe37d9c5fc36178e, 0x9fe793f96126c8d5, 0x48cf11e6731b7c5c, 0x832b3750c2a7467b, 0x0a60e38b46f69317, 0xb0715c1916ce99c2, 0xdae499c7862c0ec8, 0xeba76bcd8e49e928, 0x4b7bb63ecb501b62, 0x043128b2f7e7b6cd, 0xd2a7ac78f33bd87b, 0x56201ade6fc94e34, 0x8344c287750e6c43, 0x632959ae3d20df4e, 0x5783083114454477, 0xbbf6552e16d92d24, 0x9a1d06f22d264677, 0x3182da3ffa940862, 0xc0a8507ed569c216, 0x863ab22660cff0a7, 0x3172d7ff1f96d1ab, 0xa30f1ca5145aa7a8, 0x84aa8c1c3d1855f6, 0x34741912c3efe796],
    [0x155f1404a10c8573, 0x1245fd6a065416c6, 0x68eb2f89d359c3bd, 0x7d3051aad117d33f, 0x5380be45687db91c, 0xe337855a96401c0e, 0x0426f1ff980de059, 0xbd989783edc49cc7, 0x138b2b72354d56ad, 0x986b1cb2ad51a969, 0xa8f8bae01c6a5bd1, 0x41aaf2d8dd486ffc, 0xa35aff5f27e720fe, 0xff254e125682cb1c, 0xec377b712b64bab8, 0xe7c072f7d4ea4643, 0xd848e8e100cbfec8, 0xaae79529e78dc04d, 0xb417c802ccef7ff1, 0xd16e7b8d95d50b04, 0xcf3045ba8705fb1c, 0x04ddb579b0c9b8b0, 0xaeb21bb00141529a, 0x01c181fb03bd026d, 0x503464a653f6f272, 0xa39c6f2b2624f24f, 0x83ab0141fc2fb071, 0x9d9ab4cfbd3798f3, 0xd2983b47d46dcead, 0x844fe9f9efa3446b, 0xd608ca4b19c5f0c8, 0x291228b6b8be035d],
    [0x0498e8bc359be684, 0x9b87fcd77c651164, 0xf22d89e5b3340de3, 0x0e61db9e42d1e305, 0x44bb8ab1559ba283, 0x0d18cd29f6ca136a, 0xf8ec6703b20d54dc, 0xb83e2aad866d974f, 0x6eef8a403f825f2d, 0x3fe0cbf4471579ee, 0xfe3f9ddd76b6457a, 0xac3adee3157182ac, 0x87e8d99e5186eea5, 0x352068af407f11de, 0xbe9c54e64aa6b802, 0xaed373d07bed9e50, 0x6cee8c0fa2af197c, 0x93e4d31902da3487, 0x6b68bffc1b606c08, 0xa8fcba7243386852, 0x5ec5320d444f69b0, 0x0028985621017561, 0x76d59af15ad93b81, 0xd2ba6874ddceae3a, 0xc5997cba9d6bc45d, 0xc30bdcab83b6e2d7, 0xcb1fcc97f2893778, 0xa0c5b3c8f360da6f, 0xe20810468fb09516, 0x279b258dc3e70cc1, 0xad5ec6493458f00d, 0xac63944e50768880],
    [0xca0b97293286a62f, 0x3de247c11e4a2dd7, 0x1b66cf7521ca15e3, 0x9cbba68f81a329b9, 0xa4c6bc470a8fc387, 0x4e2f9c37454585fb, 0xfff6e848c7526f7b, 0x311e2f6e3a063cf7, 0x8f900cb13268fa35, 0x65a7311e8e5ac033, 0xbedd3ae1b7b1f939, 0x4f83408fe0216f65, 0xb86052cd426edd52, 0xb5747c88e3985597, 0xaf25aadc2742ccf1, 0xc61f7f74c4e68bec, 0x751bcd205ac80f06, 0x882e28b5c7378a87, 0xfb58ae49f85dcd41, 0xc84d12a8365ebad7, 0xb4ed32da43c6e124, 0x65238369a3d8d5fb, 0x7ce0fa3e014cfb31, 0x753e0299f9ca967d, 0x8e309e0fdfc568f7, 0x1a77eeb92f6414f8, 0x17b91c7352ac5163, 0xc58a68db9bca99f7, 0x2e7a71a9ccd02b81, 0xd9e7df66b0b4f841, 0x8824287dae391eb9, 0x1fa86bf7245fb563],
    [0x82f4f7adda7bf931, 0x20e31a008dc8515e, 0xf048861582d089cb, 0xb4877da56886488e, 0x564a68ef5f12a428, 0xcf942fa00a8fd76a, 0x33b6409fc839e5ef, 0x7cc065b28284e0f4, 0x223e1595f9d8ffae, 0x5ba89cb8b16edf83, 0xe0515fc7ff27d449, 0x2d893864e81bd6d9, 0xc63216189ff7fbbe, 0xd6b863f6178864e0, 0x35cf3f70cf65e6b1, 0x48797fee12c6272c, 0x3e01fb48e6887274, 0x0fbb2430d6c0eb6d, 0x8406dc4cd1261b25, 0xd96cd731459c19c5, 0x353439a55bc695a6, 0x7c8a8a477caa8e94, 0xec09d13840bede6f, 0x9dee7df0833d71f7, 0xf901418ad08f9dab, 0x8a7de2a93890be88, 0xe00e216b313a4f43, 0x9a3b38cd32686c8f, 0x31db1308bd178e35, 0x0a738b9ef69bc224, 0x4eec81ff4c6a2976, 0x4da03b19d4b53e7f],
    [0x81dcea68bf053828, 0x0569408a06606c50, 0xdce3a87df77ec988, 0x5f5ea2b24ea4c1ef, 0x6d935714084fc60f, 0xbd109a0279974026, 0x58672c70bc51ed42, 0x87489dd6661733ec, 0x5db34d94848a98c1, 0xcfe0022a01de9c2c, 0x9cf5a37088b5054f, 0x02681428065ede62, 0xa4f7addd32f51f9b, 0xbaf9a1c968732aee, 0x5b576e47f6a72656, 0x33a443aad92bfc3f, 0x39101f8229e74147, 0xec24bc41e17ba1ac, 0x02f7fc6afd8fe08d, 0x2f5e3531e5d2cfe1, 0xe445184b2ca7c4ee, 0x1e9db82e25034270, 0xfa550e2a635311ab, 0x437a8d5a36755f4f, 0x963f97412950b1b6, 0xb5be2545dc0cde3a, 0xd85e2515700ae327, 0xab2973be4787ea88, 0xefd726117c9f80b6, 0x82979bdf954b1ac3, 0x4b7027d611e8ed11, 0xae93087d57da0371],
    [0x148ee3532bfeb2ce, 0x9fd016f6656c04b5, 0x8bb48730503b10f3, 0x5066fd2b6b639981, 0xb1a107b5e4d3cf40, 0x01a2f3da7de98123, 0x8d6172f797ceb81a, 0x88ff541d3f0c6b12, 0x2ffae4bf640a57af, 0xa1e47c1248f499f2, 0x15aa5f370a85d533, 0x25ad987da17cd362, 0xa72dc5bc4a695f55, 0x723df6e891d32e38, 0x9f7c9e0cd1465df4, 0xd72f088f93c53947, 0x2e639be62ad56315, 0x9eba76ea28b7355b, 0x0e76ace5f019a556, 0xdf02593299b39060, 0xb992fec897f60643, 0x9a6d92ac2bac9316, 0x21a879e77db2cd08, 0xbde81dd23b12a9e4, 0x0e5f618fc2a0a90b, 0x6be0713967f693c9, 0x3973e881fd05a87b, 0x058a0671dab0525b, 0x8a6682fc6aef2080, 0x57b9b4df30bd63ac, 0xdacd26488b3a014f, 0xc3fd5beb9aca772d],
    [0xd87ae12d1165d6ec, 0xbb12ad222904e7dd, 0x7ce8f5f68e448d0a, 0x8128f6dcb97f2b58, 0x85e1be191cc41860, 0x04bd2c2150463c85, 0x165a06332350c643, 0x91584b3eb27ebd80, 0x1e811009cb2e7174, 0x6b8d5e2d3f3a82c4, 0xb9e393219ea96b8c, 0x239f1e3331f06d8c, 0x53ca36d2330739a5, 0xaf4a16deeca38723, 0x234d0be22e27315a, 0x97e6a528586db485, 0xbe8bce6b5213ad7f, 0x23f5c709822cd613, 0xac0e00dc26f9d2fe, 0xb73273982a18ed2f, 0x981c685945d6aa4f, 0xc434b1c83c0acaea, 0x84acc5e235adf061, 0x614311fae240f0a7, 0x0b7d8e7df087f746, 0x0595efa2a9217bcc, 0xffbad1b35ea8b4eb, 0xddd44f5f747583ee, 0xd917bbefa9cb075a, 0x91dbdd1e8904f1ae, 0xd05e38455256a22d, 0x158220e523a93d60],
    [0x3cd95c66df2fb7bc, 0x2b4d234df54deb95, 0x9232ff4eba4bc31f, 0x78ef0ad936d4542b, 0x97384f8fda0cee1a, 0xb9173f8ed47310cc, 0x7583e2b20ca96855, 0xd18798dd8924bc4e, 0x424422ac5099bb8c, 0xc4545b85d5ad9fc2, 0xabe9be3f66e8d84b, 0xa99e8689096587c6, 0x91d3b7ca31ff97c7, 0x9c5c5a294477c9b5, 0x3e50411adcda8b81, 0x0405a02a05d2bbf1, 0xd3b2b4c190403ac2, 0x0d07c438621e6d7c, 0x2193161e48b49d6b, 0xcc8d089bd3d0733a, 0x96a828716a5c29ca, 0xa30a1fb6c6a09241, 0x3fc43897b8654752, 0xc31b22020e0feeee, 0x4b732a203a52150a, 0xc0489a9f63e82e81, 0x06282382443dc510, 0x7c4146e997f685f5, 0x43e13cb94a992867, 0xf458931c149f6f96, 0x5ab699a9f05b2f1c, 0x72f7f7028c7f1cee],
];

#[inline(never)]
fn eval_periodic_rcs(n: usize, x: Fp2) -> [Fp2; P2_WIDTH] {
    let m = (n / BLOCK_ROWS) as u64;
    let y = x.pow(m);
    let mut out = [Fp2::ZERO; P2_WIDTH];
    for col in 0..P2_WIDTH {
        out[col] = eval_fp_poly_at_fp2(&P2_RC_NTT[col], y);
    }
    out
}

/// Shared single-inversion batch helper for quotient polynomial evaluation.
/// Replaces O(48..161) independent Fp2::inv calls with a single Montgomery batch inversion.
#[inline(never)]
fn batch_invert_quotient_denoms(
    z_h: &[Fp2],
    z_init: &[Fp2],
    z_full: &[Fp2],
    z_partial: &[Fp2],
    pt_rows: &[usize],
    xs: &[Fp2],
    w_n: u64,
) -> Vec<Fp2> {
    let k = xs.len();
    let total = (4 + pt_rows.len()) * k;
    let mut all = Vec::with_capacity(total);
    all.extend_from_slice(z_h);
    all.extend_from_slice(z_init);
    all.extend_from_slice(z_full);
    all.extend_from_slice(z_partial);
    let w_32 = fp_pow(w_n, 32);
    let mut prev_row = usize::MAX;
    let mut prev_w = 1u64;
    for &row in pt_rows {
        let w = if row == 0 {
            1u64
        } else if prev_row != usize::MAX && row == prev_row + 1 {
            fp_mul(prev_w, w_n)
        } else if prev_row != usize::MAX && row == prev_row + 32 {
            fp_mul(prev_w, w_32)
        } else {
            fp_pow(w_n, row as u64)
        };
        prev_row = row;
        prev_w = w;
        let w_row = Fp2::from_fp(w);
        for &x in xs {
            all.push(x.sub(w_row));
        }
    }
    batch_inv_fp2_in_place(&mut all);
    all
}

/// Evaluates all Withdraw AIR quotient terms across a slice of domain points `xs` cleanly,
/// using a single shared Montgomery batch inversion across all denominators.
#[inline(always)]
fn fp2_add_ni(a: Fp2, b: Fp2) -> Fp2 {
    a.add(b)
}

#[inline(always)]
fn fp2_sub_ni(a: Fp2, b: Fp2) -> Fp2 {
    a.sub(b)
}

#[inline(always)]
fn fp2_from_fp_ni(x: u64) -> Fp2 {
    Fp2::from_fp(x)
}

#[inline(always)]
fn push_alpha(acc: &mut Fp2, alphas: &[Fp2], a_idx: &mut usize, val: Fp2) {
    *acc = acc.add(alphas[*a_idx].mul(val));
    *a_idx += 1;
}

#[inline(always)]
fn push_diff(acc: &mut Fp2, alphas: &[Fp2], a_idx: &mut usize, a: Fp2, b: Fp2) {
    push_alpha(acc, alphas, a_idx, a.sub(b));
}

#[inline(always)]
fn push_zero_slice(acc: &mut Fp2, alphas: &[Fp2], a_idx: &mut usize, s: &[Fp2]) {
    for &v in s {
        push_alpha(acc, alphas, a_idx, v);
    }
}

#[inline(always)]
fn push_diff_slice(acc: &mut Fp2, alphas: &[Fp2], a_idx: &mut usize, a: &[Fp2], b: &[Fp2]) {
    for i in 0..a.len() {
        push_diff(acc, alphas, a_idx, a[i], b[i]);
    }
}

#[inline(always)]
fn push_bool_check(acc: &mut Fp2, alphas: &[Fp2], a_idx: &mut usize, bit: Fp2) {
    push_alpha(acc, alphas, a_idx, bit.mul(Fp2::ONE.sub(bit)));
}

#[inline(always)]
fn acc_mul_inv(acc_q: &mut Fp2, g: Fp2, inv: Fp2) {
    *acc_q = acc_q.add(g.mul(inv));
}

#[inline(never)]
fn init_quotient_denoms(
    xs: &[Fp2],
    n: usize,
) -> (Vec<Fp2>, Vec<Fp2>, Vec<Fp2>, Vec<Fp2>, Vec<Fp2>) {
    let k = xs.len();
    let w_32 = root_of_unity(BLOCK_ROWS);
    let m_per = (n / BLOCK_ROWS) as u64;
    let mut w32_pows = [0u64; BLOCK_ROWS];
    let mut wp = 1u64;
    for r in 0..BLOCK_ROWS {
        w32_pows[r] = wp;
        wp = fp_mul(wp, w_32);
    }
    let mut z_h = Vec::with_capacity(k);
    let mut z_init = Vec::with_capacity(k);
    let mut z_full = Vec::with_capacity(k);
    let mut z_partial = Vec::with_capacity(k);
    let mut u_m_31 = Vec::with_capacity(k);
    for &x in xs {
        let u = x.pow(m_per);
        z_h.push(x.pow(n as u64).sub(Fp2::ONE));
        z_init.push(u.sub(Fp2::from_fp(w32_pows[0])));
        let mut zf = Fp2::ONE;
        for &r in &[1usize, 2, 3, 4, 27, 28, 29, 30] {
            zf = zf.mul(u.sub(Fp2::from_fp(w32_pows[r])));
        }
        z_full.push(zf);
        let mut zp = Fp2::ONE;
        for r in 5..=26 {
            zp = zp.mul(u.sub(Fp2::from_fp(w32_pows[r])));
        }
        z_partial.push(zp);
        u_m_31.push(u.sub(Fp2::from_fp(w32_pows[31])));
    }
    (z_h, z_init, z_full, z_partial, u_m_31)
}

#[inline(never)]
fn eval_air_poseidon2_constraints(
    cur: &[Fp2],
    nxt: &[Fp2],
    rcs: &[Fp2; P2_WIDTH],
    alphas: &[Fp2],
    a_idx: &mut usize,
    acc_q: &mut Fp2,
    inv_init: Fp2,
    inv_full: Fp2,
    inv_partial: Fp2,
) {
    let mut me_st: [Fp2; P2_WIDTH] = cur[0..P2_WIDTH].try_into().unwrap();
    apply_external_mds_fp2(&mut me_st);
    let mut g_init = Fp2::ZERO;
    push_diff_slice(&mut g_init, alphas, a_idx, &nxt[0..P2_WIDTH], &me_st);
    acc_mul_inv(acc_q, g_init, inv_init);

    let mut full_st = [Fp2::ZERO; P2_WIDTH];
    for j in 0..P2_WIDTH {
        full_st[j] = fp2_add_ni(cur[j], rcs[j]).pow7();
    }
    apply_external_mds_fp2(&mut full_st);
    let mut g_full = Fp2::ZERO;
    push_diff_slice(&mut g_full, alphas, a_idx, &nxt[0..P2_WIDTH], &full_st);
    acc_mul_inv(acc_q, g_full, inv_full);

    let mut part_st: [Fp2; P2_WIDTH] = cur[0..P2_WIDTH].try_into().unwrap();
    part_st[0] = fp2_add_ni(cur[0], rcs[0]).pow7();
    apply_internal_mds_fp2(&mut part_st);
    let mut g_part = Fp2::ZERO;
    push_diff_slice(&mut g_part, alphas, a_idx, &nxt[0..P2_WIDTH], &part_st);
    acc_mul_inv(acc_q, g_part, inv_partial);
}

#[inline(never)]
fn eval_air_merkle_steps(
    cur: &[Fp2],
    nxt: &[Fp2],
    pt_invs: &[Fp2],
    p_cursor: &mut usize,
    k: usize,
    i: usize,
    hold_col20: bool,
    alphas: &[Fp2],
    a_idx: &mut usize,
    acc_q: &mut Fp2,
) {
    let dom_merkle = fp2_from_fp_ni(DOMAIN_MERKLE);
    let omb = fp2_sub_ni(Fp2::ONE, cur[21]);
    let mut d_ms = [Fp2::ZERO; 12];
    for j in 0..4 {
        let left = fp2_add_ni(omb.mul(cur[12 + j]), cur[21].mul(cur[16 + j]));
        let right = fp2_add_ni(cur[21].mul(cur[12 + j]), omb.mul(cur[16 + j]));
        d_ms[2 * j] = cur[j].sub(left);
        d_ms[2 * j + 1] = cur[4 + j].sub(right);
    }
    d_ms[8] = cur[8].sub(dom_merkle);
    d_ms[9] = cur[9];
    d_ms[10] = cur[10];
    d_ms[11] = cur[11];

    let mut d_me = [Fp2::ZERO; 7];
    for j in 0..4 {
        d_me[j] = nxt[12 + j].sub(cur[0 + j]);
    }
    let next_acc = fp2_add_ni(cur[22], cur[21].mul(cur[23]));
    d_me[4] = nxt[22].sub(next_acc);
    d_me[5] = nxt[23].sub(cur[23].mul_fp_small(2));
    d_me[6] = nxt[20].sub(cur[20]);

    for d in 0..TREE_DEPTH {
        let inv_ms = pt_invs[*p_cursor * k + i];
        *p_cursor += 1;
        let mut g_ms = Fp2::ZERO;
        for &val in &d_ms {
            push_alpha(&mut g_ms, alphas, a_idx, val);
        }
        acc_mul_inv(acc_q, g_ms, inv_ms);
        if d + 1 < TREE_DEPTH {
            let inv_e = pt_invs[*p_cursor * k + i];
            *p_cursor += 1;
            let mut g_me = Fp2::ZERO;
            for j in 0..4 {
                push_alpha(&mut g_me, alphas, a_idx, d_me[j]);
            }
            if hold_col20 {
                push_alpha(&mut g_me, alphas, a_idx, d_me[6]);
            }
            push_alpha(&mut g_me, alphas, a_idx, d_me[4]);
            push_alpha(&mut g_me, alphas, a_idx, d_me[5]);
            acc_mul_inv(acc_q, g_me, inv_e);
        }
    }
}

#[inline(never)]
fn eval_withdraw_quotient_batch(
    xs: &[Fp2],
    curs: &[&[Fp2]],
    nxts: &[&[Fp2]],
    pub_in: &WithdrawPublicInputs,
    alphas: &[Fp2],
) -> Vec<Fp2> {
    let k = xs.len();
    let w_n = root_of_unity(WITHDRAW_N);
    let w_last = fp_pow(w_n, (WITHDRAW_N - 1) as u64);
    let (z_h_vec, z_init_vec, z_full_vec, z_partial_vec, u_m_31_vec) =
        init_quotient_denoms(xs, WITHDRAW_N);

    let mut pt_rows: Vec<usize> = Vec::with_capacity(5 + 2 * TREE_DEPTH);
    pt_rows.extend_from_slice(&[0, 31, 63, 95, 735]);
    for d in 0..TREE_DEPTH {
        pt_rows.push(96 + 32 * d);
        if d + 1 < TREE_DEPTH {
            pt_rows.push(96 + 32 * d + 31);
        }
    }
    let denoms_inv = batch_invert_quotient_denoms(
        &z_h_vec,
        &z_init_vec,
        &z_full_vec,
        &z_partial_vec,
        &pt_rows,
        xs,
        w_n,
    );
    let inv_z_h = &denoms_inv[0..k];
    let inv_z_init = &denoms_inv[k..2 * k];
    let inv_z_full = &denoms_inv[2 * k..3 * k];
    let inv_z_partial = &denoms_inv[3 * k..4 * k];
    let pt_invs = &denoms_inv[4 * k..];

    let pub_null = bytes32_to_felts(&pub_in.nullifier);
    let pub_root = bytes32_to_felts(&pub_in.state_root);
    let pub_amt = reduce_u64(pub_in.amount_lamports);

    let mut out = vec![Fp2::ZERO; k];
    for i in 0..k {
        let x = xs[i];
        let cur = curs[i];
        let nxt = nxts[i];
        let rcs = eval_periodic_rcs(WITHDRAW_N, x);

        let izh = inv_z_h[i];
        let inv_z_hold_intra = u_m_31_vec[i].mul(izh);
        let inv_z_all_but_last = fp2_sub_ni(x, fp2_from_fp_ni(w_last)).mul(izh);

        let mut acc_q = Fp2::ZERO;
        let mut a_idx = 0usize;

        // 1. bit*(1-bit) / Z_H
        let mut g_zh = Fp2::ZERO;
        push_bool_check(&mut g_zh, alphas, &mut a_idx, cur[21]);
        acc_mul_inv(&mut acc_q, g_zh, izh);

        // 2. Global trace constants: leaf_index(20), amount(24), blind(25..27)
        let mut g_abl = Fp2::ZERO;
        push_diff(&mut g_abl, alphas, &mut a_idx, nxt[20], cur[20]);
        push_diff_slice(&mut g_abl, alphas, &mut a_idx, &nxt[24..28], &cur[24..28]);
        acc_mul_inv(&mut acc_q, g_abl, inv_z_all_but_last);

        // 3. Intra-block holds (r % 32 in 0..30)
        let mut g_intra = Fp2::ZERO;
        push_diff_slice(&mut g_intra, alphas, &mut a_idx, &nxt[12..20], &cur[12..20]);
        push_diff_slice(&mut g_intra, alphas, &mut a_idx, &nxt[21..24], &cur[21..24]);
        acc_mul_inv(&mut acc_q, g_intra, inv_z_hold_intra);

        // 4-6. Poseidon2 constraints
        eval_air_poseidon2_constraints(
            cur,
            nxt,
            &rcs,
            alphas,
            &mut a_idx,
            &mut acc_q,
            inv_z_init[i],
            inv_z_full[i],
            inv_z_partial[i],
        );

        // 7. Row 0
        let inv0 = pt_invs[i];
        let mut g0 = Fp2::ZERO;
        for j in 0..4 {
            push_diff(&mut g0, alphas, &mut a_idx, cur[j], cur[12 + j]);
            push_alpha(&mut g0, alphas, &mut a_idx, cur[4 + j]);
        }
        push_diff(&mut g0, alphas, &mut a_idx, cur[8], fp2_from_fp_ni(DOMAIN_PK));
        push_zero_slice(&mut g0, alphas, &mut a_idx, &cur[9..12]);
        push_diff(&mut g0, alphas, &mut a_idx, cur[24], fp2_from_fp_ni(pub_amt));
        acc_mul_inv(&mut acc_q, g0, inv0);

        // 8. Row 31 -> 32
        let inv31 = pt_invs[k + i];
        let mut g31 = Fp2::ZERO;
        for j in 0..4 {
            push_diff(&mut g31, alphas, &mut a_idx, nxt[j], cur[j]);
            push_diff(&mut g31, alphas, &mut a_idx, nxt[12 + j], cur[12 + j]);
        }
        push_diff(&mut g31, alphas, &mut a_idx, nxt[4], cur[24]);
        push_diff_slice(&mut g31, alphas, &mut a_idx, &nxt[5..8], &cur[25..28]);
        push_diff(&mut g31, alphas, &mut a_idx, nxt[8], fp2_from_fp_ni(DOMAIN_UTXO));
        push_zero_slice(&mut g31, alphas, &mut a_idx, &nxt[9..12]);
        acc_mul_inv(&mut acc_q, g31, inv31);

        // 9. Row 63 -> 64
        let inv63 = pt_invs[2 * k + i];
        let mut g63 = Fp2::ZERO;
        for j in 0..4 {
            push_diff(&mut g63, alphas, &mut a_idx, nxt[16 + j], cur[j]);
            push_diff(&mut g63, alphas, &mut a_idx, nxt[12 + j], cur[12 + j]);
            push_diff(&mut g63, alphas, &mut a_idx, nxt[j], cur[12 + j]);
        }
        push_diff(&mut g63, alphas, &mut a_idx, nxt[4], cur[20]);
        push_zero_slice(&mut g63, alphas, &mut a_idx, &nxt[5..8]);
        push_diff(&mut g63, alphas, &mut a_idx, nxt[8], fp2_from_fp_ni(DOMAIN_NULL));
        push_zero_slice(&mut g63, alphas, &mut a_idx, &nxt[9..12]);
        acc_mul_inv(&mut acc_q, g63, inv63);

        // 10. Row 95 -> 96
        let inv95 = pt_invs[3 * k + i];
        let mut g95 = Fp2::ZERO;
        for j in 0..4 {
            push_diff(&mut g95, alphas, &mut a_idx, cur[j], fp2_from_fp_ni(pub_null[j]));
            push_diff(&mut g95, alphas, &mut a_idx, nxt[12 + j], cur[16 + j]);
        }
        push_alpha(&mut g95, alphas, &mut a_idx, nxt[22]);
        push_diff(&mut g95, alphas, &mut a_idx, nxt[23], Fp2::ONE);
        acc_mul_inv(&mut acc_q, g95, inv95);

        // 11. Merkle steps
        let mut p_cursor = 5usize;
        eval_air_merkle_steps(
            cur,
            nxt,
            &pt_invs,
            &mut p_cursor,
            k,
            i,
            false,
            alphas,
            &mut a_idx,
            &mut acc_q,
        );

        // 12. Row 735
        let inv_end = pt_invs[4 * k + i];
        let mut g_end = Fp2::ZERO;
        for j in 0..4 {
            push_diff(&mut g_end, alphas, &mut a_idx, cur[j], fp2_from_fp_ni(pub_root[j]));
        }
        let end_acc = fp2_add_ni(cur[22], cur[21].mul(cur[23]));
        push_diff(&mut g_end, alphas, &mut a_idx, end_acc, cur[20]);
        acc_mul_inv(&mut acc_q, g_end, inv_end);

        let _ = a_idx;
        out[i] = acc_q;
    }

    out
}

#[cfg(not(target_os = "solana"))]
fn generate_withdraw_trace(pub_in: &WithdrawPublicInputs, wit: &WithdrawWitness) -> Vec<Vec<u64>> {
    let mut cols = vec![vec![0u64; WITHDRAW_N]; WITHDRAW_COLS];
    let amount_felt = pub_in.amount_lamports % GOLDILOCKS_MOD;
    let blind = [
        wit.blinding[0] % GOLDILOCKS_MOD,
        wit.blinding[1] % GOLDILOCKS_MOD,
        wit.blinding[2] % GOLDILOCKS_MOD,
    ];
    let spend = [
        wit.spend_secret[0] % GOLDILOCKS_MOD,
        wit.spend_secret[1] % GOLDILOCKS_MOD,
        wit.spend_secret[2] % GOLDILOCKS_MOD,
        wit.spend_secret[3] % GOLDILOCKS_MOD,
    ];
    let leaf_idx = wit.leaf_index % GOLDILOCKS_MOD;

    for r in 0..WITHDRAW_N {
        cols[20][r] = leaf_idx;
        cols[24][r] = amount_felt;
        cols[25][r] = blind[0];
        cols[26][r] = blind[1];
        cols[27][r] = blind[2];
    }

    let fill_block = |cols: &mut Vec<Vec<u64>>, block_idx: usize, init_st: [u64; P2_WIDTH]| {
        let rows = poseidon2_trace_block(init_st);
        let base = block_idx * BLOCK_ROWS;
        for r in 0..BLOCK_ROWS {
            for j in 0..P2_WIDTH {
                cols[j][base + r] = rows[r][j];
            }
        }
        [rows[31][0], rows[31][1], rows[31][2], rows[31][3]]
    };

    let mut init0 = [0u64; P2_WIDTH];
    init0[0..4].copy_from_slice(&spend);
    init0[8] = DOMAIN_PK;
    for r in 0..BLOCK_ROWS {
        for j in 0..4 {
            cols[12 + j][r] = spend[j];
        }
    }
    let note_pk = fill_block(&mut cols, 0, init0);

    let mut init1 = [0u64; P2_WIDTH];
    init1[0..4].copy_from_slice(&note_pk);
    init1[4] = amount_felt;
    init1[5..8].copy_from_slice(&blind);
    init1[8] = DOMAIN_UTXO;
    for r in 32..64 {
        for j in 0..4 {
            cols[12 + j][r] = spend[j];
        }
    }
    let commitment = fill_block(&mut cols, 1, init1);

    let mut init2 = [0u64; P2_WIDTH];
    init2[0..4].copy_from_slice(&spend);
    init2[4] = leaf_idx;
    init2[8] = DOMAIN_NULL;
    for r in 64..96 {
        for j in 0..4 {
            cols[12 + j][r] = spend[j];
            cols[16 + j][r] = commitment[j];
        }
    }
    let _null = fill_block(&mut cols, 2, init2);

    let mut cur_node = commitment;
    let mut acc = 0u64;
    let mut pow2 = 1u64;
    for d in 0..TREE_DEPTH {
        let base = 96 + 32 * d;
        let b = (wit.leaf_index >> d) & 1;
        let sib = [
            wit.siblings[d][0] % GOLDILOCKS_MOD,
            wit.siblings[d][1] % GOLDILOCKS_MOD,
            wit.siblings[d][2] % GOLDILOCKS_MOD,
            wit.siblings[d][3] % GOLDILOCKS_MOD,
        ];
        for r in base..base + BLOCK_ROWS {
            for j in 0..4 {
                cols[12 + j][r] = cur_node[j];
                cols[16 + j][r] = sib[j];
            }
            cols[21][r] = b;
            cols[22][r] = acc;
            cols[23][r] = pow2;
        }
        let mut init_m = [0u64; P2_WIDTH];
        if b == 0 {
            init_m[0..4].copy_from_slice(&cur_node);
            init_m[4..8].copy_from_slice(&sib);
        } else {
            init_m[0..4].copy_from_slice(&sib);
            init_m[4..8].copy_from_slice(&cur_node);
        }
        init_m[8] = DOMAIN_MERKLE;
        cur_node = fill_block(&mut cols, 3 + d, init_m);
        acc = fp_add(acc, fp_mul(b, pow2));
        pow2 = fp_mul(pow2, 2);
    }

    for blk in 23..(WITHDRAW_N / BLOCK_ROWS) {
        let _ = fill_block(&mut cols, blk, [0u64; P2_WIDTH]);
    }

    cols
}

// ---------------------------------------------------------------------------
// 7. BatchTransition AIR (N = 2048, 46 columns)
// ---------------------------------------------------------------------------
// Columns:
// 0..11:  s[0..11]
// 12..15: cur[0..3]
// 16..19: reg[0..3]
// 20:     leaf_index (held intra-block across 32-row blocks + wired between blocks of each input slot)
// 21:     bit (Merkle bit)
// 22:     acc (Merkle acc)
// 23:     pow2 (Merkle pow2)
// 24..26: blind[0..2] (held intra-block + across input slots)
// 27..32: amt[0..5] (GLOBAL constant trace-wide: in0, in1, out0..3)
// 33..38: r_bit[0..5] (range check bits across rows 0..59)
// 39..44: r_acc[0..5] (range accumulators across rows 0..59)
// 45:     r_pow2 (range power of 2 across rows 0..59)

#[cfg(not(target_os = "solana"))]
fn generate_batch_trace(pub_in: &BatchPublicInputs, wit: &BatchWitness) -> Vec<Vec<u64>> {
    let mut cols = vec![vec![0u64; BATCH_N]; BATCH_COLS];

    let in0 = wit.inputs[0].amount_lamports % GOLDILOCKS_MOD;
    let in1 = wit.inputs[1].amount_lamports % GOLDILOCKS_MOD;
    let outs = [
        wit.outputs[0].amount_lamports % GOLDILOCKS_MOD,
        wit.outputs[1].amount_lamports % GOLDILOCKS_MOD,
        wit.outputs[2].amount_lamports % GOLDILOCKS_MOD,
        wit.outputs[3].amount_lamports % GOLDILOCKS_MOD,
    ];
    let amts = [in0, in1, outs[0], outs[1], outs[2], outs[3]];

    // Global constant amounts
    for r in 0..BATCH_N {
        for k in 0..6 {
            cols[27 + k][r] = amts[k];
        }
    }

    // Parallel 60-bit range checks across rows 0..60
    let mut r_acc = [0u64; 6];
    let mut r_pow2 = 1u64;
    let raw_amts = [
        wit.inputs[0].amount_lamports,
        wit.inputs[1].amount_lamports,
        wit.outputs[0].amount_lamports,
        wit.outputs[1].amount_lamports,
        wit.outputs[2].amount_lamports,
        wit.outputs[3].amount_lamports,
    ];
    for r in 0..RANGE_BITS {
        cols[45][r] = r_pow2;
        for k in 0..6 {
            let b = (raw_amts[k] >> r) & 1;
            cols[33 + k][r] = b;
            cols[39 + k][r] = r_acc[k];
            r_acc[k] = fp_add(r_acc[k], fp_mul(b, r_pow2));
        }
        r_pow2 = fp_mul(r_pow2, 2);
    }
    cols[45][RANGE_BITS] = r_pow2;
    for k in 0..6 {
        cols[39 + k][RANGE_BITS] = r_acc[k];
    }

    let fill_block = |cols: &mut Vec<Vec<u64>>, block_idx: usize, init_st: [u64; P2_WIDTH]| {
        let rows = poseidon2_trace_block(init_st);
        let base = block_idx * BLOCK_ROWS;
        for r in 0..BLOCK_ROWS {
            for j in 0..P2_WIDTH {
                cols[j][base + r] = rows[r][j];
            }
        }
        [rows[31][0], rows[31][1], rows[31][2], rows[31][3]]
    };

    // Input slots 0 & 1 (each 23 blocks = 736 rows)
    for slot in 0..MAX_BATCH_INPUTS {
        let base_blk = slot * 23;
        let base_row = base_blk * BLOCK_ROWS;
        let iw = &wit.inputs[slot];
        let blind = [
            iw.blinding[0] % GOLDILOCKS_MOD,
            iw.blinding[1] % GOLDILOCKS_MOD,
            iw.blinding[2] % GOLDILOCKS_MOD,
        ];
        let spend = [
            iw.spend_secret[0] % GOLDILOCKS_MOD,
            iw.spend_secret[1] % GOLDILOCKS_MOD,
            iw.spend_secret[2] % GOLDILOCKS_MOD,
            iw.spend_secret[3] % GOLDILOCKS_MOD,
        ];
        let leaf_idx = iw.leaf_index % GOLDILOCKS_MOD;

        for r in base_row..base_row + 23 * BLOCK_ROWS {
            cols[20][r] = leaf_idx;
            cols[24][r] = blind[0];
            cols[25][r] = blind[1];
            cols[26][r] = blind[2];
        }

        let mut init0 = [0u64; P2_WIDTH];
        init0[0..4].copy_from_slice(&spend);
        init0[8] = DOMAIN_PK;
        for r in base_row..base_row + BLOCK_ROWS {
            for j in 0..4 {
                cols[12 + j][r] = spend[j];
            }
        }
        let note_pk = fill_block(&mut cols, base_blk, init0);

        let mut init1 = [0u64; P2_WIDTH];
        init1[0..4].copy_from_slice(&note_pk);
        init1[4] = amts[slot];
        init1[5..8].copy_from_slice(&blind);
        init1[8] = DOMAIN_UTXO;
        for r in base_row + 32..base_row + 64 {
            for j in 0..4 {
                cols[12 + j][r] = spend[j];
            }
        }
        let commitment = fill_block(&mut cols, base_blk + 1, init1);

        let mut init2 = [0u64; P2_WIDTH];
        init2[0..4].copy_from_slice(&spend);
        init2[4] = leaf_idx;
        init2[8] = DOMAIN_NULL;
        for r in base_row + 64..base_row + 96 {
            for j in 0..4 {
                cols[12 + j][r] = spend[j];
                cols[16 + j][r] = commitment[j];
            }
        }
        let _null = fill_block(&mut cols, base_blk + 2, init2);

        let mut cur_node = commitment;
        let mut acc = 0u64;
        let mut pow2 = 1u64;
        for d in 0..TREE_DEPTH {
            let r_base = base_row + 96 + 32 * d;
            let b = (iw.leaf_index >> d) & 1;
            let sib = [
                iw.siblings[d][0] % GOLDILOCKS_MOD,
                iw.siblings[d][1] % GOLDILOCKS_MOD,
                iw.siblings[d][2] % GOLDILOCKS_MOD,
                iw.siblings[d][3] % GOLDILOCKS_MOD,
            ];
            for r in r_base..r_base + BLOCK_ROWS {
                for j in 0..4 {
                    cols[12 + j][r] = cur_node[j];
                    cols[16 + j][r] = sib[j];
                }
                cols[21][r] = b;
                cols[22][r] = acc;
                cols[23][r] = pow2;
            }
            let mut init_m = [0u64; P2_WIDTH];
            if b == 0 {
                init_m[0..4].copy_from_slice(&cur_node);
                init_m[4..8].copy_from_slice(&sib);
            } else {
                init_m[0..4].copy_from_slice(&sib);
                init_m[4..8].copy_from_slice(&cur_node);
            }
            init_m[8] = DOMAIN_MERKLE;
            cur_node = fill_block(&mut cols, base_blk + 3 + d, init_m);
            acc = fp_add(acc, fp_mul(b, pow2));
            pow2 = fp_mul(pow2, 2);
        }
    }

    // Outputs 0..3 (blocks 46..49, rows 1472..1599)
    for m in 0..MAX_BATCH_OUTPUTS {
        let blk = 46 + m;
        let base_row = blk * BLOCK_ROWS;
        let ow = &wit.outputs[m];
        let blind = [
            ow.blinding[0] % GOLDILOCKS_MOD,
            ow.blinding[1] % GOLDILOCKS_MOD,
            ow.blinding[2] % GOLDILOCKS_MOD,
        ];
        let pk = [
            ow.note_pk[0] % GOLDILOCKS_MOD,
            ow.note_pk[1] % GOLDILOCKS_MOD,
            ow.note_pk[2] % GOLDILOCKS_MOD,
            ow.note_pk[3] % GOLDILOCKS_MOD,
        ];
        for r in base_row..base_row + BLOCK_ROWS {
            for j in 0..4 {
                cols[12 + j][r] = pk[j];
            }
            cols[24][r] = blind[0];
            cols[25][r] = blind[1];
            cols[26][r] = blind[2];
        }
        let mut init_o = [0u64; P2_WIDTH];
        init_o[0..4].copy_from_slice(&pk);
        init_o[4] = amts[2 + m];
        init_o[5..8].copy_from_slice(&blind);
        init_o[8] = DOMAIN_UTXO;
        let _out_c = fill_block(&mut cols, blk, init_o);
    }

    for blk in 50..(BATCH_N / BLOCK_ROWS) {
        let _ = fill_block(&mut cols, blk, [0u64; P2_WIDTH]);
    }
    let _ = pub_in;

    cols
}

#[inline(never)]
fn eval_batch_quotient_batch(
    xs: &[Fp2],
    curs: &[&[Fp2]],
    nxts: &[&[Fp2]],
    pub_in: &BatchPublicInputs,
    alphas: &[Fp2],
) -> Vec<Fp2> {
    let k = xs.len();
    let w_n = root_of_unity(BATCH_N);
    let w_last = fp_pow(w_n, (BATCH_N - 1) as u64);
    let (z_h_vec, z_init_vec, z_full_vec, z_partial_vec, u_m_31_vec) =
        init_quotient_denoms(xs, BATCH_N);

    let mut pt_rows: Vec<usize> = Vec::with_capacity(RANGE_BITS + 1 + MAX_BATCH_INPUTS * (5 + 2 * TREE_DEPTH) + MAX_BATCH_OUTPUTS * 2);
    pt_rows.extend(0..=RANGE_BITS);
    let mut slot_pt_idx = Vec::with_capacity(MAX_BATCH_INPUTS);
    for slot in 0..MAX_BATCH_INPUTS {
        let base_row = slot * 23 * BLOCK_ROWS;
        let idx0 = pt_rows.len();
        pt_rows.push(base_row);
        pt_rows.push(base_row + 31);
        pt_rows.push(base_row + 63);
        pt_rows.push(base_row + 95);
        pt_rows.push(base_row + 735);
        for d in 0..TREE_DEPTH {
            pt_rows.push(base_row + 96 + 32 * d);
            if d + 1 < TREE_DEPTH {
                pt_rows.push(base_row + 96 + 32 * d + 31);
            }
        }
        slot_pt_idx.push(idx0);
    }
    let out_pt_idx = pt_rows.len();
    for m in 0..MAX_BATCH_OUTPUTS {
        let base = (46 + m) * BLOCK_ROWS;
        pt_rows.push(base);
        pt_rows.push(base + 31);
    }

    let denoms_inv = batch_invert_quotient_denoms(
        &z_h_vec,
        &z_init_vec,
        &z_full_vec,
        &z_partial_vec,
        &pt_rows,
        xs,
        w_n,
    );
    let inv_z_h = &denoms_inv[0..k];
    let inv_z_init = &denoms_inv[k..2 * k];
    let inv_z_full = &denoms_inv[2 * k..3 * k];
    let inv_z_partial = &denoms_inv[3 * k..4 * k];
    let pt_invs = &denoms_inv[4 * k..];

    let root_f = bytes32_to_felts(&pub_in.input_state_root);
    let null_f = [
        bytes32_to_felts(&pub_in.nullifiers[0]),
        bytes32_to_felts(&pub_in.nullifiers[1]),
    ];
    let out_f = [
        bytes32_to_felts(&pub_in.output_commitments[0]),
        bytes32_to_felts(&pub_in.output_commitments[1]),
        bytes32_to_felts(&pub_in.output_commitments[2]),
        bytes32_to_felts(&pub_in.output_commitments[3]),
    ];

    let mut out = vec![Fp2::ZERO; k];
    for i in 0..k {
        let x = xs[i];
        let cur = curs[i];
        let nxt = nxts[i];
        let rcs = eval_periodic_rcs(BATCH_N, x);

        let izh = inv_z_h[i];
        let inv_z_hold_intra = u_m_31_vec[i].mul(izh);
        let inv_z_all_but_last = fp2_sub_ni(x, fp2_from_fp_ni(w_last)).mul(izh);

        let mut acc_q = Fp2::ZERO;
        let mut a_idx = 0usize;

        // 1. Boolean checks: bit(21) and r_bit(33..38) across ALL rows
        let mut g_zh = Fp2::ZERO;
        push_bool_check(&mut g_zh, alphas, &mut a_idx, cur[21]);
        for rk in 0..6 {
            push_bool_check(&mut g_zh, alphas, &mut a_idx, cur[33 + rk]);
        }
        acc_mul_inv(&mut acc_q, g_zh, izh);

        // 2. Global trace-wide constants: amt[0..5] (cols 27..32)
        let mut g_abl = Fp2::ZERO;
        push_diff_slice(&mut g_abl, alphas, &mut a_idx, &nxt[27..33], &cur[27..33]);
        acc_mul_inv(&mut acc_q, g_abl, inv_z_all_but_last);

        // 3. Intra-block holds (r % 32 in 0..30)
        let mut g_intra = Fp2::ZERO;
        push_diff_slice(&mut g_intra, alphas, &mut a_idx, &nxt[12..27], &cur[12..27]);
        acc_mul_inv(&mut acc_q, g_intra, inv_z_hold_intra);

        // 4. Poseidon2 period-32
        eval_air_poseidon2_constraints(
            cur,
            nxt,
            &rcs,
            alphas,
            &mut a_idx,
            &mut acc_q,
            inv_z_init[i],
            inv_z_full[i],
            inv_z_partial[i],
        );

        // 5. Row 0: range init + value conservation + dummy zero checks + inactive input zero checks
        let inv0 = pt_invs[i];
        let mut g0 = Fp2::ZERO;
        push_diff(&mut g0, alphas, &mut a_idx, cur[45], Fp2::ONE);
        push_zero_slice(&mut g0, alphas, &mut a_idx, &cur[39..45]);
        let active0 = fp2_from_fp_ni(pub_in.active_flags[0] as u64);
        let active1 = fp2_from_fp_ni(pub_in.active_flags[1] as u64);
        let sum_in = fp2_add_ni(active0.mul(cur[27]), active1.mul(cur[28]));
        let sum_out = fp2_add_ni(
            fp2_add_ni(cur[29], cur[30]),
            fp2_add_ni(cur[31], cur[32]),
        );
        push_diff(&mut g0, alphas, &mut a_idx, sum_in, sum_out);
        push_alpha(&mut g0, alphas, &mut a_idx, fp2_sub_ni(Fp2::ONE, active0).mul(cur[27]));
        push_alpha(&mut g0, alphas, &mut a_idx, fp2_sub_ni(Fp2::ONE, active1).mul(cur[28]));
        for m in 0..MAX_BATCH_OUTPUTS {
            let dm = fp2_from_fp_ni(pub_in.dummy_mask[m] as u64);
            push_alpha(&mut g0, alphas, &mut a_idx, dm.mul(cur[29 + m]));
        }
        acc_mul_inv(&mut acc_q, g0, inv0);

        // 6. Range steps rows 0..59 and equality check at row 60
        let mut d_range = [Fp2::ZERO; 7];
        d_range[0] = nxt[45].sub(cur[45].mul_fp_small(2));
        for rk in 0..6 {
            let next_r = fp2_add_ni(cur[39 + rk], cur[33 + rk].mul(cur[45]));
            d_range[1 + rk] = nxt[39 + rk].sub(next_r);
        }
        for r in 0..RANGE_BITS {
            let inv_r = pt_invs[r * k + i];
            let mut gr = Fp2::ZERO;
            for &val in &d_range {
                push_alpha(&mut gr, alphas, &mut a_idx, val);
            }
            acc_mul_inv(&mut acc_q, gr, inv_r);
        }
        let inv60 = pt_invs[RANGE_BITS * k + i];
        let mut g60 = Fp2::ZERO;
        push_diff_slice(&mut g60, alphas, &mut a_idx, &cur[39..45], &cur[27..33]);
        acc_mul_inv(&mut acc_q, g60, inv60);

        // 7. Input slots 0 & 1
        let dom_pk = fp2_from_fp_ni(DOMAIN_PK);
        let dom_utxo = fp2_from_fp_ni(DOMAIN_UTXO);
        let dom_null = fp2_from_fp_ni(DOMAIN_NULL);
        for slot in 0..MAX_BATCH_INPUTS {
            let active = fp2_from_fp_ni(pub_in.active_flags[slot] as u64);
            let mut p_c = slot_pt_idx[slot];
            let inv_s0 = pt_invs[p_c * k + i];
            let inv_s31 = pt_invs[(p_c + 1) * k + i];
            let inv_s63 = pt_invs[(p_c + 2) * k + i];
            let inv_s95 = pt_invs[(p_c + 3) * k + i];
            let inv_s_end = pt_invs[(p_c + 4) * k + i];
            p_c += 5;

            let mut gs0 = Fp2::ZERO;
            for j in 0..4 {
                push_diff(&mut gs0, alphas, &mut a_idx, cur[j], cur[12 + j]);
                push_alpha(&mut gs0, alphas, &mut a_idx, cur[4 + j]);
            }
            push_diff(&mut gs0, alphas, &mut a_idx, cur[8], dom_pk);
            push_zero_slice(&mut gs0, alphas, &mut a_idx, &cur[9..12]);
            acc_mul_inv(&mut acc_q, gs0, inv_s0);

            let mut gs31 = Fp2::ZERO;
            for j in 0..4 {
                push_diff(&mut gs31, alphas, &mut a_idx, nxt[j], cur[j]);
                push_diff(&mut gs31, alphas, &mut a_idx, nxt[12 + j], cur[12 + j]);
            }
            push_diff(&mut gs31, alphas, &mut a_idx, nxt[4], cur[27 + slot]);
            for j in 0..3 {
                push_diff(&mut gs31, alphas, &mut a_idx, nxt[5 + j], cur[24 + j]);
                push_diff(&mut gs31, alphas, &mut a_idx, nxt[24 + j], cur[24 + j]);
            }
            push_diff(&mut gs31, alphas, &mut a_idx, nxt[20], cur[20]);
            push_diff(&mut gs31, alphas, &mut a_idx, nxt[8], dom_utxo);
            push_zero_slice(&mut gs31, alphas, &mut a_idx, &nxt[9..12]);
            acc_mul_inv(&mut acc_q, gs31, inv_s31);

            let mut gs63 = Fp2::ZERO;
            for j in 0..4 {
                push_diff(&mut gs63, alphas, &mut a_idx, nxt[16 + j], cur[j]);
                push_diff(&mut gs63, alphas, &mut a_idx, nxt[12 + j], cur[12 + j]);
                push_diff(&mut gs63, alphas, &mut a_idx, nxt[j], cur[12 + j]);
            }
            push_diff(&mut gs63, alphas, &mut a_idx, nxt[4], cur[20]);
            push_diff(&mut gs63, alphas, &mut a_idx, nxt[20], cur[20]);
            push_zero_slice(&mut gs63, alphas, &mut a_idx, &nxt[5..8]);
            push_diff(&mut gs63, alphas, &mut a_idx, nxt[8], dom_null);
            push_zero_slice(&mut gs63, alphas, &mut a_idx, &nxt[9..12]);
            acc_mul_inv(&mut acc_q, gs63, inv_s63);

            let mut gs95 = Fp2::ZERO;
            for j in 0..4 {
                let d = fp2_sub_ni(cur[j], fp2_from_fp_ni(null_f[slot][j]));
                push_alpha(&mut gs95, alphas, &mut a_idx, active.mul(d));
                push_diff(&mut gs95, alphas, &mut a_idx, nxt[12 + j], cur[16 + j]);
            }
            push_diff(&mut gs95, alphas, &mut a_idx, nxt[20], cur[20]);
            push_alpha(&mut gs95, alphas, &mut a_idx, nxt[22]);
            push_diff(&mut gs95, alphas, &mut a_idx, nxt[23], Fp2::ONE);
            acc_mul_inv(&mut acc_q, gs95, inv_s95);

            eval_air_merkle_steps(
                cur,
                nxt,
                &pt_invs,
                &mut p_c,
                k,
                i,
                true,
                alphas,
                &mut a_idx,
                &mut acc_q,
            );

            let mut g_end = Fp2::ZERO;
            for j in 0..4 {
                let d = fp2_sub_ni(cur[j], fp2_from_fp_ni(root_f[j]));
                push_alpha(&mut g_end, alphas, &mut a_idx, active.mul(d));
            }
            let end_acc = fp2_add_ni(cur[22], cur[21].mul(cur[23]));
            push_diff(&mut g_end, alphas, &mut a_idx, end_acc, cur[20]);
            acc_mul_inv(&mut acc_q, g_end, inv_s_end);
        }

        // 8. Output commitments m = 0..3
        for m in 0..MAX_BATCH_OUTPUTS {
            let inv_os = pt_invs[(out_pt_idx + 2 * m) * k + i];
            let inv_oe = pt_invs[(out_pt_idx + 2 * m + 1) * k + i];
            let mut gos = Fp2::ZERO;
            push_diff_slice(&mut gos, alphas, &mut a_idx, &cur[0..4], &cur[12..16]);
            push_diff(&mut gos, alphas, &mut a_idx, cur[4], cur[29 + m]);
            push_diff_slice(&mut gos, alphas, &mut a_idx, &cur[5..8], &cur[24..27]);
            push_diff(&mut gos, alphas, &mut a_idx, cur[8], dom_utxo);
            push_zero_slice(&mut gos, alphas, &mut a_idx, &cur[9..12]);
            acc_mul_inv(&mut acc_q, gos, inv_os);
            let mut goe = Fp2::ZERO;
            for j in 0..4 {
                push_diff(&mut goe, alphas, &mut a_idx, cur[j], fp2_from_fp_ni(out_f[m][j]));
            }
            acc_mul_inv(&mut acc_q, goe, inv_oe);
        }

        let _ = a_idx;
        out[i] = acc_q;
    }

    out
}

// ---------------------------------------------------------------------------
// 8. Shared DEEP-ALI + FRI Prover & Verifier + Proof Serialization
// ---------------------------------------------------------------------------

#[cfg(not(target_os = "solana"))]
#[derive(Clone, Debug)]
pub struct QueryOpening {
    pub q_idx: usize,
    pub trace_row: Vec<u64>,
    pub trace_branch: Vec<[u8; 32]>,
    pub comp_row: Vec<u64>,
    pub comp_branch: Vec<[u8; 32]>,
    pub fri_pairs: Vec<(Fp2, Fp2)>,
    pub fri_branches: Vec<Vec<[u8; 32]>>,
}

#[cfg(not(target_os = "solana"))]
#[derive(Clone, Debug)]
pub struct StarkProof {
    pub trace_root: [u8; 32],
    pub comp_root: [u8; 32],
    pub ood_cur: Vec<Fp2>,
    pub ood_nxt: Vec<Fp2>,
    pub ood_comp: Vec<Fp2>,
    pub fri_roots: Vec<[u8; 32]>,
    pub fri_remainder: Vec<Fp2>,
    pub pow_nonce: u64,
    pub queries: Vec<QueryOpening>,
}

#[cfg(not(target_os = "solana"))]
impl StarkProof {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(32_768);
        b.extend_from_slice(&self.trace_root);
        b.extend_from_slice(&self.comp_root);
        b.extend_from_slice(&(self.ood_cur.len() as u16).to_le_bytes());
        for &v in &self.ood_cur {
            b.extend_from_slice(&v.to_bytes());
        }
        for &v in &self.ood_nxt {
            b.extend_from_slice(&v.to_bytes());
        }
        for &v in &self.ood_comp {
            b.extend_from_slice(&v.to_bytes());
        }
        b.push(self.fri_roots.len() as u8);
        for r in &self.fri_roots {
            b.extend_from_slice(r);
        }
        b.extend_from_slice(&(self.fri_remainder.len() as u16).to_le_bytes());
        for &v in &self.fri_remainder {
            b.extend_from_slice(&v.to_bytes());
        }
        b.extend_from_slice(&self.pow_nonce.to_le_bytes());
        b.extend_from_slice(&(self.queries.len() as u16).to_le_bytes());
        for q in &self.queries {
            b.extend_from_slice(&(q.q_idx as u32).to_le_bytes());
            for &v in &q.trace_row {
                b.extend_from_slice(&v.to_le_bytes());
            }
            b.push(q.trace_branch.len() as u8);
            for h in &q.trace_branch {
                b.extend_from_slice(h);
            }
            for &v in &q.comp_row {
                b.extend_from_slice(&v.to_le_bytes());
            }
            b.push(q.comp_branch.len() as u8);
            for h in &q.comp_branch {
                b.extend_from_slice(h);
            }
            for (i, &(pa, pb)) in q.fri_pairs.iter().enumerate() {
                b.extend_from_slice(&pa.to_bytes());
                b.extend_from_slice(&pb.to_bytes());
                b.push(q.fri_branches[i].len() as u8);
                for h in &q.fri_branches[i] {
                    b.extend_from_slice(h);
                }
            }
        }
        b
    }
}

#[cfg(not(target_os = "solana"))]
impl StarkProof {

    pub fn from_bytes(bytes: &[u8], expected_cols: usize) -> Option<Self> {
        let mut pos = 0usize;
        let read_slice = |pos: &mut usize, len: usize| -> Option<&[u8]> {
            if *pos + len > bytes.len() {
                return None;
            }
            let s = &bytes[*pos..*pos + len];
            *pos += len;
            Some(s)
        };
        let trace_root: [u8; 32] = read_slice(&mut pos, 32)?.try_into().ok()?;
        let comp_root: [u8; 32] = read_slice(&mut pos, 32)?.try_into().ok()?;
        let ncols = u16::from_le_bytes(read_slice(&mut pos, 2)?.try_into().ok()?) as usize;
        if ncols != expected_cols {
            return None;
        }
        let mut ood_cur = Vec::with_capacity(ncols);
        for _ in 0..ncols {
            ood_cur.push(Fp2::from_bytes(read_slice(&mut pos, 16)?)?);
        }
        let mut ood_nxt = Vec::with_capacity(ncols);
        for _ in 0..ncols {
            ood_nxt.push(Fp2::from_bytes(read_slice(&mut pos, 16)?)?);
        }
        let mut ood_comp = Vec::with_capacity(NUM_COMP_CHUNKS);
        for _ in 0..NUM_COMP_CHUNKS {
            ood_comp.push(Fp2::from_bytes(read_slice(&mut pos, 16)?)?);
        }
        let num_layers = read_slice(&mut pos, 1)?[0] as usize;
        if num_layers == 0 || num_layers > 16 {
            return None;
        }
        let mut fri_roots: Vec<[u8; 32]> = Vec::with_capacity(num_layers);
        for _ in 0..num_layers {
            fri_roots.push(read_slice(&mut pos, 32)?.try_into().ok()?);
        }
        let rem_len = u16::from_le_bytes(read_slice(&mut pos, 2)?.try_into().ok()?) as usize;
        if rem_len != FRI_REMAINDER_LEN {
            return None;
        }
        let mut fri_remainder = Vec::with_capacity(rem_len);
        for _ in 0..rem_len {
            fri_remainder.push(Fp2::from_bytes(read_slice(&mut pos, 16)?)?);
        }
        let pow_nonce = u64::from_le_bytes(read_slice(&mut pos, 8)?.try_into().ok()?);
        let n_queries = u16::from_le_bytes(read_slice(&mut pos, 2)?.try_into().ok()?) as usize;
        if n_queries != NUM_QUERIES {
            return None;
        }
        let mut queries = Vec::with_capacity(n_queries);
        for _ in 0..n_queries {
            let q_idx = u32::from_le_bytes(read_slice(&mut pos, 4)?.try_into().ok()?) as usize;
            let mut trace_row = Vec::with_capacity(ncols);
            for _ in 0..ncols {
                let v = u64::from_le_bytes(read_slice(&mut pos, 8)?.try_into().ok()?);
                if v >= GOLDILOCKS_MOD {
                    return None;
                }
                trace_row.push(v);
            }
            let tb_len = read_slice(&mut pos, 1)?[0] as usize;
            let mut trace_branch = Vec::with_capacity(tb_len);
            for _ in 0..tb_len {
                trace_branch.push(read_slice(&mut pos, 32)?.try_into().ok()?);
            }
            let mut comp_row = Vec::with_capacity(NUM_COMP_CHUNKS * 2);
            for _ in 0..(NUM_COMP_CHUNKS * 2) {
                let v = u64::from_le_bytes(read_slice(&mut pos, 8)?.try_into().ok()?);
                if v >= GOLDILOCKS_MOD {
                    return None;
                }
                comp_row.push(v);
            }
            let cb_len = read_slice(&mut pos, 1)?[0] as usize;
            let mut comp_branch = Vec::with_capacity(cb_len);
            for _ in 0..cb_len {
                comp_branch.push(read_slice(&mut pos, 32)?.try_into().ok()?);
            }
            let mut fri_pairs = Vec::with_capacity(num_layers);
            let mut fri_branches = Vec::with_capacity(num_layers);
            for _ in 0..num_layers {
                let pa = Fp2::from_bytes(read_slice(&mut pos, 16)?)?;
                let pb = Fp2::from_bytes(read_slice(&mut pos, 16)?)?;
                let fb_len = read_slice(&mut pos, 1)?[0] as usize;
                let mut fb = Vec::with_capacity(fb_len);
                for _ in 0..fb_len {
                    fb.push(read_slice(&mut pos, 32)?.try_into().ok()?);
                }
                fri_pairs.push((pa, pb));
                fri_branches.push(fb);
            }
            queries.push(QueryOpening {
                q_idx,
                trace_row,
                trace_branch,
                comp_row,
                comp_branch,
                fri_pairs,
                fri_branches,
            });
        }
        if pos != bytes.len() {
            return None;
        }
        Some(Self {
            trace_root,
            comp_root,
            ood_cur,
            ood_nxt,
            ood_comp,
            fri_roots,
            fri_remainder,
            pow_nonce,
            queries,
        })
    }
}

#[cfg(not(target_os = "solana"))]
fn build_blinded_trace_lde(
    cols: Vec<Vec<u64>>,
    n: usize,
    lde_size: usize,
    blind_seed: &[u8; 32],
) -> (Vec<Vec<u64>>, Vec<Vec<u64>>, KeccakMerkleTree) {
    let ncols = cols.len();
    let mut trace_coeffs = Vec::with_capacity(ncols);
    let mut trace_lde = Vec::with_capacity(ncols);

    for (c_idx, mut col) in cols.into_iter().enumerate() {
        ntt_fp(&mut col, true);
        // Add random polynomial blinding r(X) * (X^N - 1) so opened points reveal 0 info
        let mut poly = vec![0u64; n + BLIND_COEFFS];
        poly[..n].copy_from_slice(&col);
        for b in 0..BLIND_COEFFS {
            let mut msg = [0u8; 40];
            msg[..32].copy_from_slice(blind_seed);
            msg[32..36].copy_from_slice(&(c_idx as u32).to_le_bytes());
            msg[36..40].copy_from_slice(&(b as u32).to_le_bytes());
            let h = keccak256_bytes(&msg);
            let r = u64::from_le_bytes(h[..8].try_into().unwrap()) % GOLDILOCKS_MOD;
            poly[b] = fp_sub(poly[b], r);
            poly[n + b] = fp_add(poly[n + b], r);
        }
        let lde = eval_poly_fp_on_coset(&poly, lde_size);
        trace_coeffs.push(poly);
        trace_lde.push(lde);
    }

    let mut leaves = Vec::with_capacity(lde_size);
    for i in 0..lde_size {
        let mut row = Vec::with_capacity(ncols);
        for c in 0..ncols {
            row.push(trace_lde[c][i]);
        }
        leaves.push(hash_fp_row(&row));
    }
    let tree = KeccakMerkleTree::build(leaves);
    (trace_coeffs, trace_lde, tree)
}

#[cfg(not(target_os = "solana"))]
fn prove_core<F>(
    n: usize,
    num_alphas: usize,
    domain_tag: &[u8],
    pub_bytes: &[u8],
    cols: Vec<Vec<u64>>,
    blind_seed: &[u8; 32],
    eval_q_batch: F,
) -> StarkProof
where
    F: Fn(&[Fp2], &[Vec<Fp2>], &[Vec<Fp2>], &[Fp2]) -> Vec<Fp2>,
{
    let lde_size = n * BLOWUP;
    let ncols = cols.len();
    let w_n = root_of_unity(n);
    let w_lde = root_of_unity(lde_size);

    let (trace_coeffs, trace_lde, trace_tree) =
        build_blinded_trace_lde(cols, n, lde_size, blind_seed);

    let mut ts = FsTranscript::new(domain_tag);
    ts.absorb(pub_bytes);
    ts.absorb(&trace_tree.root());

    let mut alphas = Vec::with_capacity(num_alphas);
    for i in 0..num_alphas {
        alphas.push(ts.challenge_fp2(i as u64));
    }

    // Evaluate composition quotient polynomial over LDE domain (8 * N points)
    let mut xs = Vec::with_capacity(lde_size);
    let mut x_pow = COSET_OFFSET;
    for _ in 0..lde_size {
        xs.push(Fp2::from_fp(x_pow));
        x_pow = fp_mul(x_pow, w_lde);
    }
    let mut curs_fp2 = Vec::with_capacity(lde_size);
    let mut nxts_fp2 = Vec::with_capacity(lde_size);
    for i in 0..lde_size {
        let nxt_idx = (i + BLOWUP) % lde_size;
        let mut r_cur = Vec::with_capacity(ncols);
        let mut r_nxt = Vec::with_capacity(ncols);
        for c in 0..ncols {
            r_cur.push(Fp2::from_fp(trace_lde[c][i]));
            r_nxt.push(Fp2::from_fp(trace_lde[c][nxt_idx]));
        }
        curs_fp2.push(r_cur);
        nxts_fp2.push(r_nxt);
    }

    let comp_lde_fp2 = eval_q_batch(&xs, &curs_fp2, &nxts_fp2, &alphas);

    // Un-coset-shift INTT on Fp2 composition values -> get degree < 8*N poly H(X)
    let mut h_coeffs = comp_lde_fp2.clone();
    ntt_fp2(&mut h_coeffs, true);
    let inv_offset = fp_inv(COSET_OFFSET);
    let mut inv_scale = 1u64;
    for c in h_coeffs.iter_mut() {
        *c = c.mul_fp(inv_scale);
        inv_scale = fp_mul(inv_scale, inv_offset);
    }

    // Notice Fp constraint coefficients on H(X) have Fp2 values ONLY because alpha is in Fp2!
    // Commit composition H_0..H_7 as 8 base-field-packed columns?Wait: alpha is in Fp2,
    // so H(X) has coefficients in Fp2 -> H_m(X) has c0 & c1 in Fp! Commit Fp2 values directly via hash_fp2_row OR commit real/imag chunks cleanly:
    // Actually wait: NUM_COMP_CHUNKS = 8 chunks where each chunk H_m(X) is an Fp2 poly of deg < N!
    // Even simpler & cleaner: in comp_tree, pack [H_0(x).c0, H_0(x).c1, ..., H_7(x).c1] or eval directly on LDE!
    //Wait: verify comp_row in StarkProof used `Vec<u64>` of length 8 in from_bytes!
    // WAIT A SECOND: if comp_coeffs are Fp2, `c0` and `c1` are TWO u64s per chunk! Or we derive alphas in Fp?
    // Wait: why not store `comp_row` as `16` u64s (c0, c1 per chunk) OR commit 16 u64 chunks -> 8 Fp2 chunks = 16 u64s!
    // Let's make StarkProof `comp_row` hold 2 * NUM_COMP_CHUNKS = 16 u64s (c0 and c1 of each H_m chunk)!
    let mut comp_chunks: Vec<Vec<Fp2>> = Vec::with_capacity(NUM_COMP_CHUNKS);
    let mut comp_chunks_lde: Vec<Vec<Fp2>> = Vec::with_capacity(NUM_COMP_CHUNKS);
    for m in 0..NUM_COMP_CHUNKS {
        let mut chunk = h_coeffs[m * n..(m + 1) * n].to_vec();
        comp_chunks_lde.push(eval_poly_fp2_on_coset(&chunk, lde_size));
        chunk.resize(n, Fp2::ZERO);
        comp_chunks.push(chunk);
    }

    let mut comp_leaves = Vec::with_capacity(lde_size);
    for i in 0..lde_size {
        let row: Vec<Fp2> = (0..NUM_COMP_CHUNKS).map(|m| comp_chunks_lde[m][i]).collect();
        comp_leaves.push(hash_fp2_row(&row));
    }
    let comp_tree = KeccakMerkleTree::build(comp_leaves);
    ts.absorb(&comp_tree.root());

    // Out-of-domain DEEP point z (outside H and outside D_LDE)
    let z = ts.challenge_fp2(0x1001);
    let gz = z.mul_fp(w_n);

    let mut ood_cur = Vec::with_capacity(ncols);
    let mut ood_nxt = Vec::with_capacity(ncols);
    for c in 0..ncols {
        ood_cur.push(eval_fp_poly_at_fp2(&trace_coeffs[c], z));
        ood_nxt.push(eval_fp_poly_at_fp2(&trace_coeffs[c], gz));
    }
    let mut ood_comp = Vec::with_capacity(NUM_COMP_CHUNKS);
    for m in 0..NUM_COMP_CHUNKS {
        ood_comp.push(eval_poly_at_fp2(&comp_chunks[m], z));
    }

    for &v in &ood_cur {
        ts.absorb(&v.to_bytes());
    }
    for &v in &ood_nxt {
        ts.absorb(&v.to_bytes());
    }
    for &v in &ood_comp {
        ts.absorb(&v.to_bytes());
    }

    // Build DEEP combined polynomial evaluations over LDE domain D_LDE
    let mut g_cur = Vec::with_capacity(ncols);
    for c in 0..ncols {
        g_cur.push(ts.challenge_fp2(0x2000 + c as u64));
    }
    let mut g_nxt = Vec::with_capacity(ncols);
    for c in 0..ncols {
        g_nxt.push(ts.challenge_fp2(0x3000 + c as u64));
    }
    let mut g_comp = Vec::with_capacity(NUM_COMP_CHUNKS);
    for m in 0..NUM_COMP_CHUNKS {
        g_comp.push(ts.challenge_fp2(0x4000 + m as u64));
    }

    let z_denoms: Vec<Fp2> = xs.iter().map(|x| x.sub(z)).collect();
    let gz_denoms: Vec<Fp2> = xs.iter().map(|x| x.sub(gz)).collect();
    let inv_z_denoms = batch_inv_fp2(&z_denoms);
    let inv_gz_denoms = batch_inv_fp2(&gz_denoms);

    let mut deep_evals = Vec::with_capacity(lde_size);
    for i in 0..lde_size {
        let mut num_z = Fp2::ZERO;
        let mut num_gz = Fp2::ZERO;
        for c in 0..ncols {
            let v = Fp2::from_fp(trace_lde[c][i]);
            num_z = num_z.add(g_cur[c].mul(v.sub(ood_cur[c])));
            num_gz = num_gz.add(g_nxt[c].mul(v.sub(ood_nxt[c])));
        }
        for m in 0..NUM_COMP_CHUNKS {
            num_z = num_z.add(g_comp[m].mul(comp_chunks_lde[m][i].sub(ood_comp[m])));
        }
        deep_evals.push(num_z.mul(inv_z_denoms[i]).add(num_gz.mul(inv_gz_denoms[i])));
    }

    // FRI commit phase
    let mut fri_layers_evals: Vec<Vec<Fp2>> = Vec::new();
    let mut fri_trees: Vec<KeccakMerkleTree> = Vec::new();
    let mut fri_roots: Vec<[u8; 32]> = Vec::new();

    let mut cur_evals = deep_evals;
    let mut cur_offset = COSET_OFFSET;
    let mut layer_idx = 0u64;

    while cur_evals.len() > FRI_FINAL_DOMAIN {
        let m = cur_evals.len();
        let half = m / 2;
        let mut leaves = Vec::with_capacity(half);
        for i in 0..half {
            leaves.push(hash_fri_pair(cur_evals[i], cur_evals[i + half]));
        }
        let tree = KeccakMerkleTree::build(leaves);
        let root = tree.root();
        ts.absorb(&root);
        let beta = ts.challenge_fp2(0x5000 + layer_idx);

        // Precompute domain x_i = cur_offset * w_m^i and fold in batch
        let w_m = root_of_unity(m);
        let two_x: Vec<Fp2> = {
            let mut v = Vec::with_capacity(half);
            let mut xp = cur_offset;
            for _ in 0..half {
                v.push(Fp2::from_fp(fp_mul(2, xp)));
                xp = fp_mul(xp, w_m);
            }
            v
        };
        let inv_two_x = batch_inv_fp2(&two_x);
        let inv_two = fp_inv(2);

        let mut next_evals = Vec::with_capacity(half);
        for i in 0..half {
            let fx = cur_evals[i];
            let fmx = cur_evals[i + half];
            let even = fx.add(fmx).mul_fp(inv_two);
            let odd = fx.sub(fmx).mul(inv_two_x[i]);
            next_evals.push(even.add(beta.mul(odd)));
        }

        fri_layers_evals.push(cur_evals);
        fri_trees.push(tree);
        fri_roots.push(root);

        cur_evals = next_evals;
        cur_offset = fp_mul(cur_offset, cur_offset);
        layer_idx += 1;
    }

    // Compute final remainder polynomial coefficients (< FRI_REMAINDER_LEN)
    let mut rem_coeffs = cur_evals.clone();
    ntt_fp2(&mut rem_coeffs, true);
    let inv_rem_off = fp_inv(cur_offset);
    let mut s = 1u64;
    for c in rem_coeffs.iter_mut() {
        *c = c.mul_fp(s);
        s = fp_mul(s, inv_rem_off);
    }
    let fri_remainder = rem_coeffs[..FRI_REMAINDER_LEN].to_vec();
    for &c in &fri_remainder {
        ts.absorb(&c.to_bytes());
    }

    // Grind 16-bit Keccak PoW nonce over transcript state (raises FRI soundness cleanly)
    let mut pow_nonce = 0u64;
    let mut pow_buf = [0u8; 40];
    pow_buf[..32].copy_from_slice(&ts.state);
    loop {
        pow_buf[32..].copy_from_slice(&pow_nonce.to_le_bytes());
        let h = keccak256_bytes(&pow_buf);
        if h[0] == 0 && h[1] == 0 {
            break;
        }
        pow_nonce += 1;
    }
    ts.absorb(&pow_nonce.to_le_bytes());

    // FRI query phase
    let mut queries = Vec::with_capacity(NUM_QUERIES);
    for qi in 0..NUM_QUERIES {
        let q_idx = ts.challenge_index(0x6000 + qi as u64, lde_size);
        let trace_row: Vec<u64> = (0..ncols).map(|c| trace_lde[c][q_idx]).collect();
        let trace_branch = trace_tree.open(q_idx);
        let comp_row_fp2: Vec<Fp2> = (0..NUM_COMP_CHUNKS).map(|m| comp_chunks_lde[m][q_idx]).collect();
        let mut comp_row = Vec::with_capacity(NUM_COMP_CHUNKS * 2);
        for &v in &comp_row_fp2 {
            comp_row.push(v.c0);
            comp_row.push(v.c1);
        }
        let comp_branch = comp_tree.open(q_idx);

        let mut fri_pairs = Vec::with_capacity(fri_trees.len());
        let mut fri_branches = Vec::with_capacity(fri_trees.len());
        let mut cur_q = q_idx;
        for l in 0..fri_trees.len() {
            let m = fri_layers_evals[l].len();
            let half = m / 2;
            let pair_idx = cur_q % half;
            fri_pairs.push((fri_layers_evals[l][pair_idx], fri_layers_evals[l][pair_idx + half]));
            fri_branches.push(fri_trees[l].open(pair_idx));
            cur_q = pair_idx;
        }

        queries.push(QueryOpening {
            q_idx,
            trace_row,
            trace_branch,
            comp_row,
            comp_branch,
            fri_pairs,
            fri_branches,
        });
    }

    StarkProof {
        trace_root: trace_tree.root(),
        comp_root: comp_tree.root(),
        ood_cur,
        ood_nxt,
        ood_comp,
        fri_roots,
        fri_remainder,
        pow_nonce,
        queries,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct StarkOodState {
    pub ts_after_z: [u8; 32],
    pub z: Fp2,
}

struct ParsedProofHeader {
    trace_root: [u8; 32],
    comp_root: [u8; 32],
    ood_cur: Vec<Fp2>,
    ood_nxt: Vec<Fp2>,
    ood_comp: Vec<Fp2>,
    fri_roots: Vec<[u8; 32]>,
    fri_remainder: Vec<Fp2>,
    pow_nonce: u64,
    expected_layers: usize,
    lde_size: usize,
    queries_start_pos: usize,
}

fn read_proof_slice<'a>(bytes: &'a [u8], pos: &mut usize, len: usize) -> Option<&'a [u8]> {
    if pos.checked_add(len).map_or(true, |end| end > bytes.len()) {
        return None;
    }
    let s = &bytes[*pos..*pos + len];
    *pos += len;
    Some(s)
}

#[inline(never)]
fn parse_proof_header(bytes: &[u8], n: usize, expected_cols: usize) -> Option<ParsedProofHeader> {
    let mut pos = 0usize;
    let trace_root: [u8; 32] = read_proof_slice(bytes, &mut pos, 32)?.try_into().ok()?;
    let comp_root: [u8; 32] = read_proof_slice(bytes, &mut pos, 32)?.try_into().ok()?;
    let ncols = u16::from_le_bytes(read_proof_slice(bytes, &mut pos, 2)?.try_into().ok()?) as usize;
    if ncols != expected_cols {
        return None;
    }

    let mut ood_cur = Vec::with_capacity(ncols);
    for _ in 0..ncols {
        ood_cur.push(Fp2::from_bytes(read_proof_slice(bytes, &mut pos, 16)?)?);
    }
    let mut ood_nxt = Vec::with_capacity(ncols);
    for _ in 0..ncols {
        ood_nxt.push(Fp2::from_bytes(read_proof_slice(bytes, &mut pos, 16)?)?);
    }
    let mut ood_comp = Vec::with_capacity(NUM_COMP_CHUNKS);
    for _ in 0..NUM_COMP_CHUNKS {
        ood_comp.push(Fp2::from_bytes(read_proof_slice(bytes, &mut pos, 16)?)?);
    }

    let num_layers = read_proof_slice(bytes, &mut pos, 1)?[0] as usize;
    let lde_size = n * BLOWUP;
    let expected_layers = (lde_size.trailing_zeros() - FRI_FINAL_DOMAIN.trailing_zeros()) as usize;
    if num_layers == 0 || num_layers > 16 || num_layers != expected_layers {
        return None;
    }
    let mut fri_roots: Vec<[u8; 32]> = Vec::with_capacity(num_layers);
    for _ in 0..num_layers {
        fri_roots.push(read_proof_slice(bytes, &mut pos, 32)?.try_into().ok()?);
    }

    let rem_len = u16::from_le_bytes(read_proof_slice(bytes, &mut pos, 2)?.try_into().ok()?) as usize;
    if rem_len != FRI_REMAINDER_LEN {
        return None;
    }
    let mut fri_remainder = Vec::with_capacity(rem_len);
    for _ in 0..rem_len {
        fri_remainder.push(Fp2::from_bytes(read_proof_slice(bytes, &mut pos, 16)?)?);
    }

    let pow_nonce = u64::from_le_bytes(read_proof_slice(bytes, &mut pos, 8)?.try_into().ok()?);
    let n_queries = u16::from_le_bytes(read_proof_slice(bytes, &mut pos, 2)?.try_into().ok()?) as usize;
    if n_queries != NUM_QUERIES {
        return None;
    }

    Some(ParsedProofHeader {
        trace_root,
        comp_root,
        ood_cur,
        ood_nxt,
        ood_comp,
        fri_roots,
        fri_remainder,
        pow_nonce,
        expected_layers,
        lde_size,
        queries_start_pos: pos,
    })
}

#[inline(never)]
fn verify_core_ood(
    bytes: &[u8],
    n: usize,
    expected_cols: usize,
    num_alphas: usize,
    domain_tag: &[u8],
    pub_bytes: &[u8],
    eval_q_at_z: &dyn Fn(Fp2, &[Fp2], &[Fp2], &[Fp2]) -> Fp2,
) -> Option<StarkOodState> {
    let hdr = parse_proof_header(bytes, n, expected_cols)?;

    let mut ts = FsTranscript::new(domain_tag);
    ts.absorb(pub_bytes);
    ts.absorb(&hdr.trace_root);

    let mut alphas = Vec::with_capacity(num_alphas);
    for i in 0..num_alphas {
        alphas.push(ts.challenge_fp2(i as u64));
    }

    ts.absorb(&hdr.comp_root);
    let z = ts.challenge_fp2(0x1001);
    let ts_after_z = ts.state;

    // 1. Verify DEEP-ALI algebraic identity at out-of-domain point z
    let lhs_q = eval_q_at_z(z, &hdr.ood_cur, &hdr.ood_nxt, &alphas);
    let z_pow_n = z.pow(n as u64);
    let mut rhs_comp = Fp2::ZERO;
    let mut z_pow_m = Fp2::ONE;
    for m in 0..NUM_COMP_CHUNKS {
        rhs_comp = rhs_comp.add(hdr.ood_comp[m].mul(z_pow_m));
        z_pow_m = z_pow_m.mul(z_pow_n);
    }
    if lhs_q != rhs_comp {
        return None;
    }

    Some(StarkOodState { ts_after_z, z })
}

#[inline(never)]
fn verify_core_query_slice(
    bytes: &[u8],
    n: usize,
    expected_cols: usize,
    ood: &StarkOodState,
    start_q: usize,
    count: usize,
) -> bool {
    if count == 0 || start_q + count > NUM_QUERIES {
        return false;
    }
    let Some(hdr) = parse_proof_header(bytes, n, expected_cols) else {
        return false;
    };
    let w_n = root_of_unity(n);
    let w_lde = root_of_unity(hdr.lde_size);
    let z = ood.z;
    let gz = z.mul_fp(w_n);

    let mut ts = FsTranscript { state: ood.ts_after_z };
    for &v in &hdr.ood_cur {
        ts.absorb(&v.to_bytes());
    }
    for &v in &hdr.ood_nxt {
        ts.absorb(&v.to_bytes());
    }
    for &v in &hdr.ood_comp {
        ts.absorb(&v.to_bytes());
    }

    let mut g_cur = Vec::with_capacity(expected_cols);
    for c in 0..expected_cols {
        g_cur.push(ts.challenge_fp2(0x2000 + c as u64));
    }
    let mut g_nxt = Vec::with_capacity(expected_cols);
    for c in 0..expected_cols {
        g_nxt.push(ts.challenge_fp2(0x3000 + c as u64));
    }
    let mut g_comp = Vec::with_capacity(NUM_COMP_CHUNKS);
    for m in 0..NUM_COMP_CHUNKS {
        g_comp.push(ts.challenge_fp2(0x4000 + m as u64));
    }

    let mut betas = Vec::with_capacity(hdr.expected_layers);
    for (li, root) in hdr.fri_roots.iter().enumerate() {
        ts.absorb(root);
        betas.push(ts.challenge_fp2(0x5000 + li as u64));
    }
    for &c in &hdr.fri_remainder {
        ts.absorb(&c.to_bytes());
    }
    let mut pow_buf = [0u8; 40];
    pow_buf[..32].copy_from_slice(&ts.state);
    pow_buf[32..].copy_from_slice(&hdr.pow_nonce.to_le_bytes());
    let pow_h = keccak256_bytes(&pow_buf);
    if pow_h[0] != 0 || pow_h[1] != 0 {
        return false;
    }
    ts.absorb(&hdr.pow_nonce.to_le_bytes());

    let inv_two = fp_inv(2);

    // Precompute DEEP OOD constant linear combinations ONCE
    let mut c_cur = Fp2::ZERO;
    let mut c_nxt = Fp2::ZERO;
    for c in 0..expected_cols {
        c_cur = c_cur.add(g_cur[c].mul(hdr.ood_cur[c]));
        c_nxt = c_nxt.add(g_nxt[c].mul(hdr.ood_nxt[c]));
    }
    let mut c_comp = Fp2::ZERO;
    for m in 0..NUM_COMP_CHUNKS {
        c_comp = c_comp.add(g_comp[m].mul(hdr.ood_comp[m]));
    }
    let c_z_const = c_cur.add(c_comp);

    let end_q = start_q + count;
    let stride = 2 + hdr.expected_layers;
    let mut expected_qs = Vec::with_capacity(count);
    let mut x_rems = Vec::with_capacity(count);
    let mut all_denoms = Vec::with_capacity(count * stride);
    for qi in 0..end_q {
        let q_idx = ts.challenge_index(0x6000 + qi as u64, hdr.lde_size);
        if qi < start_q {
            continue;
        }
        expected_qs.push(q_idx);
        let mut x_cur = fp_mul(COSET_OFFSET, fp_pow(w_lde, q_idx as u64));
        let x_q = Fp2::from_fp(x_cur);
        all_denoms.push(x_q.sub(z));
        all_denoms.push(x_q.sub(gz));

        let mut cur_q = q_idx;
        let mut cur_domain = hdr.lde_size;
        for _ in 0..hdr.expected_layers {
            let half = cur_domain / 2;
            let pair_idx = cur_q % half;
            let x_pos = if cur_q < half { x_cur } else { fp_sub(0, x_cur) };
            all_denoms.push(Fp2::from_fp(fp_mul_small(x_pos, 2)));
            cur_q = pair_idx;
            x_cur = fp_mul(x_cur, x_cur);
            cur_domain = half;
        }
        x_rems.push(Fp2::from_fp(x_cur));
    }
    let all_invs = batch_inv_fp2(&all_denoms);

    let mut pos = hdr.queries_start_pos;
    // Fast-skip queries before start_q cleanly
    for _ in 0..start_q {
        if read_proof_slice(bytes, &mut pos, 4 + expected_cols * 8).is_none() {
            return false;
        }
        let Some(tb_len_b) = read_proof_slice(bytes, &mut pos, 1) else { return false; };
        let tb_len = tb_len_b[0] as usize;
        if read_proof_slice(bytes, &mut pos, tb_len * 32 + NUM_COMP_CHUNKS * 16).is_none() {
            return false;
        }
        let Some(cb_len_b) = read_proof_slice(bytes, &mut pos, 1) else { return false; };
        let cb_len = cb_len_b[0] as usize;
        if read_proof_slice(bytes, &mut pos, cb_len * 32).is_none() {
            return false;
        }
        for _ in 0..hdr.expected_layers {
            if read_proof_slice(bytes, &mut pos, 32).is_none() {
                return false;
            }
            let Some(fb_len_b) = read_proof_slice(bytes, &mut pos, 1) else { return false; };
            let fb_len = fb_len_b[0] as usize;
            if read_proof_slice(bytes, &mut pos, fb_len * 32).is_none() {
                return false;
            }
        }
    }

    let mut trace_row = vec![0u64; expected_cols];
    let mut comp_fp2 = vec![Fp2::ZERO; NUM_COMP_CHUNKS];

    for local_i in 0..count {
        let Some(qi_bytes) = read_proof_slice(bytes, &mut pos, 4) else { return false; };
        let q_idx = u32::from_le_bytes(qi_bytes.try_into().unwrap()) as usize;
        if q_idx != expected_qs[local_i] {
            return false;
        }

        for c in 0..expected_cols {
            let Some(s) = read_proof_slice(bytes, &mut pos, 8) else { return false; };
            let v = u64::from_le_bytes(s.try_into().unwrap());
            if v >= GOLDILOCKS_MOD {
                return false;
            }
            trace_row[c] = v;
        }
        let Some(tb_len_b) = read_proof_slice(bytes, &mut pos, 1) else { return false; };
        let tb_len = tb_len_b[0] as usize;
        let Some(tb_bytes) = read_proof_slice(bytes, &mut pos, tb_len * 32) else { return false; };

        let t_leaf = hash_fp_row(&trace_row);
        if !verify_merkle_leaf_raw(&hdr.trace_root, &t_leaf, tb_bytes, tb_len, q_idx, hdr.lde_size) {
            return false;
        }

        for m in 0..NUM_COMP_CHUNKS {
            let Some(s0) = read_proof_slice(bytes, &mut pos, 8) else { return false; };
            let Some(s1) = read_proof_slice(bytes, &mut pos, 8) else { return false; };
            let c0 = u64::from_le_bytes(s0.try_into().unwrap());
            let c1 = u64::from_le_bytes(s1.try_into().unwrap());
            if c0 >= GOLDILOCKS_MOD || c1 >= GOLDILOCKS_MOD {
                return false;
            }
            comp_fp2[m] = Fp2 { c0, c1 };
        }
        let Some(cb_len_b) = read_proof_slice(bytes, &mut pos, 1) else { return false; };
        let cb_len = cb_len_b[0] as usize;
        let Some(cb_bytes) = read_proof_slice(bytes, &mut pos, cb_len * 32) else { return false; };

        let c_leaf = hash_fp2_row(&comp_fp2);
        if !verify_merkle_leaf_raw(&hdr.comp_root, &c_leaf, cb_bytes, cb_len, q_idx, hdr.lde_size) {
            return false;
        }

        let base_inv = local_i * stride;
        let mut sum_z = Fp2::ZERO;
        let mut sum_gz = Fp2::ZERO;
        for c in 0..expected_cols {
            let tr = trace_row[c];
            sum_z = sum_z.add(g_cur[c].mul_fp(tr));
            sum_gz = sum_gz.add(g_nxt[c].mul_fp(tr));
        }
        for m in 0..NUM_COMP_CHUNKS {
            sum_z = sum_z.add(g_comp[m].mul(comp_fp2[m]));
        }
        let num_z = sum_z.sub(c_z_const);
        let num_gz = sum_gz.sub(c_nxt);
        let mut cur_val = num_z
            .mul(all_invs[base_inv])
            .add(num_gz.mul(all_invs[base_inv + 1]));

        let mut cur_q = q_idx;
        let mut cur_domain = hdr.lde_size;
        for l in 0..hdr.expected_layers {
            let Some(pa_s) = read_proof_slice(bytes, &mut pos, 16) else { return false; };
            let Some(pa) = Fp2::from_bytes(pa_s) else { return false; };
            let Some(pb_s) = read_proof_slice(bytes, &mut pos, 16) else { return false; };
            let Some(pb) = Fp2::from_bytes(pb_s) else { return false; };
            let Some(fb_len_b) = read_proof_slice(bytes, &mut pos, 1) else { return false; };
            let fb_len = fb_len_b[0] as usize;
            let Some(fb_bytes) = read_proof_slice(bytes, &mut pos, fb_len * 32) else { return false; };

            let half = cur_domain / 2;
            let pair_idx = cur_q % half;
            let pair_leaf = hash_fri_pair(pa, pb);
            if !verify_merkle_leaf_raw(&hdr.fri_roots[l], &pair_leaf, fb_bytes, fb_len, pair_idx, half) {
                return false;
            }

            let chosen = if cur_q < half { pa } else { pb };
            if chosen != cur_val {
                return false;
            }

            let even = pa.add(pb).mul_fp(inv_two);
            let odd = pa.sub(pb).mul(all_invs[base_inv + 2 + l]);
            cur_val = even.add(betas[l].mul(odd));

            cur_q = pair_idx;
            cur_domain = half;
        }

        let expected_rem = eval_poly_at_fp2(&hdr.fri_remainder, x_rems[local_i]);
        if expected_rem != cur_val {
            return false;
        }
    }

    if end_q == NUM_QUERIES {
        pos == bytes.len()
    } else {
        true
    }
}

// ---------------------------------------------------------------------------
// 9. Public Prover & Verifier Entry Points
// ---------------------------------------------------------------------------

#[cfg(not(target_os = "solana"))]
pub fn prove_withdraw_stark(
    pub_in: &WithdrawPublicInputs,
    wit: &WithdrawWitness,
    blind_seed: &[u8; 32],
) -> Vec<u8> {
    let cols = generate_withdraw_trace(pub_in, wit);
    let proof = prove_core(
        WITHDRAW_N,
        WITHDRAW_NUM_ALPHAS,
        b"SOLTUM_WITHDRAW_STARK_V1",
        &pub_in.to_bytes(),
        cols,
        blind_seed,
        |xs, curs, nxts, alphas| {
            let c_refs: Vec<&[Fp2]> = curs.iter().map(|v| v.as_slice()).collect();
            let n_refs: Vec<&[Fp2]> = nxts.iter().map(|v| v.as_slice()).collect();
            eval_withdraw_quotient_batch(xs, &c_refs, &n_refs, pub_in, alphas)
        },
    );
    proof.to_bytes()
}

#[inline(never)]
pub fn verify_withdraw_ood(
    proof_bytes: &[u8],
    pub_in: &WithdrawPublicInputs,
) -> Option<StarkOodState> {
    if !is_canonical_felts_bytes32(&pub_in.state_root)
        || !is_canonical_felts_bytes32(&pub_in.nullifier)
        || pub_in.amount_lamports == 0
        || pub_in.amount_lamports >= GOLDILOCKS_MOD
    {
        return None;
    }
    let pub_bytes = pub_in.to_bytes();
    verify_core_ood(
        proof_bytes,
        WITHDRAW_N,
        WITHDRAW_COLS,
        WITHDRAW_NUM_ALPHAS,
        b"SOLTUM_WITHDRAW_STARK_V1",
        &pub_bytes,
        &|z, cur, nxt, alphas| {
            let res = eval_withdraw_quotient_batch(&[z], &[cur], &[nxt], pub_in, alphas);
            res[0]
        },
    )
}

#[cfg(not(target_os = "solana"))]
#[inline(never)]
pub fn verify_withdraw_stark(proof_bytes: &[u8], pub_in: &WithdrawPublicInputs) -> bool {
    let Some(ood) = verify_withdraw_ood(proof_bytes, pub_in) else {
        return false;
    };
    verify_core_query_slice(
        proof_bytes,
        WITHDRAW_N,
        WITHDRAW_COLS,
        &ood,
        0,
        NUM_QUERIES,
    )
}

#[inline(never)]
pub fn verify_stark_query_slice(
    proof_bytes: &[u8],
    is_batch: bool,
    ood: &StarkOodState,
    start_q: usize,
    count: usize,
) -> bool {
    if is_batch {
        verify_core_query_slice(proof_bytes, BATCH_N, BATCH_COLS, ood, start_q, count)
    } else {
        verify_core_query_slice(proof_bytes, WITHDRAW_N, WITHDRAW_COLS, ood, start_q, count)
    }
}

#[cfg(not(target_os = "solana"))]
pub fn prove_batch_stark(
    pub_in: &BatchPublicInputs,
    wit: &BatchWitness,
    blind_seed: &[u8; 32],
) -> Vec<u8> {
    let cols = generate_batch_trace(pub_in, wit);
    let proof = prove_core(
        BATCH_N,
        BATCH_NUM_ALPHAS,
        b"SOLTUM_BATCH_STARK_V1",
        &pub_in.to_bytes(),
        cols,
        blind_seed,
        |xs, curs, nxts, alphas| {
            let c_refs: Vec<&[Fp2]> = curs.iter().map(|v| v.as_slice()).collect();
            let n_refs: Vec<&[Fp2]> = nxts.iter().map(|v| v.as_slice()).collect();
            eval_batch_quotient_batch(xs, &c_refs, &n_refs, pub_in, alphas)
        },
    );
    proof.to_bytes()
}

#[inline(never)]
pub fn verify_batch_ood(proof_bytes: &[u8], pub_in: &BatchPublicInputs) -> Option<StarkOodState> {
    if !is_canonical_felts_bytes32(&pub_in.input_state_root) {
        return None;
    }
    for s in 0..MAX_BATCH_INPUTS {
        if pub_in.active_flags[s] > 1 {
            return None;
        }
        if pub_in.active_flags[s] == 1 && !is_canonical_felts_bytes32(&pub_in.nullifiers[s]) {
            return None;
        }
    }
    for m in 0..MAX_BATCH_OUTPUTS {
        if pub_in.dummy_mask[m] > 1 || !is_canonical_felts_bytes32(&pub_in.output_commitments[m]) {
            return None;
        }
    }
    let pub_bytes = pub_in.to_bytes();
    verify_core_ood(
        proof_bytes,
        BATCH_N,
        BATCH_COLS,
        BATCH_NUM_ALPHAS,
        b"SOLTUM_BATCH_STARK_V1",
        &pub_bytes,
        &|z, cur, nxt, alphas| {
            let res = eval_batch_quotient_batch(&[z], &[cur], &[nxt], pub_in, alphas);
            res[0]
        },
    )
}

#[cfg(not(target_os = "solana"))]
#[inline(never)]
pub fn verify_batch_stark(proof_bytes: &[u8], pub_in: &BatchPublicInputs) -> bool {
    let Some(ood) = verify_batch_ood(proof_bytes, pub_in) else {
        return false;
    };
    verify_core_query_slice(proof_bytes, BATCH_N, BATCH_COLS, &ood, 0, NUM_QUERIES)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_single_leaf_tree(
        commitment: [u64; 4],
        leaf_index: u64,
    ) -> ([u8; 32], [[u64; 4]; TREE_DEPTH]) {
        let zeros = poseidon2_zero_hashes();
        let mut siblings = [[0u64; 4]; TREE_DEPTH];
        for d in 0..TREE_DEPTH {
            siblings[d] = bytes32_to_felts(&zeros[d]);
        }
        let root_felts = compute_merkle_root_from_branch(&commitment, &siblings, leaf_index);
        (felts_to_bytes32(&root_felts), siblings)
    }

    #[test]
    fn test_withdraw_pq_stark_proves_verifies_and_rejects_tampers() {
        let spend_secret = [111u64, 222, 333, 444];
        let note_pk = derive_note_pk(&spend_secret);
        let amount = 1_500_000_000u64;
        let blinding = [99u64, 88, 77];
        let leaf_index = 42u64;

        let commitment = derive_utxo_commitment(&note_pk, amount, &blinding);
        let nullifier = derive_nullifier(&spend_secret, leaf_index);
        let (state_root, siblings) = build_single_leaf_tree(commitment, leaf_index);

        let pub_in = WithdrawPublicInputs {
            state_root,
            nullifier: felts_to_bytes32(&nullifier),
            recipient_binding: keccak256_bytes(b"ALICE_TO_BOB_RECIPIENT_1"),
            amount_lamports: amount,
        };
        let wit = WithdrawWitness {
            spend_secret,
            blinding,
            leaf_index,
            siblings,
        };

        let proof = prove_withdraw_stark(&pub_in, &wit, &[0x5Au8; 32]);
        assert!(verify_withdraw_stark(&proof, &pub_in));

        // 1. Tamper recipient_binding (mempool swap attack) -> MUST fail
        let mut bad_rec = pub_in.clone();
        bad_rec.recipient_binding[0] ^= 1;
        assert!(!verify_withdraw_stark(&proof, &bad_rec));

        // 2. Tamper amount -> MUST fail
        let mut bad_amt = pub_in.clone();
        bad_amt.amount_lamports += 1;
        assert!(!verify_withdraw_stark(&proof, &bad_amt));

        // 3. Tamper state_root -> MUST fail
        let mut bad_root = pub_in.clone();
        bad_root.state_root[5] ^= 1;
        assert!(!verify_withdraw_stark(&proof, &bad_root));

        // 4. Tamper nullifier -> MUST fail
        let mut bad_null = pub_in;
        bad_null.nullifier[3] ^= 1;
        assert!(!verify_withdraw_stark(&proof, &bad_null));
    }

    #[test]
    fn test_batch_pq_stark_proves_conservation_and_rejects_inflation_or_nonzero_dummy() {
        let secret0 = [10u64, 20, 30, 40];
        let pk0 = derive_note_pk(&secret0);
        let in0_amt = 2_000_000_000u64;
        let blind0 = [7u64, 8, 9];
        let idx0 = 5u64;
        let comm0 = derive_utxo_commitment(&pk0, in0_amt, &blind0);
        let null0 = felts_to_bytes32(&derive_nullifier(&secret0, idx0));
        let (root, sib0) = build_single_leaf_tree(comm0, idx0);

        let dummy_zero_sibs = [[0u64; 4]; TREE_DEPTH];

        // Split 2.0 SOL into 1.2 SOL + 0.8 SOL + 2 dummy zero-lamport outputs
        let out_pks = [
            derive_note_pk(&[1, 1, 1, 1]),
            derive_note_pk(&[2, 2, 2, 2]),
            derive_note_pk(&[3, 3, 3, 3]),
            derive_note_pk(&[4, 4, 4, 4]),
        ];
        let out_amts = [1_200_000_000u64, 800_000_000u64, 0u64, 0u64];
        let out_blinds = [[11u64, 12, 13], [21, 22, 23], [31, 32, 33], [41, 42, 43]];
        let out_comms = [
            felts_to_bytes32(&derive_utxo_commitment(&out_pks[0], out_amts[0], &out_blinds[0])),
            felts_to_bytes32(&derive_utxo_commitment(&out_pks[1], out_amts[1], &out_blinds[1])),
            felts_to_bytes32(&derive_utxo_commitment(&out_pks[2], out_amts[2], &out_blinds[2])),
            felts_to_bytes32(&derive_utxo_commitment(&out_pks[3], out_amts[3], &out_blinds[3])),
        ];

        let pub_in = BatchPublicInputs {
            input_state_root: root,
            active_flags: [1, 0],
            nullifiers: [null0, [0u8; 32]],
            output_commitments: out_comms,
            dummy_mask: [0, 0, 1, 1],
        };
        let wit = BatchWitness {
            inputs: [
                BatchInputWitness {
                    spend_secret: secret0,
                    amount_lamports: in0_amt,
                    blinding: blind0,
                    leaf_index: idx0,
                    siblings: sib0,
                },
                BatchInputWitness {
                    spend_secret: [0u64; 4],
                    amount_lamports: 0,
                    blinding: [0u64; 3],
                    leaf_index: 0,
                    siblings: dummy_zero_sibs,
                },
            ],
            outputs: [
                BatchOutputWitness {
                    note_pk: out_pks[0],
                    amount_lamports: out_amts[0],
                    blinding: out_blinds[0],
                },
                BatchOutputWitness {
                    note_pk: out_pks[1],
                    amount_lamports: out_amts[1],
                    blinding: out_blinds[1],
                },
                BatchOutputWitness {
                    note_pk: out_pks[2],
                    amount_lamports: out_amts[2],
                    blinding: out_blinds[2],
                },
                BatchOutputWitness {
                    note_pk: out_pks[3],
                    amount_lamports: out_amts[3],
                    blinding: out_blinds[3],
                },
            ],
        };

        let proof = prove_batch_stark(&pub_in, &wit, &[0x77u8; 32]);
        assert!(verify_batch_stark(&proof, &pub_in));

        // 1. Forging output commitment MUST fail
        let mut forged = pub_in.clone();
        forged.output_commitments[0][0] ^= 1;
        assert!(!verify_batch_stark(&proof, &forged));

        // 2. Trying to mint an extra +1000 lamports on output[0] -> proof fails!
        let mut bad_wit = wit;
        bad_wit.outputs[0].amount_lamports += 1000;
        let forged_comm = felts_to_bytes32(&derive_utxo_commitment(
            &out_pks[0],
            bad_wit.outputs[0].amount_lamports,
            &out_blinds[0],
        ));
        let mut forged_pub = pub_in.clone();
        forged_pub.output_commitments[0] = forged_comm;
        let bad_proof = prove_batch_stark(&forged_pub, &bad_wit, &[0x88u8; 32]);
        assert!(!verify_batch_stark(&bad_proof, &forged_pub));
    }
}
