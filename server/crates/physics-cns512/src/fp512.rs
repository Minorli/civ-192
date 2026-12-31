//! 512-bit arbitrary-precision floating-point arithmetic (`MANTISSA_BITS = 512`).
//!
//! - On Unix targets with the `mpfr-rug` feature enabled (default), wraps `rug::Float`
//!   backed by GNU MPFR at 512 bits of mantissa precision (~154 decimal digits).
//! - On non-Unix targets (e.g., Windows MSVC) or when `--no-default-features` is used,
//!   wraps pure-Rust `astro_float::BigFloat` at 512 bits of mantissa precision so
//!   cross-platform builds never degrade to `f64`.

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Mantissa precision in bits for all internal celestial phase-space integration.
pub const MANTISSA_BITS: u32 = 512;

#[cfg(all(unix, feature = "mpfr-rug", not(all(target_os = "macos", target_arch = "x86_64"))))]
mod backend {
    use super::MANTISSA_BITS;
    use rug::ops::Pow;
    use rug::Float;
    use std::cmp::Ordering;

    /// Significant decimal digits for lossless 512-bit binary round-trip:
    /// ceil(512 * log10(2)) + 1 = 156; we emit 165 significant digits.
    const EXACT_DEC_DIGITS: usize = 165;

    #[derive(Clone, Debug)]
    pub struct Inner(Float);

    impl Inner {
        #[inline]
        pub fn zero() -> Self {
            Self(Float::with_val(MANTISSA_BITS, 0))
        }

        #[inline]
        pub fn one() -> Self {
            Self(Float::with_val(MANTISSA_BITS, 1))
        }

        #[inline]
        pub fn from_f64(v: f64) -> Self {
            Self(Float::with_val(MANTISSA_BITS, v))
        }

        #[inline]
        pub fn from_i64(v: i64) -> Self {
            Self(Float::with_val(MANTISSA_BITS, v))
        }

        #[inline]
        pub fn from_u64(v: u64) -> Self {
            Self(Float::with_val(MANTISSA_BITS, v))
        }

        pub fn from_str_dec(s: &str) -> Result<Self, String> {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                return Err("empty decimal string".to_string());
            }
            let parsed = Float::parse(trimmed)
                .map_err(|e| format!("failed to parse 512-bit decimal '{trimmed}': {e}"))?;
            let val = Float::with_val(MANTISSA_BITS, parsed);
            if !val.is_finite() {
                return Err(format!("non-finite 512-bit value from '{trimmed}'"));
            }
            Ok(Self(val))
        }

        pub fn to_string_exact(&self) -> String {
            if self.0.is_zero() {
                "0".to_string()
            } else {
                self.0.to_string_radix(10, Some(EXACT_DEC_DIGITS))
            }
        }

        #[inline]
        pub fn to_f64(&self) -> f64 {
            self.0.to_f64()
        }

        #[inline]
        pub fn is_finite(&self) -> bool {
            self.0.is_finite()
        }

        #[inline]
        pub fn is_zero(&self) -> bool {
            self.0.is_zero()
        }

        #[inline]
        pub fn is_sign_negative(&self) -> bool {
            self.0.is_sign_negative() && !self.0.is_zero()
        }

        #[inline]
        pub fn add(&self, rhs: &Self) -> Self {
            Self(Float::with_val(MANTISSA_BITS, &self.0 + &rhs.0))
        }

        #[inline]
        pub fn sub(&self, rhs: &Self) -> Self {
            Self(Float::with_val(MANTISSA_BITS, &self.0 - &rhs.0))
        }

        #[inline]
        pub fn mul(&self, rhs: &Self) -> Self {
            Self(Float::with_val(MANTISSA_BITS, &self.0 * &rhs.0))
        }

        #[inline]
        pub fn div(&self, rhs: &Self) -> Self {
            Self(Float::with_val(MANTISSA_BITS, &self.0 / &rhs.0))
        }

        #[inline]
        pub fn neg(&self) -> Self {
            Self(Float::with_val(MANTISSA_BITS, -&self.0))
        }

        #[inline]
        pub fn abs(&self) -> Self {
            Self(Float::with_val(MANTISSA_BITS, self.0.abs_ref()))
        }

