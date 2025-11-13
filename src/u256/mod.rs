use crate::u256::traits::IntoU256;

mod tests;
mod traits;
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct U256 {
    left: u128,
    right: u128,
}

impl U256 {
    /// The largest value that can be represented by this integer type
    pub const MAX: U256 = U256 {
        left: u128::MAX,
        right: u128::MAX,
    };

    /// Zero.
    pub const ZERO: U256 = U256 { left: 0, right: 0 };

    ///The smallest value that can be represented by this integer type
    pub const MIN: U256 = U256 { left: 0, right: 0 };

    pub fn checked_add(&self, other: &Self) -> Option<U256> {
        let added_right = self.right.overflowing_add(other.right);
        let added_left = self.left.overflowing_add(other.left);
        if added_left.1 {
            return None;
        } else if added_right.1 {
            let added_carry = added_left.0.overflowing_add(1);
            if added_carry.1 {
                return None;
            }
            Some(U256 {
                left: added_carry.0,
                right: added_right.0,
            })
        } else {
            Some(U256 {
                left: added_left.0,
                right: added_right.0,
            })
        }
    }

    pub fn shl(self, shift: u8) -> U256 {
        if shift == 0 {
            return self;
        }
        if shift > 127 {
            return U256 {
                left: self.right << (shift - 128),
                right: 0,
            };
        }
        U256 {
            left: (self.left << (shift as u128)) + (self.right >> 128 - shift as u128),
            right: self.right << shift,
        }
    }
    pub fn shr(self, shift: u8) -> U256 {
        if shift == 0 {
            self
        } else if shift < 128 {
            let leftpart = self.right >> shift;
            let rightpart = self.left << (128 - shift);
            U256 {
                left: self.left >> shift,
                right: leftpart + rightpart,
            }
        } else {
            U256 {
                left: 0,
                right: self.left >> (shift - 128),
            }
        }
    }
    pub fn from(left: u128, right: u128) -> U256 {
        U256 { left, right }
    }
    pub fn from_hex(h: &str) -> Option<Self> {
        if h.len() > 64 {
            return None;
        } else if h.is_empty() {
            return None;
        }
        if h.is_ascii() == false {
            return None;
        }
        for i in h.chars() {
            if i.is_ascii_hexdigit() == false {
                return None;
            }
        }
        if h.len() <= 32 {
            return Some(U256 {
                left: 0,
                right: u128_from_hex(h),
            });
        } else {
            let left = u128_from_hex(&h[..h.len() - 32]);
            let right = u128_from_hex(&h[h.len() - 32..]);
            return Some(U256 { right, left });
        };
    }
    pub fn checked_sub(&self, other: &Self) -> Option<U256> {
        let sub_left = self.left.overflowing_sub(other.left);

        let sub_right = self.right.overflowing_sub(other.right);
        if sub_left.1 {
            return None;
        } else if sub_right.1 {
            let sub_carry = sub_left.0.overflowing_sub(1);
            if sub_carry.1 {
                return None;
            }
            return Some(U256 {
                left: sub_carry.0,
                right: sub_right.0,
            });
        } else {
            return Some(U256 {
                left: sub_left.0,
                right: sub_right.0,
            });
        }
    }

    fn is_larger(self, other: U256) -> bool {
        if self.left > other.left {
            true
        } else if self.right > other.right && self.left == other.left {
            true
        } else {
            false
        }
    }
    fn u128_mul_u256(x: u128, y: u128) -> U256 {
        let (x1, x0) = split_u128(x);
        let (y1, y0) = split_u128(y);
        let x0y1 = (x0 as u128) * (y1 as u128);
        let x1y0 = (y0 as u128) * (x1 as u128);

        let z0 = (x0 as u128) * (y0 as u128);
        let z1 = (x1y0.into_u256() + x0y1.into_u256()).expect("Cannot overflow!");
        let z2 = (x1 as u128) * (y1 as u128);

        let z1_shifted = z1 << 64;

        let sum1 = (U256 { left: z2, right: 0 } + z1_shifted).unwrap();
        let sum2 = (sum1 + U256 { left: 0, right: z0 }).unwrap();
        return sum2;
    }

