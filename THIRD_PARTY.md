# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## k256-rattle

[k256-rattle](https://github.com/jiayaoqijia/k256-rattle/tree/ee9b8ccbfd0856b18cc72f90080d3d16c2915864) at commit
`ee9b8ccbfd0856b18cc72f90080d3d16c2915864`, by the same author, under GPL-3.0. It has these packages from evm-rattle.

| Files here | From there | Changes |
|:--|:--|:--|
| `word` | `word` | None |
| `field` | `field` | `Limbs::chosen` and `Limbs::masked` are new, with their lemmas in `proofs/Limbs.antt`. The last subtraction of `reduced` and the correction of `sub` use them in place of a branch, and their proofs in `proofs/Arithmetic.antt` changed with them |
| `.bazelrc`, `.bazelversion`, `.gitattributes`, `.gitignore`, `CONTRIBUTING.md`, `SECURITY.md` | the same | Adapted |

The idea of choosing limbs by a mask of all ones or none, and of proving it limb by limb, is that of the module
`constant` of [crypto-bigint-rattle](https://github.com/jiayaoqijia/crypto-bigint-rattle), by the same author.

## The Rust crate `light-poseidon`

[`light-poseidon`](https://github.com/Lightprotocol/light-poseidon) 0.5.0 is by Light Protocol, under the [Apache
License 2.0](licenses/light-poseidon/LICENSE). The crate has no NOTICE file.

- **The tables.** The round constants and the MDS matrices in `light_poseidon/src/constants.rt` are the numbers of the
  crate's `src/parameters/bn254_x5.rs`, written as limbs of 64 bits, the lowest first. The crate made them with
  `generate_parameters_grain.sage`, the Grain LFSR of the Poseidon paper, for the parameters of circomlib. They are
  taken over, not derived here.
- **The interface.** The names of the types, functions and errors, and the order in which the errors are found, are
  the crate's. The code is new.
- `tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it.

## Poseidon

The definition in `light_poseidon/specs/Lib.antt` follows the paper "Poseidon: A New Hash Function for Zero-Knowledge
Proof Systems" by Lorenzo Grassi, Dmitry Khovratovich, Christian Rechberger, Arnab Roy and Markus Schofnegger (USENIX
Security 2021, [eprint 2019/458](https://eprint.iacr.org/2019/458)), with the parameters of
[circomlib](https://github.com/iden3/circomlib).
