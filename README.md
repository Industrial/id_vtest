# id_vtest

`vtest` runs the tests a change reaches, and says why each one was picked.

## Use

```sh
vtest select  [--base REF] [--lcov FILE]   # the tests the change reaches, and why
vtest run     [--base REF]                 # run them through vrun
vtest mutants [--base REF]                 # cargo-mutants on the functions the change touches
vtest --version | --help
```

The change is the work tree against `HEAD`, untracked files included. With
`--base REF` it is the work tree against the merge base of `REF` and `HEAD`, so
a branch shows what it added, not what `REF` gained since.

```text
$ vtest select
vtest: 1 changed against HEAD; 3 of 4 packages
  a  unit x y; integration tests: changed a/src/x.rs
  b  all tests: depends on a
  d  all tests: depends on a
skipped NOTES.txt: no code names it
```

`run` prints the same lines, one `vtest: <command>` line per command, and the
runner's output through [vrun](https://github.com/Industrial/id_vrun) when
`vrun` is on PATH. It ends with `vtest: N selected, exit S in T s` and exits with
the runner's status. The runner is `cargo nextest` when it is installed, else
`cargo test` with filters. A repository with no `Cargo.toml` and with
`*.assay.nix` suites runs `assay run SUITE` for each suite it selects.

## How it decides

The selection is sound or full. A test is left out only when the facts prove
the change cannot reach it. When they cannot prove that, the test stays in.
When nothing can be decided, every test is selected and the reason is printed.

| Changed | Selected |
|---|---|
| `Cargo.lock`, the root `Cargo.toml`, `rust-toolchain*`, `.cargo/config*`, `.config/nextest.toml` | everything |
| a package's `Cargo.toml` or build script, or code it holds outside any target directory | that package whole, and every package depending on it |
| code in a library or binary's source directory | that package's unit tests in the modules the change reaches, all its integration tests, and every dependent package whole |
| code of a test, bench or example target | that package's integration tests |
| any other file | counts as the code files naming it (`git grep -F` on its file name); data under `tests/` that nothing names selects its package whole; anything else nothing names is skipped and listed |

Packages come from `cargo metadata --no-deps`. Dependents follow path
dependencies between members, dev-dependencies included, to a fixed point.

Modules come from [vctx](https://github.com/Industrial/id_vctx)'s code index
(`vctx impact FILE --limit 1000`). A module is reached when it is the changed
file, imports it (directly or through others), uses a name only the changed file
defines, or imports a file that does. The modules become test-path filters:
`src/a/b.rs` becomes `a::b::`, and `src/x.vlt` becomes `x::`. A module the crate
root does not declare, a changed crate root, a crate root with tests of its own,
or an answer that is missing, cut short or refused selects all of that package's
unit tests. Without vctx, a reached package runs whole.

Doc tests: `cargo nextest` does not run them. Under `cargo test`, a package
selected whole runs them, and a filtered package runs only its unit and
integration targets.

### Coverage

When `target/cov.lcov` (or `--lcov FILE`) is newer than every changed file,
`select` and `run` also print the changed lines no test runs:

```text
changed lines no test runs (target/cov.lcov):
  src/walk.vlt 40-42
```

`id_vcov report --format lcov` maps the lcov onto `.vlt` lines when `id_vcov` is
on PATH. Otherwise the lcov is read as it is, which covers `.rs` files. Coverage
only adds this report: it never removes a test from the selection.

### Mutants

`vtest mutants` runs `cargo mutants --in-diff` on the change's diff, in a
scratch directory. It prints one line of counts, then every missed or timed-out
mutant. It exits 1 when one survived, and 2 when cargo-mutants is not installed
or wrote no results. It mutates `.rs` only: `.vlt` sources become Rust in
`OUT_DIR`, which cargo-mutants does not mutate. Untracked files are not in the
diff.

With Nix: `nix run github:Industrial/id_vtest`. With cargo: `cargo install id_vtest`.

## Development

```sh
devenv shell -- check       # fmt, clippy -D warnings, tests, cargo package
devenv shell -- check-nix   # alejandra, nix flake check
devenv shell -- coverage    # cargo llvm-cov, then id_vcov check against coverage.toml
devenv test                 # check and check-nix: the CI gate
```

The tests in `tests/vlt/cli.vlt` need `git` and `cargo` on PATH.

## License

MIT
