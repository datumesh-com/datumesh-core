//! Exact decimals for the sums of 6.2, in a fixed-width integer written for the purpose.
//!
//! The coefficient is an unsigned integer of 24 limbs (1,536 bits, 462 decimal digits), over
//! the 300 digits the contract asks for: a cell has at most 128 characters, so its exponent runs
//! from about -126 to 127 and a sum of up to 2^64 cells needs about 274 digits. A value past the
//! width is refused by the callers (`E_ROOT_SUM` for a sum), never rounded.

use core::cmp::Ordering;

const LIMBS: usize = 24;
/// The most characters a sum's canonical text may have (E9).
pub(super) const MAX_TEXT: usize = 300;
/// The most decimal digits any coefficient may hold (1,536 bits hold 462).
pub(super) const MAX_DIGITS: usize = 462;

/// Why a number was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NumErr {
    /// Not a canonical number (3.1's grammar, with no length limit).
    Grammar,
    /// Wider than the fixed-width type, or an exponent past `i16le`.
    Wide,
}

/// An unsigned integer of 1,536 bits, little-endian limbs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Mag([u64; LIMBS]);

impl Mag {
    pub(super) const ZERO: Mag = Mag([0; LIMBS]);

    pub(super) fn from_u64(v: u64) -> Mag {
        let mut m = Mag::ZERO;
        m.0[0] = v;
        m
    }

    pub(super) fn is_zero(&self) -> bool {
        self.0.iter().all(|&l| l == 0)
    }

    /// A 256-bit big-endian integer.
    pub(super) fn from_be_bytes(b: &[u8; 32]) -> Mag {
        let mut m = Mag::ZERO;
        for i in 0..4 {
            let mut limb = [0u8; 8];
            limb.copy_from_slice(&b[24 - 8 * i..32 - 8 * i]);
            m.0[i] = u64::from_be_bytes(limb);
        }
        m
    }

    /// 2^256.
    pub(super) fn two_pow_256() -> Mag {
        let mut m = Mag::ZERO;
        m.0[4] = 1;
        m
    }

    pub(super) fn bit_len(&self) -> usize {
        for i in (0..LIMBS).rev() {
            if self.0[i] != 0 {
                return i * 64 + 64 - self.0[i].leading_zeros() as usize;
            }
        }
        0
    }

    pub(super) fn to_u64(self) -> Option<u64> {
        if self.0[1..].iter().all(|&l| l == 0) {
            Some(self.0[0])
        } else {
            None
        }
    }

    pub(super) fn to_u128(self) -> Option<u128> {
        if self.0[2..].iter().all(|&l| l == 0) {
            Some(u128::from(self.0[0]) | (u128::from(self.0[1]) << 64))
        } else {
            None
        }
    }

    pub(super) fn cmp_mag(&self, o: &Mag) -> Ordering {
        for i in (0..LIMBS).rev() {
            match self.0[i].cmp(&o.0[i]) {
                Ordering::Equal => {}
                other => return other,
            }
        }
        Ordering::Equal
    }

    pub(super) fn checked_add(&self, o: &Mag) -> Option<Mag> {
        let mut out = [0u64; LIMBS];
        let mut carry = false;
        for (i, slot) in out.iter_mut().enumerate() {
            let (a, c1) = self.0[i].overflowing_add(o.0[i]);
            let (b, c2) = a.overflowing_add(u64::from(carry));
            *slot = b;
            carry = c1 || c2;
        }
        if carry {
            None
        } else {
            Some(Mag(out))
        }
    }

    /// `self - o`, modulo 2^1536 (the caller knows `self >= o`).
    pub(super) fn wrapping_sub(&self, o: &Mag) -> Mag {
        let mut out = [0u64; LIMBS];
        let mut borrow = false;
        for (i, slot) in out.iter_mut().enumerate() {
            let (a, b1) = self.0[i].overflowing_sub(o.0[i]);
            let (b, b2) = a.overflowing_sub(u64::from(borrow));
            *slot = b;
            borrow = b1 || b2;
        }
        Mag(out)
    }

    fn mul_small(&self, k: u64) -> Option<Mag> {
        let mut out = [0u64; LIMBS];
        let mut carry = 0u128;
        for (i, slot) in out.iter_mut().enumerate() {
            let t = u128::from(self.0[i]) * u128::from(k) + carry;
            *slot = t as u64;
            carry = t >> 64;
        }
        if carry != 0 {
            None
        } else {
            Some(Mag(out))
        }
    }

