---
name: light-poseidon-rattle
description: "Use light-poseidon-rattle, the proved Poseidon hash over the scalar field of BN254 with Circom's parameters, for Rattle. Use when Rattle code (.rt files) has to hash field elements or 32-byte numbers as circomlib's Poseidon does, for 1 to 12 inputs, when porting Rust code that uses the `light-poseidon` crate, or when a proof has to say which hash a function gives. For research only: it has had no audit."
license: GPL-3.0-only
---

# light-poseidon-rattle

The Poseidon hash over the scalar field of BN254, with the parameters of Circom, after the Rust crate `light-poseidon`
0.5.0. Every function has an exact contract, so your own proofs can build on them.

## Before you use it

- Nobody has audited the code, and Rattle is a research preview. Say so if the user wants it for production.
- The round constants and MDS matrices are copied from the crate, not derived. The proofs check that each is below p
  and that the tables have their sizes; the tests check circomlib's published hashes.
- The source doesn't branch or index by the values of the inputs, but nobody has proved or measured that the compiled
  program's time doesn't depend on them.

## Set up

Rattle builds on x86-64 Linux only, and this library needs a processor with AVX2. On another system, work in a Linux
machine that has a built checkout of [Rattle](https://github.com/anthropics/rattle). This library is proved with
Rattle's commit `3237c1496`.

1. Look for a checkout of `light-poseidon-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/light-poseidon-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "light_poseidon_rattle")
   local_path_override(module_name = "light_poseidon_rattle", path = "../light-poseidon-rattle")
   ```

3. Add `"@light_poseidon_rattle//light_poseidon"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`. Set `o3 = True` on the binary, as the benchmarks do.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use light_poseidon::{Fr, Poseidon, PoseidonError};

let mut hasher = Poseidon::new_circom(2)?;                      // 1 to 12 inputs
let x: Fr = hasher.hash(&[Fr::from_u64(1), Fr::from_u64(2)])?;  // exactly that many
let bytes: [u8; 32] = hasher.hash_bytes_be(&[&a[..], &b[..]])?; // 32 bytes each, the highest first
```

- **Make a hasher once and keep it.** `new_circom` loads its tables, which takes about as long as a hash of two inputs.
  `hash` leaves the hasher as it was.
- **`Fr`** is an element of the field: `Fr::from_u64`, `Fr::zero`, `Fr::from_be_bytes` (`None` if not below p) and
  `to_be_bytes`. There is no arithmetic on it.
- **Errors**: `InvalidWidthCircom` for 0 or more than 12 inputs, `InvalidNumberOfInputs` if `hash` gets another number,
  `EmptyInput` and `InvalidInputLength` for bytes, checked over all inputs first, then `InputLargerThanModulus`.
- **`with_domain_tag_circom(n, tag)`** puts `tag` in place of 0 as the first element of the state.
- **Not there**: `Poseidon::new` with your own parameters, other fields, and the traits `PoseidonHasher` and
  `PoseidonBytesHasher` (their methods are methods of `Poseidon`).

## Prove with it

In a contract, a `Poseidon` is the pair `(width, tag)`, an `Fr` is its number, below p, and bytes are lists of numbers.
`Rattle.light_poseidon.specs` has the definitions:

| Word | Meaning |
|:--|:--|
| `modulus` | p, the order of the group of BN254 |
| `circom n tag` | What `with_domain_tag_circom` gives: `Ok (n + 1, tag)` for 1 to 12 inputs |
| `hash h inputs` | What `hash` gives: `Ok (poseidon h.0 h.1 inputs)` or an error |
| `poseidon t tag inputs` | The hash itself: the first element of `permutation t (tag ∷ inputs)` |
| `hash_bytes_be h inputs`, `hash_bytes_le h inputs` | What the byte functions give |
| `sbox x` | x<sup>5</sup> % p |

After `let r = hasher.hash(&inputs)`, the goal's facts have the `ensures` of the call, as `.dev` prints them, and the
hasher is the same after by the clause `same`. The functions have no `requires`.

`Rattle.light_poseidon.specs.Lemmas.Permutation` has `sbox-injective` and `sbox-onto`, for any crate to import:
x<sup>5</sup> is a permutation of the numbers below p. `same_fifth_power` in [`example`](../../example) cites the first.

Don't let the proof checker unfold `poseidon` or `permutation` for unknown numbers: it is hundreds of rounds. Treat
`poseidon t tag inputs` as a value, and compare it with `cc` or `grind only` and just the facts that it needs. For known
numbers, check a hash in a test, not by `refl`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about a quarter of an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