        #[inline]
        pub fn sqrt(&self) -> Self {
            Self(Float::with_val(MANTISSA_BITS, self.0.sqrt_ref()))
        }

        #[inline]
        pub fn sin(&self) -> Self {
            Self(Float::with_val(MANTISSA_BITS, self.0.sin_ref()))
        }

        #[inline]
        pub fn cos(&self) -> Self {
            Self(Float::with_val(MANTISSA_BITS, self.0.cos_ref()))
        }

        #[inline]
        pub fn asin(&self) -> Self {
            Self(Float::with_val(MANTISSA_BITS, self.0.asin_ref()))
        }

        #[inline]
        pub fn acos(&self) -> Self {
            Self(Float::with_val(MANTISSA_BITS, self.0.acos_ref()))
        }

        #[inline]
        pub fn atan2(&self, x: &Self) -> Self {
            Self(self.0.clone().atan2(&x.0))
        }

        #[inline]
        pub fn ln(&self) -> Self {
            Self(Float::with_val(MANTISSA_BITS, self.0.ln_ref()))
        }

        #[inline]
        pub fn exp(&self) -> Self {
            Self(Float::with_val(MANTISSA_BITS, self.0.exp_ref()))
        }

        #[inline]
        pub fn powi(&self, n: i32) -> Self {
            Self(Float::with_val(MANTISSA_BITS, (&self.0).pow(n)))
        }

        #[inline]
        pub fn pi() -> Self {
            Self(Float::with_val(MANTISSA_BITS, rug::float::Constant::Pi))
        }

        #[inline]
        pub fn partial_cmp_inner(&self, other: &Self) -> Option<Ordering> {
            self.0.partial_cmp(&other.0)
        }

        #[inline]
        pub fn eq_inner(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }
}

#[cfg(not(all(unix, feature = "mpfr-rug", not(all(target_os = "macos", target_arch = "x86_64")))))]
mod backend {
    use super::MANTISSA_BITS;
    use astro_float::{BigFloat, Consts, Radix, RoundingMode};
    use std::cell::RefCell;
    use std::cmp::Ordering;

    const PREC: usize = MANTISSA_BITS as usize;
    const RM: RoundingMode = RoundingMode::ToEven;

    thread_local! {
        static CONSTS_CACHE: RefCell<Consts> = RefCell::new(
            Consts::new().expect("astro-float constants cache initialization")
        );
    }

    fn with_consts<R>(f: impl FnOnce(&mut Consts) -> R) -> R {
        CONSTS_CACHE.with(|cell| f(&mut cell.borrow_mut()))
    }

    #[derive(Clone, Debug)]
    pub struct Inner(BigFloat);

    impl Inner {
        #[inline]
        pub fn zero() -> Self {
            Self(BigFloat::from_u8(0, PREC))
        }

        #[inline]
        pub fn one() -> Self {
            Self(BigFloat::from_u8(1, PREC))
        }

        #[inline]
        pub fn from_f64(v: f64) -> Self {
            Self(BigFloat::from_f64(v, PREC))
        }

        #[inline]
        pub fn from_i64(v: i64) -> Self {
            Self(BigFloat::from_i64(v, PREC))
        }

        #[inline]
        pub fn from_u64(v: u64) -> Self {
            Self(BigFloat::from_u64(v, PREC))
        }

        pub fn from_str_dec(s: &str) -> Result<Self, String> {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                return Err("empty decimal string".to_string());
            }
            let val = with_consts(|cc| BigFloat::parse(trimmed, Radix::Dec, PREC, RM, cc));
            if val.is_nan() || val.is_inf() {
                return Err(format!("failed to parse 512-bit decimal '{trimmed}'"));
            }
            Ok(Self(val))
        }

        pub fn to_string_exact(&self) -> String {
            if self.0.is_zero() {
                return "0".to_string();
            }
            with_consts(|cc| {
                self.0
                    .format(Radix::Dec, RM, cc)
                    .unwrap_or_else(|_| "0".to_string())
            })
        }

