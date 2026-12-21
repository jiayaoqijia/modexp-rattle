<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">modexp-rattle</h1>

<p align="center">
  <strong>Powers modulo a number of any size, proved correct</strong>
  <br />
  The interface of the Rust crate <a href="https://crates.io/crates/aurora-engine-modexp"><code>aurora-engine-modexp</code></a>, in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20aurora--engine--modexp%201.3.0-10%2C281%20cases-blue" alt="tested against aurora-engine-modexp 1.3.0: 10,281 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://crates.io/crates/aurora-engine-modexp"><img src="https://img.shields.io/badge/port%20of-aurora--engine--modexp-dea584?logo=rust&amp;logoColor=white" alt="port of: aurora-engine-modexp" /></a>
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
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody has
> audited this code for security. It doesn't run in constant time, so don't use it with a secret exponent, such as an
> RSA key. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** the result for every base, exponent and modulus, also for empty ones and for the moduli 0 and 1. **Tested,
> and not proved:** that the numbers are those of the Rust crate and of `num-bigint`.
>
> **Different from the Rust crate:** the result has as many bytes as the modulus, where the crate leaves out the zeros
> in front. **Missing:** the crate's trait `ModExpAlgorithm`. See [what differs](#what-differs-from-the-rust-crate).

`base ^ exponent % modulus` is the step that RSA and Diffie-Hellman are made of, and one of Ethereum's built-in
contracts (EIP-198). Fast code doesn't look like that formula: it cuts the numbers into limbs, keeps them in
Montgomery's form, and treats odd and even moduli apart. This library has one function for it, `modexp`. Its contract is
the formula, and each build proves it for numbers of every length.

```rust
// 3 ^ 200 modulo 1000 is 1, and the result has as many bytes as the modulus.
assert!(modexp(&[3], &[200], &[3, 232]) == [0, 1]);

// A modulus of 0 gives zeros. An empty exponent is 0, and then the result is 1.
assert!(modexp(&[3], &[200], &[0, 0, 0]) == [0, 0, 0]);
assert!(modexp(&[3], &[], &[3, 232]) == [0, 1]);
assert!(modexp(&[3], &[200], &[]) == []);
```

