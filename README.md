# tnum-impl

Tristate numbers track which bits of a value are known or unknown, allowing abstract interpretation to reason about sets of possible values.
This Rust project implements tnum operations and checks whether the eBPF verifier's signed, unsigned, and bitwise register constraints share a common value.

See the [function-flow diagram and worked example](docs/function-flow.md).

Run the tests:

```sh
cargo test
```

## Papers

- [Sound, Precise, and Fast Abstract Interpretation with Tristate Numbers](https://arxiv.org/pdf/2105.05398)
- [Detecting Empty Abstractions and Pruning Dead Paths in the Linux eBPF Verifier with Abstract Step Functions](https://arxiv.org/pdf/2611.23584)
