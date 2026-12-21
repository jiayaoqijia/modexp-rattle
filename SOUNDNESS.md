# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The result is `base ^ exponent % modulus`, in as many bytes as the modulus has.** That holds for numbers of every
length. The contract is in [`modexp/src/lib.rt`](modexp/src/lib.rt), and the definition in
[`modexp/specs/Lib.antt`](modexp/specs/Lib.antt).

**The edges are part of it.** A modulus of 0 gives zeros, an empty modulus gives no bytes, a modulus of 1 gives zeros,
and an exponent of 0 gives 1 for every other modulus, also if the base is 0.

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- There is no `unsafe` here. No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is the time independent of the data? | No. Don't use it with secrets |
| Is there a limit on the time? | It always ends, and nothing says when. The caller has to limit the lengths |
| Is the guess of a quotient's digit good, and does the code find the inverse of an odd number modulo 2^64? | The code corrects the first. It tests the second, and takes the slower way if it is wrong. So the result is proved either way |
| Does it behave as the Rust crate does? | 10,281 cases give the same results, after zeros are put in front of the crate's. The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** It is two short formulas, and needs only Rattle's own `big_endian` and `of_big_endian` beside
  them. `specs/Limbs.antt` says how the code keeps its numbers, and isn't part of what is promised.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new, and no person has read its kernel line by line.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.

- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only if
every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There should be
none.
