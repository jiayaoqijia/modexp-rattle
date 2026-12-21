---
name: modexp-rattle
description: "Use modexp-rattle, proved modular exponentiation for Rattle. Use when Rattle code (.rt files) computes base ^ exponent % modulus for large numbers in bytes, such as the public step of RSA or Ethereum's contract 0x05, when porting Rust code that uses `aurora-engine-modexp` or `num-bigint`'s `modpow`, or when a proof has to say what such a power is."
license: GPL-3.0-only
---

# modexp-rattle

`base ^ exponent % modulus` for big-endian numbers of any length. The contract is proved, so your own proofs can build
on it.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `modexp-rattle`. If there is none, clone `https://github.com/jiayaoqijia/modexp-rattle.git`
   beside the project.
2. Add the lines below to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.
3. Add `"@modexp_rattle//modexp"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "modexp_rattle")
local_path_override(module_name = "modexp_rattle", path = "../modexp-rattle")
```

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use modexp::modexp;

let power = modexp(&[3], &[200], &[3, 232]);      // vec![0, 1]: 3 ^ 200 % 1000, in two bytes
```

- **All three are bytes with the highest first**, of any length, and may have zeros in front.
- **The result has as many bytes as the modulus.** The Rust crate leaves out the zeros in front.
- **A modulus of 0 gives zeros**, an empty one gives no bytes, and nothing panics. Test for 0 yourself if it is an
  error.
- **An empty exponent is 0**, and x ^ 0 is 1, also for x = 0.
- **Limit the lengths** of what comes from somebody else, since the time grows with all three.
- **It isn't for private keys**, because the time depends on the exponent.

## Prove with it

`Rattle.modexp.specs` has the definition, on lists of bytes:

| Word | Meaning |
|:--|:--|
| `modexp base exponent modulus` | The bytes of the result |
| `power_mod b e m` | `b ^ e % m` for numbers, and 0 if m is 0 |

After `let power = modexp(b, e, m);` the default tactic knows `power ≡ modexp b.now e.now m.now`. This contract follows
from that and from the one of `==`:

```rattle
ghost { from Rattle.modexp.specs use modexp };

#[total]
pub fn opens(signature: &[u8], exponent: &[u8], modulus: &[u8], message: &[u8]) -> bool
    ensures yes { result ≡ true → modexp signature.now exponent.now modulus.now ≡ message.now }
    ensures no { result ≡ false → modexp signature.now exponent.now modulus.now ≢ message.now }
{
    modexp(signature, exponent, modulus).as_slice() == message
}
```

Its default tactic is `(auto, with_elements, with_lists)`, as in
[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt). To speak of the number, use the lemmas on `of_big_endian`
and `big_endian` in `Rattle.core.specs.Lemmas`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which can take half an hour.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
