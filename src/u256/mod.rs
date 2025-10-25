#[derive(Debug, PartialEq, Eq)]
pub struct U256 {
    left: u128,
    right: u128,
}

impl U256 {
    pub const MAX: U256 = U256 {
        left: u128::MAX,
        right: u128::MAX,
    };
    pub const ZERO: U256 = U256 { left: 0, right: 0 };

    pub const MIN: U256 = U256 { left: 0, right: 0 };

    pub fn checked_add(lhs: &Self, rhs: &Self) -> Option<U256> {
        let added_right = lhs.right.overflowing_add(rhs.right);
        let added_left = lhs.left.overflowing_add(rhs.left);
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

    pub fn from_hex(h: &str) -> Option<Self> {
        let mut u256 = U256 { left: 0, right: 0 };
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
            u256 = U256 {
                left: 0,
                right: U256::u128_from_hex(h),
            }
        } else {
            let left = U256::u128_from_hex(&h[..h.len() - 32]);
            let right = U256::u128_from_hex(&h[h.len() - 32..]);
            u256 = U256 { right, left }
        };
        Some(u256)
    }

    fn u128_from_hex(s: &str) -> u128 {
        if s.len() > 32 {
            panic!("Length must be less than 32!")
        }
        let mut result = 0u128;
        // TODO: fix and clean.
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

    pub fn checked_sub(&self, rhs: &Self) -> Option<U256> {
        let sub_left = self.left.overflowing_sub(rhs.left);
        let sub_right = self.right.overflowing_sub(rhs.right);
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
}

impl std::ops::Add for U256 {
    type Output = Option<U256>;

    fn add(self, rhs: Self) -> Self::Output {
        U256::checked_add(&self, &rhs)
    }
}

impl std::ops::Sub for U256 {
    type Output = Option<U256>;

    fn sub(self, rhs: Self) -> Self::Output {
        U256::checked_sub(&self, &rhs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u256() {
        assert_eq!(
            U256::from_hex("FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF")
                .unwrap(),
            U256::MAX
        );
        assert_eq!(U256::from_hex("0").unwrap(), U256::MIN);
        assert_eq!(U256::from_hex("0").unwrap(), U256::ZERO);
        assert_eq!(
            U256::from_hex("abcdef1234567890").unwrap(),
            U256 {
                left: 0,
                right: 0xabcdef1234567890,
            }
        );
        assert_eq!(
            U256::from_hex("ABCDEF1234567890").unwrap(),
            U256 {
                left: 0,
                right: 0xabcdef1234567890,
            }
        );

        assert_eq!(
            U256::from_hex("3a5d3e4f5bc35ad37f3d5e3af5d3e4c5").unwrap(),
            U256 {
                left: 0,
                right: 0x3a5d3e4f5bc35ad37f3d5e3af5d3e4c5,
            }
        );
        assert_eq!(
            U256::from_hex("73985709834759730975978974098794").unwrap(),
            U256 {
                left: 0,
                right: 0x73985709834759730975978974098794,
            }
        );
        assert_eq!(
            U256::from_hex("deadbeef").unwrap(),
            U256 {
                left: 0,
                right: 0xdeadbeef,
            }
        );
        assert_eq!(
            U256::from_hex("acbfdbcfeacdfbcaefbcedfbcfeabcfc").unwrap(),
            U256 {
                left: 0,
                right: 0xacbfdbcfeacdfbcaefbcedfbcfeabcfc,
            }
        );
        assert_eq!(
            U256::from_hex("72db9472c987b92f7b7d89b9bc987298").unwrap(),
            U256 {
                left: 0,
                right: 0x72db9472c987b92f7b7d89b9bc987298,
            }
        );
        assert_eq!(
            U256::from_hex("068766687698768769f876978f6876f9").unwrap(),
            U256 {
                left: 0,
                right: 0x068766687698768769f876978f6876f9,
            }
        );
        assert_eq!(
            U256::from_hex("23974237846286472639874629864398").unwrap(),
            U256 {
                left: 0,
                right: 0x23974237846286472639874629864398,
            }
        );
    }

    #[test]
    fn too_long_or_invalid_u256() {
        let u256 = U256::from_hex("ufhuhweuhfoiuwhoiufehoiuwhfiuhweou");
        let u256a = U256::from_hex(
            "ffffffffffffffffffffffffffffffff    }
ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        );
        assert_eq!(u256, None);
        assert_eq!(u256a, None)
    }

    #[test]
    fn u128_from_hex_test() {
        let u128 = U256::u128_from_hex("0");
        assert_eq!(u128, 0);
        let u128a = U256::u128_from_hex("ffffffffffffffffffffffffffffffff");
        assert_eq!(u128a, 0xffffffffffffffffffffffffffffffff);
        let u128a = U256::u128_from_hex("37437483790453987597983475098370");
        assert_eq!(u128a, 0x37437483790453987597983475098370);
        let u128a = U256::u128_from_hex("afafab9a7f97ab879");
        assert_eq!(u128a, 0xafafab9a7f97ab879);
        let u128a = U256::u128_from_hex("394793745730985709387459730975");
        assert_eq!(u128a, 0x394793745730985709387459730975);
    }

    #[test]
    #[should_panic]
    fn u128_from_hex_test_invalid_char() {
        let _u128 = U256::u128_from_hex("zyxwvutsrqponmlk");
        let _u128a = U256::u128_from_hex("giwehfiuhwoiuhe");
        let _u128b = U256::u128_from_hex("oieuaoigauywgoi");
    }

    #[test]
    fn overflowing_add_u256() {
        assert_eq!(
            U256::checked_add(
                &U256 {
                    left: 1,
                    right: u128::MAX,
                },
                &U256 {
                    left: u128::MAX,
                    right: 1,
                },
            ),
            None
        );

        assert_eq!(
            U256::checked_add(&U256::MAX, &U256 { left: 0, right: 1 }),
            None
        );
        assert_eq!(
            U256::checked_add(
                &U256 {
                    left: u128::MAX,
                    right: 0,
                },
                &U256 { left: 1, right: 0 },
            ),
            None
        );
        assert_eq!(
            U256::checked_add(
                &U256 {
                    left: u128::MAX,
                    right: u128::MAX,
                },
                &U256 { left: 0, right: 1 },
            ),
            None
        );
    }

    #[test]
    fn corner_add_u256() {
        assert_eq!(
            U256::checked_add(
                &U256 {
                    left: u128::MAX,
                    right: u128::MAX,
                },
                &U256 {
                    left: 0x0,
                    right: 0x0
                }
            )
            .unwrap(),
            U256::MAX
        );

        assert_eq!(
            U256::checked_add(
                &U256 {
                    left: u128::MAX / 2,
                    right: u128::MAX / 2
                },
                &U256 {
                    left: u128::MAX / 2,
                    right: u128::MAX / 2
                }
            )
            .unwrap(),
            U256 {
                left: u128::MAX - 1,
                right: u128::MAX - 1
            }
        );

        assert_eq!(
            U256::checked_add(
                &U256 {
                    left: 999888777666555444333222111000,
                    right: 999888777666555444333222111000,
                },
                &U256 {
                    left: 000111222333444555666777888999,
                    right: 000111222333444555666777888999
                }
            )
            .unwrap(),
            U256 {
                left: 999999999999999999999999999999,
                right: 999999999999999999999999999999
            }
        );

        assert_eq!(
            U256::checked_add(&U256::MIN, &U256::MIN).unwrap(),
            U256::MIN
        )
    }
    #[test]
    fn add_u256() {
        assert_eq!(
            U256::checked_add(
                &U256::from_hex("2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824")
                    .unwrap(),
                &U256::from_hex("b49f425a7e1f9cff3856329ada223f2f9d368f15a00cf48df16ca95986137fe8")
                    .unwrap()
            ),
            U256::from_hex("2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824")
                .unwrap()
                + U256::from_hex(
                    "b49f425a7e1f9cff3856329ada223f2f9d368f15a00cf48df16ca95986137fe8"
                )
                .unwrap()
        );
        assert_eq!(
            U256::checked_add(
                &U256::MAX,
                &U256 {
                    left: u128::MAX,
                    right: 0
                }
            ),
            None
        );
        assert_eq!(
            U256::checked_add(
                &U256::from_hex("5d5b09f6dcb2d53a5fffc60c4ac0d55fabdf556069d6631545f42aa6e3500f2e")
                    .unwrap(),
                &U256::from_hex("b3abe5d8c69b38733ad57ea75e83bcae42bbbbac75e3a5445862ed2f8a2cd677")
                    .unwrap()
            ),
            None
        );

        assert_eq!(
            U256::checked_add(
                &U256::from_hex("457b907281fe171f7297496128e3b8ff71e13d07280d3e9e866c4612a3e8d681")
                    .unwrap(),
                &U256::from_hex("94257ce83fa7cb43d7df3871e8d61444fdb03e8e87776cfb4eea86f3a711623a")
                    .unwrap()
            )
            .unwrap(),
            U256::from_hex("d9a10d5ac1a5e2634a7681d311b9cd446f917b95af84ab99d556cd064afa38bb")
                .unwrap()
        );
    }

    #[test]
    fn corner_sub_u256() {
        assert_eq!(
            U256::checked_sub(&U256::MAX, &U256::MAX).unwrap(),
            U256::ZERO
        );
        assert_eq!(
            U256::checked_sub(&U256::MIN, &U256::MIN).unwrap(),
            U256::ZERO
        );
        assert_eq!(
            U256::checked_sub(&U256::MAX, &U256::ZERO).unwrap(),
            U256::MAX
        );
        assert_eq!(
            U256::checked_sub(
                &U256 {
                    left: u128::MAX,
                    right: 0
                },
                &U256 {
                    left: 0,
                    right: u128::MAX
                }
            )
            .unwrap(),
            U256 {
                left: u128::MAX - 1,
                right: 1
            }
        )
    }

    #[test]
    fn sub_u256() {
        assert_eq!(
            U256::checked_sub(
                &U256::from_hex("1b5759d94094368cfd443019e7ca5ec4074300e544e5ea993a979f5da627261e")
                    .unwrap(),
                &U256::from_hex("94ac89113da81bed1e29cac65f874895afad3c94f5832006f01f159f3fcfbb40")
                    .unwrap()
            ),
            U256::from_hex("1b5759d94094368cfd443019e7ca5ec4074300e544e5ea993a979f5da627261e")
                .unwrap()
                - U256::from_hex(
                    "94ac89113da81bed1e29cac65f874895afad3c94f5832006f01f159f3fcfbb40"
                )
                .unwrap()
        );

        assert_eq!(
            U256::checked_sub(
                &U256::from_hex("1b5759d94094368cfd443019e7ca5ec4074300e544e5ea993a979f5da627261e")
                    .unwrap(),
                &U256::from_hex("94ac89113da81bed1e29cac65f874895afad3c94f5832006f01f159f3fcfbb40")
                    .unwrap()
            ),
            None
        );

        assert_eq!(
            U256::checked_sub(
                &U256::from_hex("dc1d5e489dbdf8a86d7fc04e9b29a491fca1cb21b5be6ecba0fdb1ed173b6b43")
                    .unwrap(),
                &U256::from_hex("9a467f30906dc1b6504683e67a63e117e621b7f941ec3662a0394071a9b9df2d")
                    .unwrap()
            ),
            U256::from_hex("41d6df180d5036f21d393c6820c5c37a1680132873d2386900c4717b6d818c16")
        )
    }
}