    pub(super) fn checked_mul(&self, o: &Mag) -> Option<Mag> {
        let mut out = [0u64; LIMBS];
        for i in 0..LIMBS {
            if self.0[i] == 0 {
                continue;
            }
            let mut carry = 0u128;
            for j in 0..LIMBS {
                let t = u128::from(self.0[i]) * u128::from(o.0[j]);
                if i + j >= LIMBS {
                    if t != 0 || carry != 0 {
                        return None;
                    }
                    continue;
                }
                let t = t + u128::from(out[i + j]) + carry;
                out[i + j] = t as u64;
                carry = t >> 64;
            }
            if carry != 0 {
                return None;
            }
        }
        Some(Mag(out))
    }

    /// `self * 10^k`, `None` when it does not fit.
    pub(super) fn mul_pow10(&self, k: u64) -> Option<Mag> {
        if self.is_zero() {
            return Some(*self);
        }
        if k > MAX_DIGITS as u64 {
            return None;
        }
        let mut m = *self;
        let mut left = k;
        while left > 0 {
            let step = left.min(19);
            m = m.mul_small(10u64.pow(step as u32))?;
            left -= step;
        }
        Some(m)
    }

    /// Quotient and remainder by a small divisor.
    fn divrem_small(&self, d: u64) -> (Mag, u64) {
        let mut out = [0u64; LIMBS];
        let mut rem = 0u128;
        for i in (0..LIMBS).rev() {
            let cur = (rem << 64) | u128::from(self.0[i]);
            out[i] = (cur / u128::from(d)) as u64;
            rem = cur % u128::from(d);
        }
        (Mag(out), rem as u64)
    }

    /// Quotient and remainder of `self / d` (`d` not zero), by shift and subtract.
    pub(super) fn divrem(&self, d: &Mag) -> (Mag, Mag) {
        let mut q = Mag::ZERO;
        let mut rem = Mag::ZERO;
        for bit in (0..self.bit_len()).rev() {
            let carry = rem.0[LIMBS - 1] >> 63 == 1;
            for i in (1..LIMBS).rev() {
                rem.0[i] = (rem.0[i] << 1) | (rem.0[i - 1] >> 63);
            }
            rem.0[0] = (rem.0[0] << 1) | ((self.0[bit / 64] >> (bit % 64)) & 1);
            if carry || rem.cmp_mag(d) != Ordering::Less {
                rem = rem.wrapping_sub(d);
                q.0[bit / 64] |= 1 << (bit % 64);
            }
        }
        (q, rem)
    }

    /// The decimal digits (no sign; "0" for zero).
    pub(super) fn to_digits(self) -> String {
        if self.is_zero() {
            return "0".to_string();
        }
        let mut chunks: Vec<u64> = Vec::new();
        let mut m = self;
        while !m.is_zero() {
            let (q, r) = m.divrem_small(10_000_000_000_000_000_000);
            chunks.push(r);
            m = q;
        }
        let mut s = chunks.pop().map(|c| c.to_string()).unwrap_or_default();
        while let Some(c) = chunks.pop() {
            s.push_str(&format!("{c:019}"));
        }
        s
    }

    pub(super) fn digit_count(&self) -> usize {
        self.to_digits().len()
    }

    /// From ASCII digits; `None` when it does not fit.
    fn from_digits(digits: &[u8]) -> Option<Mag> {
        let mut m = Mag::ZERO;
        for chunk in digits.chunks(19) {
            let mut v = 0u64;
            for &c in chunk {
                v = v * 10 + u64::from(c - b'0');
            }
            m = m.mul_small(10u64.pow(chunk.len() as u32))?;
            m = m.checked_add(&Mag::from_u64(v))?;
        }
        Some(m)
    }

    /// The low `n` bytes, little-endian, negated (two's complement over `n` bytes) when `neg`.
    fn twos(&self, n: usize, neg: bool) -> Vec<u8> {
        let mut b: Vec<u8> = (0..n).map(|i| self.0.get(i / 8).map_or(0, |l| (l >> ((i % 8) * 8)) as u8)).collect();
        if neg {
            let mut carry = true;
            for x in &mut b {
                let (v, c) = (!*x).overflowing_add(u8::from(carry));
                *x = v;
                carry = c;
            }
        }
        b
    }

    fn minus_one(&self) -> Mag {
        self.wrapping_sub(&Mag::from_u64(1))
    }
}

/// The two's complement bytes of the signed integer (`neg`, `mag`) in the least `n` that holds
/// it (`-2^(8n-1) <= c < 2^(8n-1)`), and `n`.
pub(super) fn minimal_twos(neg: bool, mag: &Mag) -> (usize, Vec<u8>) {
    let bits = if neg && !mag.is_zero() { mag.minus_one().bit_len() } else { mag.bit_len() };
    let n = (bits + 1).div_ceil(8).max(1);
    (n, mag.twos(n, neg && !mag.is_zero()))
}