    pub fn checked_mul(self, other: U256) -> Option<U256> {
        let x0 = self.right;
        let x1 = self.left;
        let y0 = other.right;
        let y1 = other.left;
        let x0y1 = U256::u128_mul_u256(x0, y1);
        let x1y0 = U256::u128_mul_u256(y0, x1);
        let z0 = U256::u128_mul_u256(x0, y0);
        let z1 = (x0y1).checked_add(&(x1y0))?;
        if z1.left != 0 {
            return None;
        }
        let z1 = z1 << 128;
        let z2 = U256::u128_mul_u256(x1, y1);
        if z2 != U256::ZERO {
            return None;
        }

        let sum = z1 + z0;
        println!("x0: {:x?}", x0);
        println!("x1: {:x?}", x1);
        println!("y0: {:x?}", y0);
        println!("y1: {:x?}", y1);
        println!("x0y1: {:x?}", x0y1);
        println!("x1y0: {:x?}", x1y0);
        println!("z0: {:x?}", z0);
        println!("z1: {:x?}", z1);
        println!("z2: {:x?}", z2);
        println!("sum: {:x?}\n", sum);

        return sum;
    }
}

fn split_u128(u128: u128) -> (u64, u64) {
    ((u128 >> 64) as u64, u128 as u64)
}

fn u128_from_hex(s: &str) -> u128 {
    if s.len() > 32 {
        panic!("Length must be less than 32!")
    }
    let mut result = 0u128;

    for i in s.chars() {
        result *= 16;
        if i == '0' {
            result = result
        } else if i == '1' {
            result += 1
        } else if i == '2' {
            result += 2
        } else if i == '3' {
            result += 3
        } else if i == '4' {
            result += 4
        } else if i == '5' {
            result += 5
        } else if i == '6' {
            result += 6
        } else if i == '7' {
            result += 7
        } else if i == '8' {
            result += 8
        } else if i == '9' {
            result += 9
        } else if i == 'a' || i == 'A' {
            result += 10
        } else if i == 'b' || i == 'B' {
            result += 11
        } else if i == 'c' || i == 'C' {
            result += 12
        } else if i == 'd' || i == 'D' {
            result += 13
        } else if i == 'e' || i == 'E' {
            result += 14
        } else if i == 'f' || i == 'F' {
            result += 15
        } else {
            panic!("NaN!")
        }
    }
    result
}
impl<T: traits::IntoU256> std::ops::Add<T> for U256 {
    type Output = Option<U256>;

    fn add(self, rhs: T) -> Self::Output {
        U256::checked_add(&self, &rhs.into_u256())
    }
}

impl<T: crate::u256::traits::IntoU256> std::ops::Sub<T> for U256 {
    type Output = Option<U256>;

    fn sub(self, rhs: T) -> Self::Output {
        U256::checked_sub(&self, &rhs.into_u256())
    }
}
impl Ord for U256 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.is_larger(*other) {
            return std::cmp::Ordering::Greater;
        } else if self == other {
            return std::cmp::Ordering::Equal;
        } else {
            return std::cmp::Ordering::Less;
        }
    }
}

impl PartialOrd for U256 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::ops::Shl<u8> for U256 {
    type Output = U256;
    fn shl(self, rhs: u8) -> Self::Output {
        self.shl(rhs)
    }
}
impl std::ops::Shr<u8> for U256 {
    type Output = U256;
    fn shr(self, rhs: u8) -> Self::Output {
        self.shr(rhs)
    }
}

impl std::ops::Mul for U256 {
    type Output = Option<U256>;

    fn mul(self, other: U256) -> Self::Output {
        self.checked_mul(other)
    }
}
