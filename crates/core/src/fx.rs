//! Fixed-point numbers, the one number type of a simulation's positions,
//! speeds and sizes (ADR-0191, ADR-0003 §3): [`Fixed<F>`], an `i32` with
//! `F` fraction bits, and [`Fx`], `Fixed<8>`, whose unit is 1/256 of a
//! pixel. With them, [`FxVec2`] and [`FxRect`], and the integer
//! algorithms written once in [`int`].
//!
//! No float anywhere: every platform, the web and the Playdate included,
//! gives the same bits, so a record replays and a save loads the same.
//!
//! # Rounding and saturation
//!
//! - Products and quotients are worked in `i64` and **round toward
//!   negative infinity** (the floor), as `>>` and `div_euclid` by a
//!   positive divisor do. So do [`Fixed::from_ratio`] and
//!   [`Fixed::convert`] to fewer fraction bits.
//! - A result outside `i32` **saturates** at [`Fixed::MIN`] or
//!   [`Fixed::MAX`]: `+`, `-`, unary `-`, `*`, `/`, [`Fixed::abs`],
//!   [`Fixed::from_int`] and the conversions. A position that runs off
//!   the end stays at the end instead of jumping to the other side.
//!   [`Fixed::wrapping_add`] wraps instead, and [`Fixed::checked_mul`] and
//!   [`Fixed::checked_div`] say `None`.
//! - Division by zero panics, as integer division does;
//!   [`Fixed::checked_div`] returns `None`.
//!
//! ```
//! use shuyi_core::Fx;
//!
//! let speed = Fx::from_ratio(3, 2); // 1.5 px a step
//! let x = Fx::from_px(10) + speed * Fx::from_int(4);
//! assert_eq!(x, Fx::from_px(16));
//! assert_eq!(Fx::from_raw(-1) * Fx::from_ratio(1, 2), Fx::from_raw(-1)); // the floor
//! assert_eq!(Fx::MAX + Fx::ONE, Fx::MAX); // saturates
//! assert_eq!(Fx::from_int(2).sqrt(), Fx::from_raw(362)); // 1.414…, floored
//! ```

use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use serde::{Deserialize, Serialize};

use crate::ease::Lerp;

pub mod int;
mod rect;
mod vec2;

pub use rect::FxRect;
pub use vec2::FxVec2;

/// A fixed-point number: an `i32` counting 1/2^`F`, for `F` from 0 to 30
/// ([module docs](self) for its rounding and saturation). It serializes as
/// its raw `i32`.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
#[repr(transparent)]
pub struct Fixed<const F: u32>(i32);

/// The engine's fixed-point number: 8 fraction bits, 1/256 of a pixel,
/// from −8,388,608 to 8,388,607.996 px.
pub type Fx = Fixed<8>;

/// `v` clamped into `i32`.
#[allow(clippy::cast_possible_truncation)]
const fn saturate(v: i64) -> i32 {
    if v > i32::MAX as i64 {
        i32::MAX
    } else if v < i32::MIN as i64 {
        i32::MIN
    } else {
        v as i32
    }
}

/// `n / d` rounded toward negative infinity. Panics if `d` is 0.
pub(crate) const fn floor_div(n: i64, d: i64) -> i64 {
    let q = n / d;
    if n % d != 0 && ((n < 0) != (d < 0)) {
        q - 1
    } else {
        q
    }
}

impl<const F: u32> Fixed<F> {
    /// 0.
    pub const ZERO: Self = Fixed(0);
    /// 1.
    pub const ONE: Self = Fixed(1 << F);
    /// The least value, `i32::MIN` raw.
    pub const MIN: Self = Fixed(i32::MIN);
    /// The greatest value, `i32::MAX` raw.
    pub const MAX: Self = Fixed(i32::MAX);

    /// The value of `raw` steps of 1/2^`F`.
    #[must_use]
    pub const fn from_raw(raw: i32) -> Self {
        Fixed(raw)
    }

    /// Its count of 1/2^`F`, its raw `i32`.
    #[must_use]
    pub const fn raw(self) -> i32 {
        self.0
    }

    /// The whole number `n`, saturating.
    #[must_use]
    pub const fn from_int(n: i32) -> Self {
        Fixed(saturate((n as i64) << F))
    }

    /// `n / d`, rounded toward negative infinity, saturating. Panics if
    /// `d` is 0.
    #[must_use]
    pub const fn from_ratio(n: i32, d: i32) -> Self {
        Fixed(saturate(floor_div((n as i64) << F, d as i64)))
    }

    /// The greatest whole number not above it.
    #[must_use]
    pub const fn floor(self) -> Self {
        Fixed((self.0 >> F) << F)
    }

    /// The least whole number not below it; the greatest whole number
    /// that fits if that is past [`MAX`](Self::MAX).
    #[must_use]
    pub const fn ceil(self) -> Self {
        Self::whole_at_most((self.0 as i64 + (1 << F) - 1) >> F)
    }

    /// The nearest whole number, halves up; the greatest whole number
    /// that fits if that is past [`MAX`](Self::MAX).
    #[must_use]
    pub const fn round(self) -> Self {
        Self::whole_at_most((self.0 as i64 + ((1 << F) >> 1)) >> F)
    }

    /// The whole number `n`, or the greatest that fits.
    const fn whole_at_most(n: i64) -> Self {
        let most = (i32::MAX >> F) as i64;
        Fixed(saturate((if n > most { most } else { n }) << F))
    }

    /// Its absolute value; [`MAX`](Self::MAX) for [`MIN`](Self::MIN).
    #[must_use]
    pub const fn abs(self) -> Self {
        Fixed(self.0.saturating_abs())
    }