        pub fn to_f64(&self) -> f64 {
            if self.0.is_zero() {
                return 0.0;
            }
            if self.0.is_nan() {
                return f64::NAN;
            }
            if self.0.is_inf_pos() {
                return f64::INFINITY;
            }
            if self.0.is_inf_neg() {
                return f64::NEG_INFINITY;
            }
            let s = self.to_string_exact();
            s.parse::<f64>().unwrap_or(0.0)
        }

        #[inline]
        pub fn is_finite(&self) -> bool {
            !self.0.is_nan() && !self.0.is_inf()
        }

        #[inline]
        pub fn is_zero(&self) -> bool {
            self.0.is_zero()
        }

        #[inline]
        pub fn is_sign_negative(&self) -> bool {
            self.0.is_negative() && !self.0.is_zero()
        }

        #[inline]
        pub fn add(&self, rhs: &Self) -> Self {
            Self(self.0.add(&rhs.0, PREC, RM))
        }

        #[inline]
        pub fn sub(&self, rhs: &Self) -> Self {
            Self(self.0.sub(&rhs.0, PREC, RM))
        }

        #[inline]
        pub fn mul(&self, rhs: &Self) -> Self {
            Self(self.0.mul(&rhs.0, PREC, RM))
        }

        #[inline]
        pub fn div(&self, rhs: &Self) -> Self {
            Self(self.0.div(&rhs.0, PREC, RM))
        }

        #[inline]
        pub fn neg(&self) -> Self {
            Self(self.0.neg())
        }

        #[inline]
        pub fn abs(&self) -> Self {
            Self(self.0.abs())
        }

        #[inline]
        pub fn sqrt(&self) -> Self {
            Self(self.0.sqrt(PREC, RM))
        }

        #[inline]
        pub fn sin(&self) -> Self {
            Self(with_consts(|cc| self.0.sin(PREC, RM, cc)))
        }

        #[inline]
        pub fn cos(&self) -> Self {
            Self(with_consts(|cc| self.0.cos(PREC, RM, cc)))
        }

        #[inline]
        pub fn asin(&self) -> Self {
            Self(with_consts(|cc| self.0.asin(PREC, RM, cc)))
        }

        #[inline]
        pub fn acos(&self) -> Self {
            Self(with_consts(|cc| self.0.acos(PREC, RM, cc)))
        }

        pub fn atan2(&self, x: &Self) -> Self {
            let pi = Self::pi();
            let half_pi = pi.div(&Self::from_u64(2));
            if x.is_zero() {
                if self.is_zero() {
                    return Self::zero();
                }
                return if self.is_sign_negative() {
                    half_pi.neg()
                } else {
                    half_pi
                };
            }
            let ratio = self.div(x);
            let base = Self(with_consts(|cc| ratio.0.atan(PREC, RM, cc)));
            if x.is_sign_negative() {
                if self.is_sign_negative() {
                    base.sub(&pi)
                } else {
                    base.add(&pi)
                }
            } else {
                base
            }
        }

        #[inline]
        pub fn ln(&self) -> Self {
            Self(with_consts(|cc| self.0.ln(PREC, RM, cc)))
        }

        #[inline]
        pub fn exp(&self) -> Self {
            Self(with_consts(|cc| self.0.exp(PREC, RM, cc)))
        }

        pub fn powi(&self, n: i32) -> Self {
            if n == 0 {
                return Self::one();
            }
            if n < 0 {
                let pos = self.0.powi(n.unsigned_abs() as usize, PREC, RM);
                return Self(Self::one().0.div(&pos, PREC, RM));
            }
            Self(self.0.powi(n as usize, PREC, RM))
        }

        #[inline]
        pub fn pi() -> Self {
            Self(with_consts(|cc| cc.pi(PREC, RM)))
        }

        #[inline]
        pub fn partial_cmp_inner(&self, other: &Self) -> Option<Ordering> {
            self.0.cmp(&other.0).map(|c| {
                if c < 0 {
                    Ordering::Less
                } else if c > 0 {
                    Ordering::Greater
                } else {
                    Ordering::Equal
                }
            })
        }

        #[inline]
        pub fn eq_inner(&self, other: &Self) -> bool {
            self.partial_cmp_inner(other) == Some(Ordering::Equal)
        }
    }
}

/// 512-bit arbitrary-precision floating-point scalar.
#[derive(Clone, Debug)]
pub struct Fp512(backend::Inner);

