# Contributing to noesis

noesis is public and open to contributions. Start with an issue: say what you want to
change or connect, why, and what evidence you have. Pull requests are welcome once an
issue has agreed the direction; small fixes (docs, tests, typos) can go straight to a PR.
Reviews check each change against the discipline below. The one that matters most is
honest scope: say what is demonstrated and what is only designed.

Noesis is in the public domain under the [Unlicense](LICENSE). By contributing, you agree that your
contribution is too. Credit still counts here: say whose work it is, and keep it visible.

## Build & test

```bash
make test        # host suite — node + noesis-core
make fmt         # rustfmt (check with `cargo fmt --all -- --check`)
make clippy      # clippy with warnings denied
make elf         # build the RISC-V type-scripts (nightly + riscv64imac target)
```

The host crates (`node`, `onchain/noesis-core`) share one workspace and lockfile. The
on-VM type-scripts (`onchain/pom-typescript`, `onchain/finalization-typescript`) pin their
own nightly toolchain and the `riscv64imac-unknown-none-elf` target and are built
standalone; rebuilt ELFs are checked in under `node/tests/fixtures/` so the integration
tests run them. `make elf` also stamps their source hashes into
`node/tests/fixtures/SOURCES.sha256`; pre-commit and CI run `scripts/fixture-freshness.py`,
which fails when a script's sources (or the shared `noesis-core`) change without a rebuild.

## Engineering discipline

- **Single source of truth.** Arithmetic both the host and the on-VM scripts must agree
  on lives once in `onchain/noesis-core`; the node re-exports it and a drift-guard test
  asserts equivalence. Don't duplicate a core — re-export it.
- **Determinism on-VM.** No floating point in any rule that runs inside the VM. Use the
  fixed-point cores (Q16.16 / Q32.32); add a drift-guard against the f64 reference.
- **Every security-critical input is consensus-sourced.** Never accept a value the
  transaction assembler can choose for a check; re-derive it and reject what you can't
  reconstruct.
- **Adversarial-first.** New mechanisms ship with a hostile pass that tries to break
  them; pin survivors as named open-gap tests rather than hiding them.
- **Honest scope.** Distinguish *demonstrated* from *designed*. Deploy-coupled paths are
  pinned as honest TODOs, not claimed as enforced.

## Repo hygiene gates (enforced on commit)

- `scripts/doc-coherence.py` — documentation test-count / claim coherence with the code.
- `scripts/study-guide.py` — keeps `STUDY-GUIDE.md` regenerated from the repo.

Run `python scripts/doc-coherence.py --stamp` and `python scripts/study-guide.py` before
committing if either reports drift.
