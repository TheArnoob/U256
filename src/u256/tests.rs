#[cfg(test)]
mod tests {
    use crate::u256::*;

    #[test]
    fn u256() {
        assert_eq!(
            U256::from_hex("FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF")
                .unwrap(),
            U256::MAX
        );

        assert_eq!(U256::from_hex("0").unwrap(), U256::ZERO);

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
            "ffffffffffffffffffffffffffffffff    }ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        );
        assert_eq!(u256, None);
        assert_eq!(u256a, None)
    }
    #[test]
    fn u128_from_hex_test() {
        let u128 = u128_from_hex("0");
        assert_eq!(u128, 0);
        let u128a = u128_from_hex("ffffffffffffffffffffffffffffffff");
        assert_eq!(u128a, 0xffffffffffffffffffffffffffffffff);
        let u128a = u128_from_hex("37437483790453987597983475098370");
        assert_eq!(u128a, 0x37437483790453987597983475098370);
        let u128a = u128_from_hex("afafab9a7f97ab879");
        assert_eq!(u128a, 0xafafab9a7f97ab879);
        let u128a = u128_from_hex("394793745730985709387459730975");
        assert_eq!(u128a, 0x394793745730985709387459730975);
    }
    #[test]
    #[should_panic]
    fn u128_from_hex_test_invalid_char() {
        let _u128 = u128_from_hex("zyxwvutsrqponmlk");
        let _u128a = u128_from_hex("giwehfiuhwoiuhe");
        let _u128b = u128_from_hex("oieuaoigauywgoi");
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
            U256::checked_add(&U256::ZERO, &U256::ZERO).unwrap(),
            U256::ZERO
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
            U256::checked_sub(&U256::ZERO, &U256::ZERO).unwrap(),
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

    #[test]
    fn corner_unsigned_number_add_u256() {
        assert_eq!(
            (U256 {
                left: u128::MAX,
                right: u128::MAX,
            } + 1u16),
            None
        );

        assert_eq!(
            (U256::ZERO + u128::MAX).unwrap(),
            U256 {
                left: 0,
                right: u128::MAX
            }
        )
    }

    #[test]
    fn corner_unsigned_number_sub_u256() {
        assert_eq!(
            (U256::MAX - 1u32).unwrap(),
            U256 {
                left: u128::MAX,
                right: u128::MAX - 1
            }
        );

        assert_eq!(
            (U256::MAX - 10u64).unwrap(),
            U256 {
                left: u128::MAX,
                right: u128::MAX - 10
            }
        );

        assert_eq!(
            (U256 {
                left: u128::MAX,
                right: 0
            } - u128::MAX)
                .unwrap(),
            U256 {
                left: u128::MAX - 1,
                right: 1
            }
        )
    }

    #[test]
    fn compare_u256() {
        assert!(U256::ZERO == U256::ZERO);

        assert!(
            U256::ZERO
                < U256 {
                    left: 0,
                    right: u128::MAX
                }
        );

        assert!(
            U256::ZERO
                < U256 {
                    left: u128::MAX,
                    right: 0
                }
        );

        assert!(U256::ZERO < U256::MAX);

        assert!(
            U256 {
                left: 0,
                right: u128::MAX
            } > U256::ZERO
        );

        assert!(
            U256 {
                left: 0,
                right: u128::MAX
            } == U256 {
                left: 0,
                right: u128::MAX
            }
        );

        assert!(
            U256 {
                left: 0,
                right: u128::MAX
            } < U256 {
                left: u128::MAX,
                right: 0
            }
        );

        assert!(
            U256 {
                left: 0,
                right: u128::MAX
            } < U256::MAX
        );

        assert!(
            U256 {
                left: u128::MAX,
                right: 0
            } > U256::ZERO
        );

        assert!(
            U256 {
                left: u128::MAX,
                right: 0
            } > U256 {
                left: 0,
                right: u128::MAX
            }
        );

        assert!(
            U256 {
                left: u128::MAX,
                right: 0
            } == U256 {
                left: u128::MAX,
                right: 0
            }
        );

        assert!(
            U256 {
                left: u128::MAX,
                right: 0
            } < U256::MAX
        );

        assert!(U256::MAX > U256::ZERO);

        assert!(
            U256::MAX
                > U256 {
                    left: 0,
                    right: u128::MAX
                }
        );

        assert!(
            U256::MAX
                > U256 {
                    left: u128::MAX,
                    right: 0
                }
        );

        assert!(U256::MAX == U256::MAX);
    }

    #[test]
    fn is_larger_u256() {
        assert!(!U256::ZERO.is_larger(U256::ZERO));

        assert!(!U256::ZERO.is_larger(U256 {
            left: 0,
            right: u128::MAX
        }));

        assert!(!U256::ZERO.is_larger(U256 {
            left: u128::MAX,
            right: 0
        }));

        assert!(!U256::ZERO.is_larger(U256::MAX));

        assert!(
            U256 {
                left: 0,
                right: u128::MAX
            }
            .is_larger(U256::ZERO)
        );

        assert!(
            !U256 {
                left: 0,
                right: u128::MAX
            }
            .is_larger(U256 {
                left: 0,
                right: u128::MAX
            })
        );

        assert!(
            !U256 {
                left: 0,
                right: u128::MAX
            }
            .is_larger(U256 {
                left: u128::MAX,
                right: 0
            })
        );

        assert!(
            !U256 {
                left: 0,
                right: u128::MAX
            }
            .is_larger(U256::MAX)
        );

        assert!(
            U256 {
                left: u128::MAX,
                right: 0
            }
            .is_larger(U256::ZERO)
        );

        assert!(
            U256 {
                left: u128::MAX,
                right: 0
            }
            .is_larger(U256 {
                left: 0,
                right: u128::MAX
            })
        );

        assert!(
            !U256 {
                left: u128::MAX,
                right: 0
            }
            .is_larger(U256 {
                left: u128::MAX,
                right: 0
            })
        );

        assert!(
            !U256 {
                left: u128::MAX,
                right: 0
            }
            .is_larger(U256::MAX)
        );

        assert!(U256::MAX.is_larger(U256::ZERO));

        assert!(U256::MAX.is_larger(U256 {
            left: 0,
            right: u128::MAX
        }));

        assert!(U256::MAX.is_larger(U256 {
            left: u128::MAX,
            right: 0
        }));

        assert!(!U256::MAX.is_larger(U256::MAX));
    }

    #[test]
    fn split_test() {
        assert_eq!(
            split_u128(0xabcdef12345678901234567890abcdef),
            (0xabcdef1234567890, 0x1234567890abcdef)
        )
    }

    #[test]
    fn temp() {
        println!("{}", u128::MAX << 127)
    }

    #[test]
    fn shl_test() {
        for i in 0..128 {
            let a = U256 {
                left: u128::MAX,
                right: u128::MAX << i,
            };
            assert_eq!(U256::MAX.shl(i), a, "{i}")
        }
        for i in 128..=255 {
            let b = u128::MAX;
            assert_eq!(
                U256::MAX.shl(i),
                U256 {
                    left: b << (i - 128),
                    right: 0
                }
            );
        }
        let test_cases = [
            (
                0u8,
                U256::from_hex("33594c1a557a52c371c00d3933f912564ef7cc6f3dea5950a56c793117a661f5")
                    .unwrap(),
            ),
            (
                1,
                U256::from_hex("66b29834aaf4a586e3801a7267f224ac9def98de7bd4b2a14ad8f2622f4cc3ea")
                    .unwrap(),
            ),
            (
                2,
                U256::from_hex("cd65306955e94b0dc70034e4cfe449593bdf31bcf7a9654295b1e4c45e9987d4")
                    .unwrap(),
            ),
            (
                3,
                U256::from_hex("9aca60d2abd2961b8e0069c99fc892b277be6379ef52ca852b63c988bd330fa8")
                    .unwrap(),
            ),
            (
                4,
                U256::from_hex("3594c1a557a52c371c00d3933f912564ef7cc6f3dea5950a56c793117a661f50")
                    .unwrap(),
            ),
            (
                5,
                U256::from_hex("6b29834aaf4a586e3801a7267f224ac9def98de7bd4b2a14ad8f2622f4cc3ea0")
                    .unwrap(),
            ),
            (
                8,
                U256::from_hex("594c1a557a52c371c00d3933f912564ef7cc6f3dea5950a56c793117a661f500")
                    .unwrap(),
            ),
            (
                10,
                U256::from_hex("65306955e94b0dc70034e4cfe449593bdf31bcf7a9654295b1e4c45e9987d400")
                    .unwrap(),
            ),
            (
                15,
                U256::from_hex("a60d2abd2961b8e0069c99fc892b277be6379ef52ca852b63c988bd330fa8000")
                    .unwrap(),
            ),
            (
                20,
                U256::from_hex("c1a557a52c371c00d3933f912564ef7cc6f3dea5950a56c793117a661f500000")
                    .unwrap(),
            ),
            (
                30,
                U256::from_hex("955e94b0dc70034e4cfe449593bdf31bcf7a9654295b1e4c45e9987d40000000")
                    .unwrap(),
            ),
            (
                50,
                U256::from_hex("4b0dc70034e4cfe449593bdf31bcf7a9654295b1e4c45e9987d4000000000000")
                    .unwrap(),
            ),
            (
                75,
                U256::from_hex("69c99fc892b277be6379ef52ca852b63c988bd330fa8000000000000000000")
                    .unwrap(),
            ),
            (
                80,
                U256::from_hex("d3933f912564ef7cc6f3dea5950a56c793117a661f500000000000000000000")
                    .unwrap(),
            ),
            (
                100,
                U256::from_hex("3f912564ef7cc6f3dea5950a56c793117a661f50000000000000000000000000")
                    .unwrap(),
            ),
            (
                110,
                U256::from_hex("449593bdf31bcf7a9654295b1e4c45e9987d4000000000000000000000000000")
                    .unwrap(),
            ),
            (
                125,
                U256::from_hex("c9def98de7bd4b2a14ad8f2622f4cc3ea0000000000000000000000000000000")
                    .unwrap(),
            ),
            (
                150,
                U256::from_hex("1bcf7a9654295b1e4c45e9987d40000000000000000000000000000000000000")
                    .unwrap(),
            ),
            (
                175,
                U256::from_hex("2ca852b63c988bd330fa80000000000000000000000000000000000000000000")
                    .unwrap(),
            ),
            (
                200,
                U256::from_hex("6c793117a661f500000000000000000000000000000000000000000000000000")
                    .unwrap(),
            ),
            (
                250,
                U256::from_hex("d400000000000000000000000000000000000000000000000000000000000000")
                    .unwrap(),
            ),
            (
                255,
                U256::from_hex("8000000000000000000000000000000000000000000000000000000000000000")
                    .unwrap(),
            ),
        ];
        for (shift, result) in test_cases {
            assert_eq!(
                U256::from_hex("33594c1a557a52c371c00d3933f912564ef7cc6f3dea5950a56c793117a661f5")
                    .unwrap()
                    .shl(shift),
                result,
                "failed at shift: {shift}"
            );

            assert_eq!(
                U256::from_hex("33594c1a557a52c371c00d3933f912564ef7cc6f3dea5950a56c793117a661f5")
                    .unwrap()
                    << shift,
                result,
                "failed at shift: {shift}"
            )
        }
    }

    #[test]
    fn shr_test() {
        assert_eq!(
            U256::MAX.shr(1),
            U256 {
                left: u128::MAX >> 1,
                right: u128::MAX
            }
        );

        assert_eq!(
            U256::from_hex("33594c1a557a52c371c00d3933f912564ef7cc6f3dea5950a56c793117a661f5")
                .unwrap()
                .shr(128),
            U256::from_hex("33594c1a557a52c371c00d3933f91256").unwrap()
        );

        let test_cases = [
            (
                0u8,
                U256::from_hex("33594c1a557a52c371c00d3933f912564ef7cc6f3dea5950a56c793117a661f5")
                    .unwrap(),
            ),
            (
                1,
                U256::from_hex("19aca60d2abd2961b8e0069c99fc892b277be6379ef52ca852b63c988bd330fa")
                    .unwrap(),
            ),
            (
                2,
                U256::from_hex("cd65306955e94b0dc70034e4cfe449593bdf31bcf7a9654295b1e4c45e9987d")
                    .unwrap(),
            ),
            (
                3,
                U256::from_hex("66b29834aaf4a586e3801a7267f224ac9def98de7bd4b2a14ad8f2622f4cc3e")
                    .unwrap(),
            ),
            (
                4,
                U256::from_hex("33594c1a557a52c371c00d3933f912564ef7cc6f3dea5950a56c793117a661f")
                    .unwrap(),
            ),
            (
                5,
                U256::from_hex("19aca60d2abd2961b8e0069c99fc892b277be6379ef52ca852b63c988bd330f")
                    .unwrap(),
            ),
            (
                8,
                U256::from_hex("33594c1a557a52c371c00d3933f912564ef7cc6f3dea5950a56c793117a661")
                    .unwrap(),
            ),
            (
                10,
                U256::from_hex("cd65306955e94b0dc70034e4cfe449593bdf31bcf7a9654295b1e4c45e998")
                    .unwrap(),
            ),
            (
                15,
                U256::from_hex("66b29834aaf4a586e3801a7267f224ac9def98de7bd4b2a14ad8f2622f4c")
                    .unwrap(),
            ),
            (
                20,
                U256::from_hex("33594c1a557a52c371c00d3933f912564ef7cc6f3dea5950a56c793117a")
                    .unwrap(),
            ),
            (
                30,
                U256::from_hex("cd65306955e94b0dc70034e4cfe449593bdf31bcf7a9654295b1e4c4").unwrap(),
            ),
            (
                50,
                U256::from_hex("cd65306955e94b0dc70034e4cfe449593bdf31bcf7a9654295b").unwrap(),
            ),
            (
                75,
                U256::from_hex("66b29834aaf4a586e3801a7267f224ac9def98de7bd4b").unwrap(),
            ),
            (
                80,
                U256::from_hex("33594c1a557a52c371c00d3933f912564ef7cc6f3dea").unwrap(),
            ),
            (
                100,
                U256::from_hex("33594c1a557a52c371c00d3933f912564ef7cc6").unwrap(),
            ),
            (
                110,
                U256::from_hex("cd65306955e94b0dc70034e4cfe449593bdf").unwrap(),
            ),
            (
                125,
                U256::from_hex("19aca60d2abd2961b8e0069c99fc892b2").unwrap(),
            ),
            (
                127,
                U256::from_hex("66b29834aaf4a586e3801a7267f224ac").unwrap(),
            ),
            (
                128,
                U256::from_hex("33594c1a557a52c371c00d3933f91256").unwrap(),
            ),
            (
                129,
                U256::from_hex("19aca60d2abd2961b8e0069c99fc892b").unwrap(),
            ),
            (150, U256::from_hex("cd65306955e94b0dc70034e4cf").unwrap()),
            (175, U256::from_hex("66b29834aaf4a586e380").unwrap()),
            (200, U256::from_hex("33594c1a557a52").unwrap()),
            (250, U256::from_hex("c").unwrap()),
            (255, U256::from_hex("0").unwrap()),
        ];
        for (shift, result) in test_cases {
            assert_eq!(
                U256::from_hex("33594c1a557a52c371c00d3933f912564ef7cc6f3dea5950a56c793117a661f5")
                    .unwrap()
                    .shr(shift),
                result,
                "failed at shift: {shift}"
            );

            assert_eq!(
                U256::from_hex("33594c1a557a52c371c00d3933f912564ef7cc6f3dea5950a56c793117a661f5")
                    .unwrap()
                    >> shift,
                result,
                "failed at shift: {shift}"
            )
        }
    }

    #[test]
    fn u128_mul_u256_test() {
        assert_eq!(
            U256::u128_mul_u256(u128::MAX, u128::MAX),
            U256 {
                left: u128::MAX - 1,
                right: 1
            }
        );

        assert_eq!(U256::u128_mul_u256(0, 0), U256::MIN);

        assert_eq!(
            U256::u128_mul_u256(1 as u128, 1 as u128),
            U256::from_hex("1").unwrap()
        );

        assert_eq!(
            U256::u128_mul_u256(u128::MAX, u128::MAX - 1),
            U256::from_hex("fffffffffffffffffffffffffffffffd00000000000000000000000000000002")
                .unwrap()
        );

        assert_eq!(
            U256::u128_mul_u256(u128::MAX - 1, u128::MAX),
            U256::from_hex("fffffffffffffffffffffffffffffffd00000000000000000000000000000002")
                .unwrap()
        );

        assert_eq!(
            U256::u128_mul_u256(u128::MAX - 1, u128::MAX - 1),
            U256::from_hex("fffffffffffffffffffffffffffffffc00000000000000000000000000000004")
                .unwrap()
        );

        assert_eq!(
            U256::from_hex("45852e6b3d239a93036fad4d0978e580c29a42fee11073d47564be77098aeb38")
                .unwrap(),
            U256::u128_mul_u256(
                u128_from_hex("5f6fc8579729dd24b1b5bb464ebe8cd4"),
                u128_from_hex("ba7b4b8257e4770a801ff521f8182b56")
            )
        );

        assert_eq!(
            U256::u128_mul_u256(
                u128_from_hex("e3b0c44298fc1c149afbf4c8996fb924"),
                u128_from_hex("27ae41e4649b934ca495991b7852b855")
            ),
            U256::from_hex("234aeaa68f51837e00ebe04425fb29c9b02e88ef6d5619dcc42904416cb258f4")
                .unwrap()
        );

        assert_eq!(
            U256::u128_mul_u256(
                u128_from_hex("41732509bfb0d0397ec7aa35e20d7aa4"),
                u128_from_hex("13d280ae05e31d12a754a844a303662b")
            ),
            U256::from_hex("5115d1a2b82bb399e52fd1a851632dff7f9f5e6c6343d8144cb7ded330cf18c")
                .unwrap()
        )
    }

    #[test]
    fn new() {
        assert_eq!(U256::MAX, U256::from(u128::MAX, u128::MAX));

        assert_eq!(U256::MIN, U256::from(u128::MIN, u128::MIN));

        assert_eq!(
            U256 {
                left: u128::MAX,
                right: 0
            },
            U256::from(u128::MAX, 0)
        );

        assert_eq!(
            U256 {
                left: 0,
                right: u128::MAX
            },
            U256::from(0, u128::MAX)
        );
    }

    #[test]
    fn mul_test() {
        assert_eq!(
            u128::MAX
                .into_u256()
                .checked_mul(U256::from_hex("100000000000000000000000000000000").unwrap()),
            U256::from_hex("ffffffffffffffffffffffffffffffff00000000000000000000000000000000")
        );
        assert_eq!(
            1u128.into_u256().checked_mul(U256::ZERO).unwrap(),
            U256::ZERO
        );
        assert_eq!(U256::ZERO.checked_mul(U256::ZERO).unwrap(), U256::ZERO);
        assert_eq!(
            1u128.into_u256().checked_mul(1u128.into_u256()).unwrap(),
            U256::from_hex("1").unwrap()
        );
        assert_eq!(U256::MAX.checked_mul(U256::MAX), None);
        assert_eq!(
            U256 {
                left: u128::MAX,
                right: 0
            }
            .checked_mul(U256 {
                left: u128::MAX,
                right: 0
            }),
            None
        );
        assert_eq!(
            U256 {
                left: 0,
                right: u128::MAX
            }
            .checked_mul(U256 {
                left: 0,
                right: u128::MAX
            })
            .unwrap(),
            U256::from(u128::MAX - 1, 1)
        );
        assert_eq!(
            U256 {
                left: 0,
                right: u128::MAX
            }
            .checked_mul(U256 {
                left: 0,
                right: u128::MAX
            })
            .unwrap(),
            u128::MAX
                .into_u256()
                .checked_mul(u128::MAX.into_u256())
                .unwrap()
        );

        assert_eq!(
            U256 {
                left: 0,
                right: u128::MAX
            }
            .checked_mul(U256 {
                left: u128::MAX,
                right: 0
            }),
            None
        );

        assert_eq!(
            U256 {
                left: u128::MAX,
                right: 0
            }
            .checked_mul(U256 {
                left: 0,
                right: u128::MAX
            }),
            None
        );
        assert_eq!(
            U256::from_hex("3dadf5e8e27cb7d545180e7136168aa112b09518c40d62418dc783d9f128cf35")
                .unwrap()
                .checked_mul(
                    U256::from_hex(
                        "ddfafe7925d46e633decb4cb3c933b4c2f7d56679487f4b88ea3e6422eb2b81c"
                    )
                    .unwrap()
                ),
            None
        );
        assert_eq!(
            U256::from_hex("5df6e0e2761359d30a8275058e299fcc0381534545f55cf43e41983f5d4c9456")
                .unwrap()
                .checked_mul(
                    U256::from_hex(
                        "5df6e0e2761359d30a8275058e299fcc0381534545f55cf43e41983f5d4c9456"
                    )
                    .unwrap()
                ),
            None
        )
    }

    #[test]
    fn add_test() {
        assert_eq!(
            U256 {
                left: 0xfffffffffffffffffffffffffffffffe,
                right: 1
            }
            .checked_add(&U256::ZERO)
            .unwrap(),
            U256 {
                left: 0xfffffffffffffffffffffffffffffffe,
                right: 1
            }
        );
    }
}