impl Fp512 {
    #[inline]
    pub fn zero() -> Self {
        Self(backend::Inner::zero())
    }

    #[inline]
    pub fn one() -> Self {
        Self(backend::Inner::one())
    }

    #[inline]
    pub fn from_f64(v: f64) -> Self {
        Self(backend::Inner::from_f64(v))
    }

    #[inline]
    pub fn from_i64(v: i64) -> Self {
        Self(backend::Inner::from_i64(v))
    }

    #[inline]
    pub fn from_u64(v: u64) -> Self {
        Self(backend::Inner::from_u64(v))
    }

    #[inline]
    pub fn from_str_dec(s: &str) -> Result<Self, String> {
        backend::Inner::from_str_dec(s).map(Self)
    }

    #[inline]
    pub fn to_string_exact(&self) -> String {
        self.0.to_string_exact()
    }

    #[inline]
    pub fn to_f64(&self) -> f64 {
        self.0.to_f64()
    }

    #[inline]
    pub fn is_finite(&self) -> bool {
        self.0.is_finite()
    }

    #[inline]
    pub fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    #[inline]
    pub fn is_sign_negative(&self) -> bool {
        self.0.is_sign_negative()
    }

    #[inline]
    pub fn abs(&self) -> Self {
        Self(self.0.abs())
    }

    #[inline]
    pub fn sqrt(&self) -> Self {
        Self(self.0.sqrt())
    }

    #[inline]
    pub fn sin(&self) -> Self {
        Self(self.0.sin())
    }

    #[inline]
    pub fn cos(&self) -> Self {
        Self(self.0.cos())
    }

    #[inline]
    pub fn asin(&self) -> Self {
        Self(self.0.asin())
    }

    #[inline]
    pub fn acos(&self) -> Self {
        Self(self.0.acos())
    }

    #[inline]
    pub fn atan2(&self, x: &Self) -> Self {
        Self(self.0.atan2(&x.0))
    }

    #[inline]
    pub fn ln(&self) -> Self {
        Self(self.0.ln())
    }

    #[inline]
    pub fn exp(&self) -> Self {
        Self(self.0.exp())
    }

    #[inline]
    pub fn powi(&self, n: i32) -> Self {
        Self(self.0.powi(n))
    }

    #[inline]
    pub fn pi() -> Self {
        Self(backend::Inner::pi())
    }

    #[inline]
    pub fn two_pi() -> Self {
        &Self::pi() * &Self::from_u64(2)
    }

    #[inline]
    pub fn max(&self, other: &Self) -> Self {
        if self >= other {
            self.clone()
        } else {
            other.clone()
        }
    }

    #[inline]
    pub fn min(&self, other: &Self) -> Self {
        if self <= other {
            self.clone()
        } else {
            other.clone()
        }
    }

    #[inline]
    pub fn clamp(&self, lo: &Self, hi: &Self) -> Self {
        self.max(lo).min(hi)
    }
}

impl PartialEq for Fp512 {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_inner(&other.0)
    }
}

impl PartialOrd for Fp512 {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.partial_cmp_inner(&other.0)
    }
}

impl fmt::Display for Fp512 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_string_exact())
    }
}

impl Add<&Fp512> for &Fp512 {
    type Output = Fp512;
    #[inline]
    fn add(self, rhs: &Fp512) -> Fp512 {
        Fp512(self.0.add(&rhs.0))
    }
}

impl Add<Fp512> for Fp512 {
    type Output = Fp512;
    #[inline]
    fn add(self, rhs: Fp512) -> Fp512 {
        &self + &rhs
    }
}

impl Sub<&Fp512> for &Fp512 {
    type Output = Fp512;
    #[inline]
    fn sub(self, rhs: &Fp512) -> Fp512 {
        Fp512(self.0.sub(&rhs.0))
    }
}

impl Sub<Fp512> for Fp512 {
    type Output = Fp512;
    #[inline]
    fn sub(self, rhs: Fp512) -> Fp512 {
        &self - &rhs
    }
}

impl Mul<&Fp512> for &Fp512 {
    type Output = Fp512;
    #[inline]
    fn mul(self, rhs: &Fp512) -> Fp512 {
        Fp512(self.0.mul(&rhs.0))
    }
}

