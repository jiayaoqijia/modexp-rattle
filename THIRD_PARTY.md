# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## evm-rattle

[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7) at commit
`bce29775f6f12dc9f1b207d9915d56b1e7da2fa7`, by the same author, under GPL-3.0.

| Files in `modexp` | From there | Changes |
|:--|:--|:--|
| `src/limbs.rt`, `src/division.rt`, `src/montgomery.rt`, `src/power.rt`, `src/tests.rt` | `modexp` | None |
| `src/lib.rt` | `modexp` | The comments |
| `specs/Limbs.antt` | `modexp` | None |
| `specs/Lib.antt` | `modexp` | The comments, and a line that names the lemmas |
| `specs/Lemmas/Bytes.antt` | `word` | None. `specs/Lemmas.antt`, which names it, is new |
| `proofs/Numbers.antt` | `modexp` | One import |
| The rest of `proofs` | `modexp` | None |

`src/division.rt` divides as Möller and Granlund describe in *Improved division by invariant integers* (2011), and
`src/montgomery.rt` has the product of Peter L. Montgomery, *Modular multiplication without trial division* (1985).

## The Rust crate `aurora-engine-modexp`

[`aurora-engine-modexp`](https://crates.io/crates/aurora-engine-modexp) 1.3.0 by Aurora Labs is under [CC0
1.0](licenses/aurora-engine-modexp/LICENSE-CC0). Its package has no copy of the license, so this is the text by Creative
Commons. The name and the arguments of `modexp` are the crate's, and no code is. `tests/oracle` and `bench/rust` depend
on the crate, and `cargo` downloads it. `tests/oracle` also uses [`num-bigint`](https://github.com/rust-num/num-bigint).

## Standards

`specs/Lib.antt` follows [EIP-198](https://eips.ethereum.org/EIPS/eip-198) and `modexp.py` of Ethereum's
[execution-specs](https://github.com/ethereum/execution-specs/tree/10b6ce9c664e44099bca63387faf88504fa68e1f), which are
under CC0 1.0. It copies no text from there.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