    /// The lesser of the two.
    #[must_use]
    pub const fn min(self, other: Self) -> Self {
        if other.0 < self.0 { other } else { self }
    }

    /// The greater of the two.
    #[must_use]
    pub const fn max(self, other: Self) -> Self {
        if other.0 > self.0 { other } else { self }
    }

    /// It kept within `lo..=hi`: `lo` below it, `hi` above it (`hi` when
    /// `lo` is above `hi`).
    #[must_use]
    pub const fn clamp(self, lo: Self, hi: Self) -> Self {
        if self.0 > hi.0 {
            hi
        } else if self.0 < lo.0 {
            lo
        } else {
            self
        }
    }

    /// The same value with `G` fraction bits: rounded toward negative
    /// infinity when `G` is less than `F`, saturating when `G` is more.
    #[must_use]
    pub const fn convert<const G: u32>(self) -> Fixed<G> {
        if G >= F {
            Fixed(saturate((self.0 as i64) << (G - F)))
        } else {
            Fixed(self.0 >> (F - G))
        }
    }

    /// The sum, saturating: the same as `+`.
    #[must_use]
    pub const fn saturating_add(self, rhs: Self) -> Self {
        Fixed(self.0.saturating_add(rhs.0))
    }

    /// The sum, wrapping around past [`MAX`](Self::MAX) and
    /// [`MIN`](Self::MIN), as `i32::wrapping_add` does.
    #[must_use]
    pub const fn wrapping_add(self, rhs: Self) -> Self {
        Fixed(self.0.wrapping_add(rhs.0))
    }

    /// The product rounded toward negative infinity, saturating: the same
    /// as `*`.
    #[must_use]
    pub const fn saturating_mul(self, rhs: Self) -> Self {
        Fixed(saturate((self.0 as i64 * rhs.0 as i64) >> F))
    }

    /// The quotient rounded toward negative infinity, saturating: the same
    /// as `/`. Panics if `rhs` is 0.
    #[must_use]
    pub const fn saturating_div(self, rhs: Self) -> Self {
        Fixed(saturate(floor_div((self.0 as i64) << F, rhs.0 as i64)))
    }

    /// The product rounded toward negative infinity, or `None` where it
    /// doesn't fit (where `*` saturates).
    #[must_use]
    pub const fn checked_mul(self, rhs: Self) -> Option<Self> {
        Self::checked((self.0 as i64 * rhs.0 as i64) >> F)
    }

    /// The quotient rounded toward negative infinity, or `None` where it
    /// doesn't fit (where `/` saturates) or `rhs` is 0 (where `/` panics).
    #[must_use]
    pub const fn checked_div(self, rhs: Self) -> Option<Self> {
        if rhs.0 == 0 {
            None
        } else {
            Self::checked(floor_div((self.0 as i64) << F, rhs.0 as i64))
        }
    }

    /// `raw` if it fits.
    #[allow(clippy::cast_possible_truncation)]
    const fn checked(raw: i64) -> Option<Self> {
        if raw > i32::MAX as i64 || raw < i32::MIN as i64 {
            None
        } else {
            Some(Fixed(raw as i32))
        }
    }

    /// Its square root, the floor of the exact root (through
    /// [`int::isqrt_u64`]). A negative value has none, and gives
    /// [`ZERO`](Self::ZERO).
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub const fn sqrt(self) -> Self {
        if self.0 <= 0 {
            return Self::ZERO;
        }
        // √(raw / 2^F) · 2^F = √(raw · 2^F), below 2^31 for F ≤ 30.
        Fixed(int::isqrt_u64((self.0 as u64) << F) as i32)
    }
}

impl Fixed<8> {
    /// `px` whole pixels, saturating.
    #[must_use]
    pub const fn from_px(px: i32) -> Self {
        Self::from_int(px)
    }

    /// The whole pixel it lies in: the floor.
    #[must_use]
    pub const fn floor_px(self) -> i32 {
        self.0 >> 8
    }
}

impl<const F: u32> Add for Fixed<F> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        self.saturating_add(rhs)
    }
}

impl<const F: u32> Sub for Fixed<F> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Fixed(self.0.saturating_sub(rhs.0))
    }
}

impl<const F: u32> Neg for Fixed<F> {
    type Output = Self;
    fn neg(self) -> Self {
        Fixed(self.0.saturating_neg())
    }
}

impl<const F: u32> Mul for Fixed<F> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        self.saturating_mul(rhs)
    }
}

impl<const F: u32> Div for Fixed<F> {
    type Output = Self;
    /// Panics if `rhs` is 0.
    fn div(self, rhs: Self) -> Self {
        self.saturating_div(rhs)
    }
}

macro_rules! assign_ops {
    ($($trait:ident $method:ident $op:tt),*) => {$(
        impl<const F: u32> $trait for Fixed<F> {
            fn $method(&mut self, rhs: Self) {
                *self = *self $op rhs;
            }
        }
    )*};
}

assign_ops!(AddAssign add_assign +, SubAssign sub_assign -, MulAssign mul_assign *, DivAssign div_assign /);

/// As `i32`'s: rounded to the nearest, halves up, so a tween of an [`Fx`]
/// moves as a tween of its raw `i32` does, and hits both ends exactly.
impl<const F: u32> Lerp for Fixed<F> {
    fn mix(from: Self, to: Self, p: i32) -> Self {
        Fixed(i32::mix(from.0, to.0, p))
    }
}

#[cfg(test)]
mod tests;