impl Mul<Fp512> for Fp512 {
    type Output = Fp512;
    #[inline]
    fn mul(self, rhs: Fp512) -> Fp512 {
        &self * &rhs
    }
}

impl Div<&Fp512> for &Fp512 {
    type Output = Fp512;
    #[inline]
    fn div(self, rhs: &Fp512) -> Fp512 {
        Fp512(self.0.div(&rhs.0))
    }
}

impl Div<Fp512> for Fp512 {
    type Output = Fp512;
    #[inline]
    fn div(self, rhs: Fp512) -> Fp512 {
        &self / &rhs
    }
}

impl Neg for &Fp512 {
    type Output = Fp512;
    #[inline]
    fn neg(self) -> Fp512 {
        Fp512(self.0.neg())
    }
}

impl Neg for Fp512 {
    type Output = Fp512;
    #[inline]
    fn neg(self) -> Fp512 {
        -&self
    }
}

/// 3D Cartesian vector in full 512-bit precision.
#[derive(Clone, Debug, PartialEq)]
pub struct Vec3 {
    pub x: Fp512,
    pub y: Fp512,
    pub z: Fp512,
}

impl Vec3 {
    #[inline]
    pub fn zero() -> Self {
        Self {
            x: Fp512::zero(),
            y: Fp512::zero(),
            z: Fp512::zero(),
        }
    }

    #[inline]
    pub fn new(x: Fp512, y: Fp512, z: Fp512) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn add(&self, rhs: &Self) -> Self {
        Self {
            x: &self.x + &rhs.x,
            y: &self.y + &rhs.y,
            z: &self.z + &rhs.z,
        }
    }

    #[inline]
    pub fn sub(&self, rhs: &Self) -> Self {
        Self {
            x: &self.x - &rhs.x,
            y: &self.y - &rhs.y,
            z: &self.z - &rhs.z,
        }
    }

    #[inline]
    pub fn scale(&self, s: &Fp512) -> Self {
        Self {
            x: &self.x * s,
            y: &self.y * s,
            z: &self.z * s,
        }
    }

    #[inline]
    pub fn add_scaled(&self, rhs: &Self, s: &Fp512) -> Self {
        Self {
            x: &self.x + &(&rhs.x * s),
            y: &self.y + &(&rhs.y * s),
            z: &self.z + &(&rhs.z * s),
        }
    }

    #[inline]
    pub fn dot(&self, rhs: &Self) -> Fp512 {
        &(&(&self.x * &rhs.x) + &(&self.y * &rhs.y)) + &(&self.z * &rhs.z)
    }

    #[inline]
    pub fn cross(&self, rhs: &Self) -> Self {
        Self {
            x: &(&self.y * &rhs.z) - &(&self.z * &rhs.y),
            y: &(&self.z * &rhs.x) - &(&self.x * &rhs.z),
            z: &(&self.x * &rhs.y) - &(&self.y * &rhs.x),
        }
    }

    #[inline]
    pub fn norm_sq(&self) -> Fp512 {
        self.dot(self)
    }

    #[inline]
    pub fn norm(&self) -> Fp512 {
        self.norm_sq().sqrt()
    }

    #[inline]
    pub fn max_abs(&self) -> Fp512 {
        self.x.abs().max(&self.y.abs()).max(&self.z.abs())
    }

    #[inline]
    pub fn normalize(&self) -> Option<Self> {
        let n = self.norm();
        if n.is_zero() || !n.is_finite() {
            None
        } else {
            let inv = &Fp512::one() / &n;
            Some(self.scale(&inv))
        }
    }

    #[inline]
    pub fn is_finite(&self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    #[inline]
    pub fn to_strings_exact(&self) -> [String; 3] {
        [
            self.x.to_string_exact(),
            self.y.to_string_exact(),
            self.z.to_string_exact(),
        ]
    }

    pub fn from_strings_exact(arr: &[String; 3]) -> Result<Self, String> {
        Ok(Self {
            x: Fp512::from_str_dec(&arr[0])?,
            y: Fp512::from_str_dec(&arr[1])?,
            z: Fp512::from_str_dec(&arr[2])?,
        })
    }
}