| Claim | Basis |
|:--|:--|
| The result is `base ^ exponent % modulus` in as many bytes as the modulus has | **Proved**, for numbers of every length |
| Nothing panics, and every call ends | **Proved** |
| The numbers are those of the Rust crate | **Tested**, in 10,281 cases |
| How fast it is beside the Rust crate. See [below](#benchmarks) | **Measured**, on one machine |

**Related work.** The code comes from
[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7/modexp), where it
serves Ethereum's contract. Others compute such powers in Rattle too:

- [num-bigint-rattle](https://github.com/jiayaoqijia/num-bigint-rattle) has `BigUint::modpow`. Its contract is the same
  formula, `self ^ exponent % modulus`, for a modulus that isn't 0. For 0 it panics, as its Rust crate does.
- [joshuaTTL/evm-rattle](https://github.com/joshuaTTL/evm-rattle/blob/1d129db617c9990e59bea24f4829e3adf5fc7452/precompiles/src/modexp.rt)
  has Ethereum's contract, with an exact contract for its output.
- [oddurs/curdle](https://github.com/oddurs/curdle/tree/0bae322137ed03f594b7536656d1c9bf7f74d449/bigint) has the power
  for RSA signatures, and its contract bounds the result.

No code here comes from these three.

## Features

- **Proved from the definition**, which is one line of arithmetic, for numbers of every length.
- **Every modulus**: odd ones, even ones, 1 and 0.
- **Montgomery's product and windows** for odd moduli, under the same contract as the plain way for even ones.
- **The bytes of Ethereum's contract**: the result always has the length of the modulus.
- **No `unsafe`**, no axiom and no dependency.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/modexp-rattle.git
cd modexp-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/modexp.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/modexp.txt
```

The first build also checks the proofs of Rattle's standard library. On a machine with 32 cores that others were using
too, `bazel build //...` took 16 minutes for a fresh clone, and most of that was the standard library.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "modexp_rattle")
local_path_override(module_name = "modexp_rattle", path = "../modexp-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@modexp_rattle//modexp",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contract rests on, from [`modexp/specs/Lib.antt`](modexp/specs/Lib.antt). `of_big_endian` is the number that some bytes
spell with the highest first, and `big_endian count n` is n in `count` bytes:

```
power_mod b e m = cond (eqb m 0) 0 (b ^ e % m)

modexp base exponent modulus =
  big_endian (length modulus)
    (power_mod (of_big_endian base) (of_big_endian exponent) (of_big_endian modulus))
```

And this is the whole contract:

```
pub fn modexp(base: &[u8], exponent: &[u8], modulus: &[u8]) -> Vec<u8>
    ensures { result ≡ specs.modexp base.now exponent.now modulus.now }
```

```mermaid
flowchart LR
    src["<b>modexp/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>modexp/specs</b><br/>the power as a formula"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>modexp/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

The result is always the one of the formula. These are the cases at the edge:

| Input | Result |
|:--|:--|
| The modulus is 0 | As many zeros as the modulus has bytes |
| The modulus is empty | No bytes |
| The modulus is 1 | Zeros, since every number is 0 modulo 1 |
| The exponent is empty or 0 | 1, also for a base of 0, or 0 if the modulus is 0 or 1 |
| The base is empty | The same as for a base of 0 |
| There are zeros in front of a number | They change nothing, but the length of the modulus is that of the result |

Nothing panics, and every call ends.

### What is not proved

- How long a call takes. It grows with the length of all three numbers, and there is no limit on them. Set one yourself
  if the input comes from somebody else. Ethereum limits each to 1,024 bytes (EIP-7823), and takes a price that grows
  with them. Neither is part of this library.
- The code guesses each digit of a quotient, and an inverse modulo 2^64. It corrects the first and tests the second, so
  the result is proved whatever they are. How good they are isn't proved.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you want.
  They are the part to review: the contract in [`modexp/src/lib.rt`](modexp/src/lib.rt), and the definition above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that it
  has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and definitions | Proofs |
|--:|--:|--:|
| 645 | 150 | 1,892 |

All but a few lines were proved already, in evm-rattle. That is about three lines of proof for each line of code. Most
are about numbers as lists of limbs, and about Montgomery's product.

## Design

```mermaid
flowchart LR
    in["bytes"] --> limbs["<b>limbs</b> of 64 bits,<br/>the lowest first"]
    limbs --> reduce["<b>base % modulus</b>"]
    reduce --> odd{"modulus odd?"}
    odd -- "yes" --> mont["<b>Montgomery's form</b><br/>a window of the exponent at a time"]
    odd -- "no" --> plain["<b>square and multiply</b><br/>with a division each time"]
    mont --> out["as many bytes<br/>as the modulus"]
    plain --> out
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class limbs,reduce,mont,plain step
    class out done
```

- **Odd moduli** allow Montgomery's product, which needs no division. The exponent is read in digits of several bits,
  and a table has the power for each digit.
- **Even moduli** take a square for each bit of the exponent, and a division after each product. The Rust crate splits
  an even modulus into an odd part and a power of 2, which is faster for long exponents.

## API

| Function | Does |
|:--|:--|
| `modexp(base: &[u8], exponent: &[u8], modulus: &[u8]) -> Vec<u8>` | The power, from numbers in bytes with the highest first |

### What is missing

- The trait `ModExpAlgorithm` and the type `AuroraModExp`, which let a caller of the Rust crate choose another way to
  compute the power.
- What Ethereum's contract does around the power: reading the three lengths, the limit on them and the price.
- A `no_std` build.

### What differs from the Rust crate

- **Zeros in front.** This library gives as many bytes as the modulus has. The Rust crate leaves the zeros out, but for
  one if the result is 0.
- **A modulus of 0.** Here the result is that many zeros. The Rust crate gives no bytes.

The numbers are the same in all cases of the test.

## Use it with an AI model

[`skills/modexp-rattle`](skills/modexp-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/modexp-rattle
/plugin install modexp-rattle@modexp-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/modexp-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Check the RSA step of a signature with this library, and prove that the result is the expected message.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`modexp/src`](modexp/src) | The code, with its contracts |
| [`modexp/specs`](modexp/specs) | The definition, what limbs are, and lemmas about bytes |
| [`modexp/proofs`](modexp/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 10,281 cases, and compares each with what the Rust crate 1.3.0 gave, after zeros are put in
front. The crate `num-bigint` 0.4.6 also gave the same number for each that isn't too slow there. Among the cases are
empty numbers, the moduli 0 and 1, zeros in front, moduli that are odd, even and powers of 2, and limbs of only zeros or
only ones. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Eighteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a modulus of 0 gives no bytes
- a modulus is taken for odd without a test
- a step of the division takes a guess that is one too large
- the limb above a row is lost
- a digit of the exponent has only three of its four bits
- the table of powers starts at the base and not at 1
- the highest digit of the exponent is left out
- for an even modulus, the exponent 0 gives 0
- a modulus of 0 gives as many zeros as the base has bytes
- the result has as many bytes as the base
- a byte is moved by seven bits for each place
- a byte of 255 is written as 0
- a subtraction starts with a borrow
- a number counts as below itself
- a remainder that is too large loses the divisor twice
- a remainder that is too small gets the divisor twice
- a digit of the exponent has a bit of the next one
- Montgomery's product loses the modulus twice

For each, a contract stayed open or a proof failed over the wrong value. Nine more were refused as well, but they aren't
listed: there the build stopped because a proof names a step that the bug had removed or renamed, and that alone says
nothing about a contract.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `aurora-engine-modexp` 1.3.0, compiled by rustc 1.97 with LTO. Rattle
always assumes an x86-64-v3 processor, and the last column lets rustc assume it too.

| Call | Length of the modulus | This library | Rust | Rust with AVX2 and BMI2 |
|:--|:--|--:|--:|--:|
| 65537, odd modulus | 32 bytes | **1.97 µs** | 2.42 µs | 2.40 µs |
| 65537, odd modulus | 128 bytes | **16.5 µs** | 18.4 µs | 19.4 µs |
| 65537, odd modulus | 256 bytes | **51.9 µs** | 68.0 µs | 68.2 µs |
| 65537, odd modulus | 512 bytes | **195 µs** | 243 µs | 254 µs |
| 65537, even modulus | 32 bytes | **2.35 µs** | 3.30 µs | 3.37 µs |
| 65537, even modulus | 256 bytes | **59.2 µs** | 65.5 µs | 69.2 µs |
| as long, odd modulus | 32 bytes | **14.3 µs** | 32.2 µs | 32.7 µs |
| as long, odd modulus | 128 bytes | **750 µs** | 1.10 ms | 1.13 ms |
| as long, odd modulus | 256 bytes | **5.11 ms** | 8.04 ms | 8.12 ms |
| as long, even modulus | 32 bytes | 41.8 µs | **32.2 µs** | 33.3 µs |
| as long, even modulus | 256 bytes | 9.00 ms | **7.51 ms** | 7.76 ms |

"65537" is the public exponent of most RSA keys, and "as long" means an exponent as long as the modulus. For odd moduli
this library takes about half to nine tenths of the crate's time. For even moduli and long exponents the crate is
faster, because it splits the modulus.

These are the best of many runs on a shared cloud machine (Intel Xeon at 2.2 GHz) where other work was running, so small
differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it for RSA?

For the public step, where nothing is secret, it computes the right number. The exponent and the base of a private key
would show in the time that a call takes. Checking a signature also needs a look at the padding, which isn't here.

### Why do the results have zeros in front?

Ethereum's contract gives them that way, and so a caller knows the length. Leave them out if you compare with the Rust
crate.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `aurora-engine-modexp`
there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None is
listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //modexp:modexp.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine before
it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/modexp-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

modexp-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The code comes from
[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7), commit
`bce29775f6f12dc9f1b207d9915d56b1e7da2fa7`, by the same author and under the same license. It is the package `modexp`
there. The code and the proofs are unchanged but for comments and imports. The example, the tests against the Rust crate
and the benchmarks are new.

The interface follows [`aurora-engine-modexp`](https://crates.io/crates/aurora-engine-modexp) by Aurora Labs, which is
under CC0 1.0. Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
