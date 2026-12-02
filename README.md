# rust-crucible

> A progressive, test-verified Rust training arena — from `let` vs `let mut` and ownership through lifetimes, smart pointers, interior mutability, fearlessly concurrent sync/atomics, Rust footguns, and async Tokio boss challenges.

Every `src/lib.rs` starts as **comment-guided `todo!()` stubs** so you write all implementations yourself and fight the borrow checker directly.

## Prerequisites (Installing Rust)

If `cargo` / `rustc` aren't installed yet:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

## Ultra-Fast Build Times Setup

`rust-crucible` is already structured as a **single shared Cargo workspace** with:
- Zero heavy proc-macro crates for Tracks 1–5 (pure `std`).
- `debug = "line-tables-only"` and `[profile.dev.package."*"] opt-level = 1` in [Cargo.toml](Cargo.toml), so dependencies compile once and incremental single-exercise tests rebuild fast.

To make rebuilds & linking even faster on Linux (see [.cargo/config.toml](.cargo/config.toml)):

1. **Fast Linkers (`wild` or `mold`)** — eliminates single-threaded `ld` link bottlenecks:
   - **`wild`** (incremental Rust linker) or **`mold`** (multi-threaded C++ linker): install via package manager or `cargo install wild-linker`, then uncomment the `[target.x86_64-unknown-linux-gnu]` block in `.cargo/config.toml`.
2. **Cranelift Dev Backend (`rustc_codegen_cranelift`)** — replaces LLVM for fast debug codegen:
   - `rustup toolchain install nightly && rustup component add rustc-codegen-cranelift-preview --toolchain nightly`
   - Uncomment the `[unstable]` / `[profile.dev]` Cranelift lines in `.cargo/config.toml`.
3. **`rustd` (Dioxus Labs Compiler Daemon)** — keeps workspace analysis in memory and caches compiled functions on disk for rapid edit-test loops (`cargo rustd test -p <crate>`).
   - *Note:* `rustd` is experimental, pins a specific toolchain, and skips full borrow-checker diagnostics on incremental cached passes — use standard `cargo check` / `cargo test` when working through borrow-checker exercises so you get full `rustc` error explanations!
4. **`sccache` & `cargo-nextest`** — shared compilation cache + faster parallel test execution.

## Quick Start

```bash
# 1. View all 32 exercises and PASS / TODO status
cargo run -p crucible -- list

# 2. Run the first unsolved exercise
cargo run -p crucible -- next

# 3. Auto-rerun tests on file save and advance when an exercise passes
cargo run -p crucible -- watch

# 4. Verify a specific exercise by ID, crate name, or keyword
cargo run -p crucible -- verify 1
cargo run -p crucible -- verify singleflight

# 5. Reveal progressive hints without spoiling the code
cargo run -p crucible -- hint 28 1
cargo run -p crucible -- hint 28

# 6. Run a single crate directly with Cargo
cargo test -p ex09_lifetimes_and_borrow_splitting
```

## Curriculum (32 Exercises across 6 Tracks)

### Track 1: Basics, Immutability & Ownership (`01_basics_and_ownership`)
1. **Immutability, Shadowing & Checked Math** — `let` vs `let mut`, shadowing, `checked_add`, `saturating_add`
2. **Ownership, Move Semantics & `Copy`** — moving heap values vs `Copy` structs
3. **Borrowing Rules, Slices & NLL** — `&T` vs `&mut T`, `&str`/`&[T]`, non-lexical lifetimes
4. **Structs, Enums & Pattern Matching** — `&self`/`&mut self`, ADTs, exhaustive `match`, `let-else`
5. **Option, Result, `?` & Custom Error Types** — `Display`, `Error::source`, `From`, `?`

### Track 2: Intermediate Rust, Traits & Lifetimes (`02_intermediate_rust`)
6. **HashMap Entry API, BTreeMap & Borrow Tricks** — `entry().and_modify().or_insert()`, sorted maps
7. **Traits, Static Dispatch & `dyn Trait`** — `impl Trait` vs `Vec<Box<dyn Shape>>`, `AsRef<str>`
8. **Custom Iterators, Combinators & `Fn`/`FnMut`/`FnOnce`** — `Iterator::next`, `.windows(2)`, closure traits
9. **Explicit Lifetimes & Split Borrowing** — independent `'a`/`'b`, `split_at_mut`, disjoint struct fields
10. **HRTBs (`for<'a>`) & Zero-Alloc `Cow<'a, str>`** — higher-ranked closures and borrowed-vs-owned paths

### Track 3: Interior Mutability & Smart Pointers (`03_interior_mutability_and_smart_pointers`)
11. **`Box<T>`, `Rc<T>` & Breaking Cycles with `Weak<T>`** — recursive AST + leak-free tree back-links
12. **`Cell<T>`, `RefCell<T>` & Dynamic Borrow Traps** — avoiding `BorrowMutError` panics
13. **RAII `Drop` Guards & Secret Zeroization** — `ScopeGuard::dismiss`, `Drop` zeroing
14. **`Pin<Box<T>>`, `Unpin` & `PhantomPinned`** — pinning self-referential structs in place

### Track 4: Fearless Concurrency, Atomics & Sync (`04_concurrency_and_sync`)
15. **`std::thread::scope` & `mpsc` Channels** — borrowing stack slices across threads without `Arc`
16. **`Arc<Mutex>`, Deadlock-Free Lock Ordering & Poisoning** — global lock ordering & self-transfer guard
17. **`Condvar::wait_while` & Reusable Sync Barrier** — spurious wakeups & generation isolation
18. **Atomics, `Acquire`/`Release` & CAS Loops** — `compare_exchange_weak` lock-free `AtomicMax`
19. **`Send`/`Sync` Markers & Compile-Time Typestate** — `Client<Disconnected>` -> `Connected` -> `Authenticated`

### Track 5: Classic & Subtle Rust Gotchas (`05_rust_gotchas`)
20. **Temporary Lifetime Extension & Lock-Across-Await** — `if let` holding `MutexGuard` deadlock trap
21. **Exception/Panic Unwind Safety in Mutating APIs** — restoring `mem::take` state on panic unwind
22. **`usize` Underflow, UTF-8 Slicing Panics & `chunks_exact`** — `is_char_boundary` & `.windows(2)`
23. **`let _ = guard` Trap, Drop Order & `Hash`/`Eq`** — `_guard` vs `_`, case-insensitive `Hash` invariant
24. **Macro Hygiene, Trailing Commas & Turbofish** — hygienic `macro_rules!` & `::<T>`

### Track 6: Async Rust & Boss Concurrency Gauntlet (`06_async_and_boss_concurrency`)
25. **Hand-Rolled `Future::poll` & `Waker` Mechanics** — custom `Oneshot` future without `async/await`
26. **`tokio::select!` Cancellation Safety** — zero-loss multi-channel batching across ticks
27. **Bounded Async Worker Pool with Graceful Drain** — backpressure timeout & clean shutdown
28. **Async `Singleflight` (Drop-Safe Coalescing)** — surviving single-caller future drops & task panics
29. **Async Token Bucket Rate Limiter** — no `std::sync::Mutex` across `.await` + `Drop` reservation refund
30. **Async FIFO-Fair Weighted Semaphore** — head-drop unblocking peers & concurrent-grant refund
31. **Tokio Actor Mailbox & Panic-Restarting Supervisor** — `JoinError::is_panic()`, sliding restart window
32. **Async Concurrent DAG Task Scheduler** — Kahn's cycle detection, dynamic ready queue, fail-fast abort
