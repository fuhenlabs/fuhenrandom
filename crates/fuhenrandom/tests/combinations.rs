// SPDX-License-Identifier: Apache-2.0
//! The feature combinations the crate declares as possible compile and expose
//! what their parts promise. Each branch is compiled only in the combination
//! it guards; the whole file compiles under every declared combination.

use fuhenrandom::Rng;

#[test]
fn the_contract_is_always_available() {
    struct Fixed;

    impl fuhenrandom::Rng for Fixed {
        fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), fuhenrandom::Error> {
            buf.fill(0x5a);
            Ok(())
        }
    }

    let mut source = Fixed;
    let mut buf = [0u8; 4];
    source.try_fill(&mut buf).unwrap();
    assert_eq!(buf, [0x5a; 4]);
    let _: fn(&mut Fixed, &mut [u8]) -> Result<(), fuhenrandom::Error> =
        |source, buf| fuhenrandom::Rng::try_fill(source, buf);
}

#[cfg(feature = "seeded")]
#[test]
fn the_seeded_capability_fills_through_the_contract() {
    let mut source = fuhenrandom::seeded::XorShift64::new(7);
    let mut buf = [0u8; 8];
    source.try_fill(&mut buf).unwrap();
    assert_ne!(buf, [0u8; 8]);
}

#[cfg(feature = "getrandom")]
#[test]
fn the_system_provider_fills() {
    let mut source = fuhenrandom::getrandom::Engine::new();
    let mut buf = [0u8; 16];
    assert!(source.try_fill(&mut buf).is_ok());
}

#[cfg(feature = "baremetal")]
#[test]
fn the_baremetal_provider_type_implements_the_contract() {
    fn accepts<R: fuhenrandom::Rng + fuhenrandom::CryptoRng>(_: &R) {}
    accepts(&fuhenrandom::baremetal::Engine::new());
}
