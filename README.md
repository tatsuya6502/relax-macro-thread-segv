# Relax: a thread started by a proc macro faults after the macro world is freed

A minimal reproduction for [makepad/relax](https://github.com/makepad/relax). It uses std only: no dependency outside this workspace.

- `macros`: a function-like proc macro, `start_background_thread!()`, that starts a thread and returns at once. The thread sleeps in a loop and never ends.
- `app`: a binary crate that calls the macro once, at item position.

Under cargo the program builds, runs and tests normally. Under Relax, `relax check`, `relax run` and `relax test` all end with signal 11 right after the load, with `fault outside JIT code, not contained`.

## Tested with

| Relax revision | Platform | Result |
|---|---|---|
| [`a1de1bddb96c2267c649a7cdfd2e17504a3d82f3`](https://github.com/makepad/relax/commit/a1de1bddb96c2267c649a7cdfd2e17504a3d82f3) (2026-12-20) | Linux aarch64 | `check`, `run` and `test` end with signal 11. `run` and `test` fault in JIT code that is gone (`pc` in no image); `check` mostly faults in Relax's compiler thread instead (`pc` in `jit::Unit` or `jit::code_mem` code) |
| [`044548143c2c52f8a9b96765ab65a630052bb6fc`](https://github.com/makepad/relax/commit/044548143c2c52f8a9b96765ab65a630052bb6fc) (2026-12-08) | Linux aarch64 | `check`, `run` and `test` end with signal 11, `pc` in no image |
| `044548143c2c52f8a9b96765ab65a630052bb6fc` | macOS arm64 | `check`, `run` and `test` end with signal 10 (bus error), `pc` in no image |

Not tried on x86-64.

## Run

Build Relax as its `CONTRIBUTING.md` says, then from this folder:

```sh
cargo check                                    # Finished
cargo run -p app                               # hello
cargo test                                     # 1 passed

cd app
/path/to/relax/target/release/relax check --verbose --no-serve app
/path/to/relax/target/release/relax run app
/path/to/relax/target/release/relax test app
```

No database, network or other service is needed.

## What it stands for

The pattern comes from sqlx's `query!` macros (sqlx-macros-core 0.8.6), which keep a Tokio current-thread runtime in a `static` to cache their database connection. When `DATABASE_URL` names a host (`localhost`), Tokio resolves it on a blocking-pool thread, which outlives the macro call and parks for its 10 s keep-alive. Here a plain `std::thread::spawn` stands in for that thread.