/// A signed exact decimal `(-1)^neg * mag * 10^exp`. The coefficient has no trailing decimal
/// zero, and zero is `mag` 0, `exp` 0, not negative, so equal values are equal structures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Dec {
    neg: bool,
    mag: Mag,
    exp: i64,
}

impl Dec {
    pub(super) const ZERO: Dec = Dec { neg: false, mag: Mag::ZERO, exp: 0 };

    pub(super) fn is_zero(&self) -> bool {
        self.mag.is_zero()
    }

    pub(super) fn is_neg(&self) -> bool {
        self.neg
    }

    pub(super) fn exp(&self) -> i64 {
        self.exp
    }

    pub(super) fn mag(&self) -> Mag {
        self.mag
    }

    fn normalised(neg: bool, mut mag: Mag, mut exp: i64) -> Dec {
        if mag.is_zero() {
            return Dec::ZERO;
        }
        loop {
            let (q, r) = mag.divrem_small(10);
            if r != 0 {
                break;
            }
            mag = q;
            exp += 1;
        }
        Dec { neg, mag, exp }
    }

    pub(super) fn from_i64(v: i64) -> Dec {
        Dec::normalised(v < 0, Mag::from_u64(v.unsigned_abs()), 0)
    }

    /// 3.1's canonical number, with no length limit. Past the type's width is `NumErr::Wide`.
    pub(super) fn parse(text: &str) -> Result<Dec, NumErr> {
        let b = text.as_bytes();
        let (neg, rest) = match b.split_first() {
            Some((b'-', r)) => (true, r),
            _ => (false, b),
        };
        let (int, frac) = match rest.iter().position(|&c| c == b'.') {
            Some(p) => (&rest[..p], Some(&rest[p + 1..])),
            None => (rest, None),
        };
        let int_ok = match int {
            [b'0'] => true,
            [b'1'..=b'9', tail @ ..] => tail.iter().all(u8::is_ascii_digit),
            _ => false,
        };
        let frac_ok = frac
            .is_none_or(|f| f.last().is_some_and(|&c| (b'1'..=b'9').contains(&c)) && f.iter().all(u8::is_ascii_digit));
        if !int_ok || !frac_ok || (neg && int == b"0" && frac.is_none()) {
            return Err(NumErr::Grammar);
        }
        if text.len() > MAX_TEXT {
            return Err(NumErr::Wide);
        }
        let frac = frac.unwrap_or(&[]);
        let all: Vec<u8> = int.iter().chain(frac.iter()).copied().collect();
        let lead = all.iter().take_while(|&&c| c == b'0').count();
        let digits = &all[lead..];
        if digits.is_empty() {
            return Ok(Dec::ZERO);
        }
        let trail = digits.iter().rev().take_while(|&&c| c == b'0').count();
        let digits = &digits[..digits.len() - trail];
        if digits.len() > MAX_DIGITS {
            return Err(NumErr::Wide);
        }
        let mag = Mag::from_digits(digits).ok_or(NumErr::Wide)?;
        Ok(Dec { neg, mag, exp: trail as i64 - frac.len() as i64 })
    }

    /// The canonical text (3.1), with no length limit.
    pub(super) fn to_text(self) -> String {
        if self.is_zero() {
            return "0".to_string();
        }
        let digits = self.mag.to_digits();
        let mut s = String::new();
        if self.neg {
            s.push('-');
        }
        if self.exp >= 0 {
            s.push_str(&digits);
            s.extend(core::iter::repeat_n('0', self.exp as usize));
        } else {
            let frac = (-self.exp) as usize;
            if digits.len() > frac {
                s.push_str(&digits[..digits.len() - frac]);
                s.push('.');
                s.push_str(&digits[digits.len() - frac..]);
            } else {
                s.push_str("0.");
                s.extend(core::iter::repeat_n('0', frac - digits.len()));
                s.push_str(&digits);
            }
        }
        s
    }

    pub(super) fn abs(&self) -> Dec {
        Dec { neg: false, ..*self }
    }

    pub(super) fn negated(&self) -> Dec {
        if self.is_zero() {
            *self
        } else {
            Dec { neg: !self.neg, ..*self }
        }
    }

