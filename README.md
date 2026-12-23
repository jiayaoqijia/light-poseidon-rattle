<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">light-poseidon-rattle</h1>

<p align="center">
  <strong>The Poseidon hash over BN254 with Circom's parameters, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/Lightprotocol/light-poseidon"><code>light-poseidon</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20light--poseidon%200.5.0-66%2C051%20cases-blue" alt="tested against light-poseidon 0.5.0: 66,051 cases" /></a>
  <img src="https://img.shields.io/badge/constant%20time-in%20the%20source%2C%20not%20proved-yellow" alt="constant time: in the source, not proved" />
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/Lightprotocol/light-poseidon"><img src="https://img.shields.io/badge/port%20of-light--poseidon-dea584?logo=rust&amp;logoColor=white" alt="port of: light-poseidon" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody
> has audited this code for security.

> [!IMPORTANT]
> **Proved:** that `new_circom`, `with_domain_tag_circom`, `hash`, `hash_bytes_be` and `hash_bytes_le` give, for every
> input, what a definition of Poseidon written from the paper gives, errors included: the width, the full and partial
> rounds, the S-box x<sup>5</sup>, the MDS matrix, and the domain tag first in the state. Also that x<sup>5</sup> is a
> permutation of the field.
> **Taken over, not derived:** the round constants and the MDS matrices, 7,200 lines of numbers, are copied from the
> crate, which made them with the Grain LFSR of the paper. The proofs use them as they are. What can be checked by
> computation is checked in the proofs: that every number is below the prime, and that each table has the size of its
> width. That they are the numbers of the paper is only tested, by circomlib's published hashes.
> **Only tested:** that the results are also those of the Rust crate, in 66,051 cases over all 12 widths.
> **Timing:** in the source, no branch, loop or memory address depends on the values of the inputs; only on their
> number and lengths, and on whether they are valid, which the result says anyway. That the compiled program keeps to
> it is neither proved nor measured.
> **Speed:** about that of the crate, from 1 to 12 inputs.
> **Missing:** `Poseidon::new` with parameters of your own, other fields than that of BN254, and the traits
> `PoseidonHasher` and `PoseidonBytesHasher`, whose methods are methods of `Poseidon` here. The
> [whole list](#what-is-missing) is below.

Poseidon is a hash function made for zero-knowledge proofs: it computes in the field of a SNARK, so a circuit can check
a hash in a few hundred constraints, where SHA-256 needs tens of thousands. `light-poseidon` computes it as circomlib
does over the scalar field of BN254, for 1 to 12 inputs, so that a program and a Circom circuit agree on every hash.
Light Protocol wrote it for its programs on Solana. Here the result of each call is proved to be the hash that a
definition of Poseidon gives, for every input.

```rust
use light_poseidon::{Fr, Poseidon};

let mut hasher = Poseidon::new_circom(2).unwrap();
let x = hasher.hash(&[Fr::from_u64(1), Fr::from_u64(2)]).unwrap();       // circomlib's poseidon([1, 2])

let mut one = [0u8; 32];
let mut two = [0u8; 32];
one[31] = 1;
two[31] = 2;
let bytes = hasher.hash_bytes_be(&[&one[..], &two[..]]).unwrap();       // the same hash, as 32 bytes
```

| Claim | Basis |
|:--|:--|
| Each function gives the hash or the error that the definition of Poseidon gives, for every input, and nothing reads or writes memory that it shouldn't | **Proved** |
| x<sup>5</sup> is a permutation of the field: no two numbers below p have the same fifth power, and every number is one | **Proved** |
| Every round constant and every entry of an MDS matrix is below p, and each table has the right size | **Proved**, by computation |
| The round constants and the matrices are those of the paper and of circomlib | **Taken over** from the crate, and **tested** with circomlib's published hashes |
| It gives the same results as the Rust crate, in 66,051 cases | **Tested** |
| It takes about as long as the Rust crate | **Measured**, on one busy machine |
| In the source, nothing branches, loops or reads memory by the values of the inputs | **Written so**, and checked by reading; not proved |
| The compiled program takes the same time for any values | **Neither proved nor measured** |

The Rust crate is widely used. On 23 December 2026, crates.io counted 15.6 million downloads of it.

## Features

- **Proved from the paper.** The definition in [`light_poseidon/specs/Lib.antt`](light_poseidon/specs/Lib.antt) is
  rounds on a list of numbers modulo p. It says nothing of limbs or Montgomery's form.
- **All 12 widths of Circom**, from 1 input to 12, with 8 full rounds and the partial rounds of the paper's table.
- **`hash`** of field elements, and **`hash_bytes_be`** and **`hash_bytes_le`** of 32-byte numbers, the highest or the
  lowest byte first.
- **`with_domain_tag_circom`**, which puts a domain tag in place of 0 in the first element of the state.
- **Every error of the crate**, in the order the crate finds them: a wrong number of inputs, an empty input, an input
  of other than 32 bytes, a number not below p, and a width out of range.
- **Fast arithmetic**: Montgomery's form on four limbs, with the products unrolled, from
  [k256-rattle](https://github.com/jiayaoqijia/k256-rattle).

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Bazelisk](https://bazel.build/install/bazelisk) installed as `bazel`,
and [rustup](https://rustup.rs). Rattle has no package manager and no binary release, so the first lines build its
compiler from source. That takes four to six hours, needs 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/light-poseidon-rattle.git
cd light-poseidon-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write what the Rust crate gives for each test case. This needs only Rust.
cargo run --release --manifest-path tests/oracle/Cargo.toml -- tests/vectors/all.txt

# Compare the proved program with it
bazel run //tests/vector_test -- $PWD/tests/vectors/all.txt
```

The first build also checks the proofs of Rattle's standard library, which took about a quarter of an hour on 8 cores.
This library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "light_poseidon_rattle")
local_path_override(module_name = "light_poseidon_rattle", path = "../light-poseidon-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@light_poseidon_rattle//light_poseidon",
    ],
    o3 = True,
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on this
definition, from [`light_poseidon/specs/Lib.antt`](light_poseidon/specs/Lib.antt), shortened here. `t` is the width,
the number of inputs and one, and all arithmetic is modulo the prime `p`:

```
p = 0x30644e72e131a029b85045b68181585d2833e84879b9709143e1f593f0000001     -- the scalar field of BN254

sbox x = x ^ 5 % p
is_full t r = r < 4 || 4 + partial_rounds t ≤ r                            -- 8 full rounds, 4 on each side
prepared t r s j = let y = s[j] + ark t [r * t + j] in
                   if is_full t r || j = 0 then sbox y else y              -- the S-box on all, or on the first
mixed t s i = Σ_j mds t [i * t + j] * s[j]                                 -- row i of the matrix times the state
round t r s = [mixed t (prepared t r s) i | i < t]
permutation t s = round t (R - 1) (... (round t 0 s))                      -- R = 8 + partial_rounds t
poseidon t tag inputs = (permutation t (tag ∷ inputs))[0]                  -- the capacity element first

circom n tag = if 0 < n ≤ 12 then Ok (n + 1, tag) else Err (InvalidWidthCircom (n + 1) 13)
hash (t, tag) inputs = if length inputs = t - 1 then Ok (poseidon t tag inputs)
                       else Err (InvalidNumberOfInputs (length inputs) (t - 1) t)
hash_bytes read write h inputs =                                            -- lengths first, then numbers
    the first empty input             → Err EmptyInput
    the first one of other than 32    → Err (InvalidInputLength length 32)
    the first number not below p      → Err InputLargerThanModulus
    otherwise                         → write (hash h (map read inputs))
```

And these are the contracts, from [`light_poseidon/src/lib.rt`](light_poseidon/src/lib.rt). A hasher stands for its
width and its domain tag:

```rust
pub fn new_circom(nr_inputs: usize) -> Result<Poseidon, PoseidonError>
    ensures { result ≡ specs.circom nr_inputs 0 }

pub fn with_domain_tag_circom(nr_inputs: usize, domain_tag: Fr) -> Result<Poseidon, PoseidonError>
    ensures { result ≡ specs.circom nr_inputs domain_tag }

pub fn hash(&mut self, inputs: &[Fr]) -> Result<Fr, PoseidonError>
    ensures { result ≡ specs.hash self.old inputs.now }
    ensures same { self.new ≡ self.old }

pub fn hash_bytes_be(&mut self, inputs: &[&[u8]]) -> Result<[u8; 32], PoseidonError>
    ensures { result ≡ specs.hash_bytes_be self.old (map (λ b. b.now) inputs.now) }
    ensures same { self.new ≡ self.old }
```

```mermaid
flowchart LR
    src["<b>light_poseidon/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>light_poseidon/specs</b><br/>Poseidon, from the paper"] --> rattle
    tables["<b>constants.rt</b><br/>tables from the crate"] --> rattle
    field["<b>field</b>, <b>word</b><br/>Montgomery's form, proved"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>light_poseidon/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    classDef data fill:#fff3bf,stroke:#e67700,color:#1b1b1b
    class exe good
    class stop bad
    class tables data
```

### What is proved

| Function | Promise |
|:--|:--|
| `Poseidon::new_circom`, `with_domain_tag_circom` | A hasher of width `n + 1` and that tag for 1 to 12 inputs, and `InvalidWidthCircom` otherwise |
| `Poseidon::hash` | The hash that the definition gives, or `InvalidNumberOfInputs` if there aren't `t - 1` inputs. The hasher is the same after |
| `hash_bytes_be`, `hash_bytes_le` | The errors of the lengths of all inputs first, then of their numbers, then those of `hash`, and otherwise the 32 bytes of the hash, the highest or the lowest first |
| `Fr::from_u64`, `zero`, `from_be_bytes`, `to_be_bytes` | The number; `from_be_bytes` is `Some` exactly if it is below p |
| The S-box | x<sup>5</sup> is a permutation of the numbers below p: `y ↦ y^d % p` undoes it, with `5 d = 4 (p - 1) + 1` ([`Permutation.antt`](light_poseidon/specs/Lemmas/Permutation.antt), which other crates import as `Rattle.light_poseidon.specs.Lemmas.Permutation`) |
| The tables | Every number is below p, there are `(8 + partial_rounds t) * t` round constants and `t * t` entries of the matrix for each width ([`Tables.antt`](light_poseidon/proofs/Tables.antt)) |

Nothing panics, and every call ends. Inside, each round is proved to give `round t r` of the state that it is given,
in Montgomery's form, and the loop of rounds keeps that the state is `rounds t r` of the first one.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the definition above and the contracts in
  [`light_poseidon/src/lib.rt`](light_poseidon/src/lib.rt).
- **The tables.** [`constants.rt`](light_poseidon/src/constants.rt) is copied from the crate, and the definition uses it
  as it is. If a number were wrong in both, the proofs would hold and the hash would not be circomlib's. The test with
  circomlib's published values is what speaks for them.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `light_poseidon`, without the tables | 211 | 156 | 673 |
| `light_poseidon/src/constants.rt`, the tables | 7,221 | | |
| `field`, from [k256-rattle](https://github.com/jiayaoqijia/k256-rattle) | 409 | 118 | 1,826 |
| `word`, from k256-rattle | 514 | 175 | 847 |

The field came with its proofs from k256-rattle. Here its last subtraction of a reduction and the correction of a
subtraction became masks in place of branches, with lemmas that a mask of all ones or none picks one limb or the other.
The longest new proof is that of a round: that the loop of the round constants and the S-box and the two loops of the
matrix give the definition's `round`, element by element, where the code keeps the state in Montgomery's form and the
definition as numbers. Then reading and writing bytes in both orders, and the order of the errors over a list of
inputs. That x<sup>5</sup> is a permutation follows from Fermat's little theorem, which `field` had already proved.

## Design

**A hasher keeps its tables in Montgomery's form.** `new_circom` reads the round constants and the matrix of its width
from the flat tables of limbs once. Each call of `hash` then works only on the state:

```mermaid
flowchart LR
    in["tag, inputs"] --> form["<b>to Montgomery's form</b>"]
    form --> full1["<b>4 full rounds</b><br/>constants, x⁵ on all, matrix"]
    full1 --> partial["<b>56 to 66 partial rounds</b><br/>constants, x⁵ on the first, matrix"]
    partial --> full2["<b>4 full rounds</b>"]
    full2 --> out["<b>element 0</b>, back from the form"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class form,full1,partial,full2 step
    class out done
```

**x<sup>5</sup> is three products**: x², x⁴ and x⁴ · x. A product is Montgomery's multiplication on four limbs, unrolled,
with one subtraction of p at the end, which is always made and then kept or not by a mask.

**For secrets**, nothing in the loops depends on the values: the rounds and their loops go by the width and the round
number, and the S-box of a partial round goes by the index. The checks of the inputs depend on their number, their
lengths and whether each number is below p, and the result is an error then anyway. Reading the bytes, the lowest
first, is a loop over all 32.

## API

| Part | Available |
|:--|:--|
| `Poseidon` | `new_circom`, `with_domain_tag_circom`, `hash`, `hash_bytes_be`, `hash_bytes_le` |
| `Fr` | `from_u64`, `zero`, `from_be_bytes`, `to_be_bytes`, `Clone`, `Copy` |
| `PoseidonError` | `InvalidNumberOfInputs`, `EmptyInput`, `InvalidInputLength`, `InputLargerThanModulus`, `VecToArray`, `U64Tou8`, `BytesToBigInt`, `InvalidWidthCircom`, with `Debug` and `Eq` |
| Constants | `HASH_LEN`, `MAX_X5_LEN` |

### What is missing

- `Poseidon::new` with parameters of your own, and `PoseidonParameters`.
- Other fields and S-boxes: the crate is generic over a `PrimeField` of arkworks, and this port has the one of BN254.
- The traits `PoseidonHasher` and `PoseidonBytesHasher` as traits: here they are methods of `Poseidon`.
- The error `BytesToPrimeFieldElement`, which this port can't give.
- A `no_std` build, and the generation of the parameters by the Grain LFSR.

### What is different

- `Fr` is this library's own type for an element of the field, where the crate uses `ark_bn254::Fr`. It has only what
  the hasher needs.
- `hash_bytes_be` and `hash_bytes_le` take only inputs of exactly 32 bytes, as the crate does. Both return `[u8; 32]`.
- The width in `InvalidWidthCircom` is `nr_inputs + 1` modulo 2<sup>64</sup>, as in a release build of the crate.

## Use it with an AI model

[`skills/light-poseidon-rattle`](skills/light-poseidon-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/light-poseidon-rattle
/plugin install light-poseidon-rattle@light-poseidon-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
mkdir -p ~/.claude/skills
cp -r skills/light-poseidon-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write the root of a Merkle tree of depth 4 with Poseidon of two inputs, and prove that it is the root that the
> definition gives.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`light_poseidon/src`](light_poseidon/src) | The code, with its contracts, and the tables in `constants.rt` |
| [`light_poseidon/specs`](light_poseidon/specs) | The definition of Poseidon |
| [`light_poseidon/proofs`](light_poseidon/proofs) | The proofs, the checks of the tables, and the permutation of x<sup>5</sup> |
| [`field`](field), [`word`](word) | Montgomery's form and 256-bit words, with their proofs, from k256-rattle |
| [`example`](example) | The hash of two numbers with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate gives |
| [`tests/vector_test`](tests/vector_test) | The proved program that compares |
| [`bench`](bench) | The benchmarks, here and in Rust |
| [`licenses`](licenses) | The license of the crate |

## Tests

The [oracle](tests/oracle/src/main.rs) writes 66,051 cases with the Rust crate 0.5.0, and the proved program computes
each and compares. The inputs are often near an edge: 0, 1, p - 1 and small numbers, and among those that aren't below p, p itself and
32 bytes of all ones.

- 45 cases of `new_circom` and `with_domain_tag_circom`, for 0 to 14 inputs and more, with 33 errors
- 30,000 of `hash`, over all 12 widths, with and without a domain tag, and with a wrong number of inputs now and then
- 18,000 of `hash_bytes_be` and 18,000 of `hash_bytes_le`, with empty inputs, inputs of other lengths, and numbers not
  below p among them
- the 6 hashes that the crate's own tests check, which are circomlib's published values: `poseidon([1, 1])`,
  `poseidon([1, 2])`, the hash of 32 bytes of ones and of twos in both orders, and a random case

In all, 51,945 hashes and 14,088 errors, each the same as the crate's. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Planted bugs</b></summary>

A contract that is too weak can still be proved. So bugs were planted in the proved code, one at a time, and the build
had to refuse each. All 18 were refused. The 12 in the first table count: each was refused, with every answer written
by hand left in place, by a goal of a contract left open or by a proof that fails over a value. After each, the
originals were restored.

| Planted bug | Refused at |
|---|---|
| `new_circom` refuses 12 inputs | the result of `with_domain_tag_circom`, when there are more than 11 |
| the width in `InvalidWidthCircom` is the number of inputs | the result of `with_domain_tag_circom`, when there are more than 12 |
| `hash` wants as many inputs as the width, so it always gives an error | the result of `hash`, when the length is right |
| only 3 full rounds at the start | the start of the loop of the round constants and the S-box |
| the round constants of the next element | a read inside the bounds of the table |
| a number equal to the prime is taken | the invariant of `Fr`, that its number is below p |
| `hash_bytes_le` reads the highest byte first | the result of `read` |
| `hash_bytes_be` writes the lowest byte first | the result of `hash_bytes` |
| an empty input is called of the wrong length | the proof of the lengths, over `EmptyInput` and `InvalidInputLength` |
| reading the lowest byte first shifts by 7 | the bound of the loop, over 128 and 256 |
| writing the lowest byte first shifts by 4 | the proof of the bytes, over 16 and 256 |
| `Field::sub` always adds the modulus back | the proof of the subtraction, over the values that break it |

Six more were refused only because an answer written by hand no longer fitted the changed code, so they don't count:
`hash` leaves out the domain tag, a partial round takes the S-box of element 1, the matrix is read by columns, the
S-box is x<sup>6</sup>, the reduction ignores the top carry, and the chosen limbs mix two words.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `light-poseidon` 0.5.0 with `ark-bn254` 0.6.0, compiled by rustc 1.97
with LTO. Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too.

| Operation | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `hash`, 1 input | 20.8 µs | 21.8 µs | 22.8 µs |
| `hash`, 2 inputs | 35.2 µs | 37.5 µs | 37.6 µs |
| `hash`, 4 inputs | 90.0 µs | 87.1 µs | 89.6 µs |
| `hash`, 8 inputs | 253 µs | 264 µs | 253 µs |
| `hash`, 12 inputs | 520 µs | 538 µs | 540 µs |
| `hash_bytes_be`, 2 inputs | 35.0 µs | 38.0 µs | 38.0 µs |
| `hash_bytes_be`, 12 inputs | 522 µs | 541 µs | 541 µs |
| `new_circom(2)` | 12.3 µs | 10.2 µs | 13.4 µs |

Measured on an Intel Xeon at 2.2 GHz with 32 cores, while other programs kept it busy (a load of 40 to 50), so the
numbers vary by up to two times from run to run. Each is the least of 3 runs.

`cargo run --release --manifest-path bench/rust/Cargo.toml` and `bazel run //bench` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Are the round constants proved?

No. They are copied from the crate, which made them with the Grain LFSR of the paper, and the proofs take them as they
are. What the proofs check by computation is that each is below p and that the tables have their sizes. That they are
circomlib's is tested: the hashes of the crate's tests are circomlib's published values, and this library gives them.

### Can I hash secrets with it?

The source doesn't branch, loop or index by the values of the inputs, but nobody has proved or measured that the
compiled program's time doesn't depend on them. And this code has had no audit.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `light-poseidon` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definition in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //light_poseidon:light_poseidon.dev` is faster than a build and
lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/light-poseidon-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does. RustSec
lists no advisory for the Rust crate.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

light-poseidon-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface and the tables follow [`light-poseidon`](https://github.com/Lightprotocol/light-poseidon) by Light
Protocol, which is under the [Apache License 2.0](licenses/light-poseidon/LICENSE). Its authors have no part in this
port. Poseidon is by Lorenzo Grassi, Dmitry Khovratovich, Christian Rechberger, Arnab Roy and Markus Schofnegger, and
its parameters for Circom are those of [circomlib](https://github.com/iden3/circomlib). [THIRD_PARTY.md](THIRD_PARTY.md)
says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
