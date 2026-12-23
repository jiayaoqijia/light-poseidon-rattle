# Security

**Don't use this in production.** It is a research project, nobody has audited it, and only the newest commit on `main`
gets fixes.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/light-poseidon-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract.
- A hash or an error that differs from that of the Rust crate `light-poseidon` 0.5.0, if the
  [README](README.md#what-is-different) doesn't name it.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.
- A definition that doesn't say what the Poseidon paper and Circom's parameters say.
- A round constant or an entry of a matrix that differs from circomlib's.

These are known, so they need no report:

- The round constants and matrices are taken over from the crate, not derived. The proofs check only that they are
  below p and have the right sizes.
- That a call takes the same time for any values holds only for the source; it is neither proved nor measured for the
  compiled program.
- A program can end because it has no stack or heap left.

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