    /// The length of the canonical text, sign and point included (E9).
    pub(super) fn text_len(&self) -> usize {
        if self.is_zero() {
            return 1;
        }
        let digits = self.mag.digit_count();
        let sign = usize::from(self.neg);
        if self.exp >= 0 {
            sign.saturating_add(digits).saturating_add(self.exp as usize)
        } else {
            let frac = self.exp.unsigned_abs() as usize;
            if digits > frac {
                sign + digits + 1
            } else {
                sign + 2 + frac
            }
        }
    }

    /// The exponent fits `i16le` (3.1).
    pub(super) fn exp_fits_i16(&self) -> bool {
        (-32768..=32767).contains(&self.exp)
    }

    /// Both magnitudes scaled to the least exponent; `None` when one does not fit.
    pub(super) fn align(a: &Dec, b: &Dec) -> Option<(Mag, Mag, i64)> {
        let e = a.exp.min(b.exp);
        Some((a.mag.mul_pow10((a.exp - e) as u64)?, b.mag.mul_pow10((b.exp - e) as u64)?, e))
    }

    /// `a + b`, exactly; `None` when it does not fit the type.
    pub(super) fn add(&self, o: &Dec) -> Option<Dec> {
        self.add_unbounded(o).filter(|d| d.text_len() <= MAX_TEXT)
    }

    fn add_unbounded(&self, o: &Dec) -> Option<Dec> {
        if self.is_zero() {
            return Some(*o);
        }
        if o.is_zero() {
            return Some(*self);
        }
        let (ma, mb, e) = Dec::align(self, o)?;
        if self.neg == o.neg {
            return Some(Dec::normalised(self.neg, ma.checked_add(&mb)?, e));
        }
        Some(match ma.cmp_mag(&mb) {
            Ordering::Equal => Dec::ZERO,
            Ordering::Greater => Dec::normalised(self.neg, ma.wrapping_sub(&mb), e),
            Ordering::Less => Dec::normalised(o.neg, mb.wrapping_sub(&ma), e),
        })
    }

    pub(super) fn sub(&self, o: &Dec) -> Option<Dec> {
        self.add(&o.negated())
    }

    /// Compares magnitudes. The adjusted exponents decide unless they are equal, and then the
    /// alignment is as wide as the wider coefficient, so it fits.
    pub(super) fn cmp_abs(&self, o: &Dec) -> Ordering {
        match (self.is_zero(), o.is_zero()) {
            (true, true) => return Ordering::Equal,
            (true, false) => return Ordering::Less,
            (false, true) => return Ordering::Greater,
            _ => {}
        }
        let adj = |d: &Dec| d.exp + d.mag.digit_count() as i64;
        match adj(self).cmp(&adj(o)) {
            Ordering::Equal => match Dec::align(self, o) {
                Some((a, b, _)) => a.cmp_mag(&b),
                None => Ordering::Equal,
            },
            other => other,
        }
    }

    pub(super) fn cmp_signed(&self, o: &Dec) -> Ordering {
        match (self.neg, o.neg) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => self.cmp_abs(o),
            (true, true) => o.cmp_abs(self),
        }
    }

    /// The integer value as sign and magnitude, for a number with a non-negative exponent.
    pub(super) fn to_integer(self) -> Option<(bool, Mag)> {
        if self.exp < 0 {
            return None;
        }
        Some((self.neg, self.mag.mul_pow10(self.exp as u64)?))
    }

    /// 3.1's encoding of the value. A sum whose exponent does not fit `i16le` is `NumErr::Wide`.
    pub(super) fn encode(&self) -> Result<Vec<u8>, NumErr> {
        const TWO63: u128 = 1 << 63;
        if self.is_zero() {
            return Ok(vec![0x08, 0, 0, 0, 0, 0, 0, 0, 0]);
        }
        if self.exp >= 0 {
            if let Some(v) = self.to_integer().and_then(|(neg, m)| m.to_u128().map(|v| (neg, v))) {
                let (neg, v) = v;
                if (!neg && v < TWO63) || (neg && v <= TWO63) {
                    let mut out = vec![0x08];
                    out.extend(Mag::from_u64(v as u64).twos(8, neg));
                    return Ok(out);
                }
            }
        }
        if self.mag.bit_len() <= 127 && (-128..=127).contains(&self.exp) {
            let mut out = vec![0x01];
            out.extend(self.mag.twos(16, self.neg));
            out.push(self.exp as i8 as u8);
            return Ok(out);
        }
        if !self.exp_fits_i16() {
            return Err(NumErr::Wide);
        }
        let (n, bytes) = minimal_twos(self.neg, &self.mag);
        let mut out = vec![0x02, n as u8];
        out.extend(bytes);
        out.extend((self.exp as i16).to_le_bytes());
        Ok(out)
    }
}
