# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function gives what the definition of Poseidon gives**, for every input, errors included. The definition is in
[`light_poseidon/specs/Lib.antt`](light_poseidon/specs/Lib.antt): a state of `t` numbers modulo p, the domain tag first,
8 full rounds and the partial rounds of the paper's table, each round the round constants, the S-box x<sup>5</sup> on
every element or on the first, and the MDS matrix. The hash is the first element after the last round.

- `new_circom` and `with_domain_tag_circom` give a hasher of width `n + 1` for 1 to 12 inputs, and `InvalidWidthCircom`
  otherwise.
- `hash` gives the hash, or `InvalidNumberOfInputs` if the number of inputs isn't `t - 1`.
- `hash_bytes_be` and `hash_bytes_le` give, in this order, `EmptyInput` or `InvalidInputLength` for the first input
  whose length is wrong, `InputLargerThanModulus` for the first number not below p, the errors of `hash`, and otherwise
  the 32 bytes of the hash, the highest or the lowest first.
- The hasher is the same after each call.

The contracts are in [`light_poseidon/src/lib.rt`](light_poseidon/src/lib.rt).

**x<sup>5</sup> is a permutation of the field**, in [`Permutation.antt`](light_poseidon/specs/Lemmas/Permutation.antt):
`y ↦ y^d % p` undoes it, with `5 d = 4 (p - 1) + 1`, so no two numbers below p have the same fifth power and every
number below p is one. The proof uses Fermat's little theorem and that p is prime, both proved in `field`.

**The tables are checked by computation**, in [`Tables.antt`](light_poseidon/proofs/Tables.antt): every round
constant and every entry of a matrix is below p, there are `(8 + partial_rounds t) * t` round constants and `t * t`
entries of the matrix for each width, and the partial rounds are 56, 57, 56, 60, 60, 63, 64, 63, 60, 66, 60 and 65.

**Nothing panics, and everything ends.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| **Are the round constants and matrices those of the paper and of circomlib?** | **Taken over, not derived.** They are copied from the crate, which made them with the Grain LFSR of the paper, and the definition uses them as they are. Only their bounds and sizes are checked. The tests give circomlib's published hashes, which would fail if a number were wrong |
| **Does a call take the same time for every value?** | **Not proved, and not measured.** In the source, the rounds, their loops and the addresses of the tables depend only on the width and the round number, the S-box of a partial round only on the index, and the last subtraction of a reduction is always made and kept or not by a mask. The checks of the inputs depend on their number, their lengths and whether each is below p, and give an error then. That holds in the source only; whether the compiler keeps it, and whether the processor takes as long for every word, is neither proved nor measured |
| Does it behave as the Rust crate does? | 66,051 cases give the same results. The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition**, about 100 lines, and the tables in `constants.rt`.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions** of what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
