use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, SystemTime};

struct Exercise {
    id: usize,
    track: &'static str,
    track_title: &'static str,
    crate_name: &'static str,
    rel_dir: &'static str,
    title: &'static str,
    summary: &'static str,
    hints: &'static [&'static str],
}

const EXERCISES: &[Exercise] = &[
    // Track 1: Basics & Ownership (01-05)
    Exercise {
        id: 1,
        track: "01_basics_and_ownership",
        track_title: "Track 1: Basics, Immutability & Ownership",
        crate_name: "ex01_variables_immutability_shadowing",
        rel_dir: "exercises/01_basics_and_ownership/ex01_variables_immutability_shadowing",
        title: "Immutability, Shadowing & Checked Math",
        summary: "let vs let mut, shadowing types, checked arithmetic, tuple destructuring.",
        hints: &[
            "Use `let x = ...; let x = x.len();` to shadow an immutable variable with a new type.",
            "Use `a.checked_add(b)` to return `Option<u32>` instead of panicking/wrapping on overflow.",
            "Destructure tuples with `let (a, b) = pair;`.",
        ],
    },
    Exercise {
        id: 2,
        track: "01_basics_and_ownership",
        track_title: "Track 1: Basics, Immutability & Ownership",
        crate_name: "ex02_ownership_and_moves",
        rel_dir: "exercises/01_basics_and_ownership/ex02_ownership_and_moves",
        title: "Ownership, Move Semantics & Copy",
        summary: "Moving String/Vec vs Copy types, taking/returning ownership, explicit clone.",
        hints: &[
            "Passing a `String` by value moves ownership; return `(String, usize)` if the caller still needs it.",
            "Types deriving `Copy` (like `Point { x: i32, y: i32 }`) duplicate bitwise on assignment instead of moving.",
            "Use `.clone()` explicitly only when you genuinely need two independent heap owners.",
        ],
    },
    Exercise {
        id: 3,
        track: "01_basics_and_ownership",
        track_title: "Track 1: Basics, Immutability & Ownership",
        crate_name: "ex03_borrowing_and_slices",
        rel_dir: "exercises/01_basics_and_ownership/ex03_borrowing_and_slices",
        title: "Borrowing Rules, Slices & NLL",
        summary: "Shared &T vs exclusive &mut T, &str vs String, &[T] vs Vec<T>, non-lexical lifetimes.",
        hints: &[
            "Prefer `&str` and `&[T]` in function parameters over `&String` and `&Vec<T>`.",
            "You can have either any number of `&T` OR one `&mut T` active at a time — never both.",
            "With NLL, a borrow ends at its LAST USE, not necessarily the closing `}`.",
        ],
    },
    Exercise {
        id: 4,
        track: "01_basics_and_ownership",
        track_title: "Track 1: Basics, Immutability & Ownership",
        crate_name: "ex04_structs_enums_pattern_matching",
        rel_dir: "exercises/01_basics_and_ownership/ex04_structs_enums_pattern_matching",
        title: "Structs, Enums & Pattern Matching",
        summary: "Methods (&self, &mut self, self), ADTs with payloads, match guards, let-else.",
        hints: &[
            "Use `let Some(v) = opt else { return ...; };` (let-else) for clean early returns.",
            "Match guards (`Some(x) if x > 0 => ...`) refine enum arms cleanly.",
            "Consuming methods (`self`) enforce one-shot state transitions.",
        ],
    },
    Exercise {
        id: 5,
        track: "01_basics_and_ownership",
        track_title: "Track 1: Basics, Immutability & Ownership",
        crate_name: "ex05_option_result_and_errors",
        rel_dir: "exercises/01_basics_and_ownership/ex05_option_result_and_errors",
        title: "Option, Result, `?` & Custom Error Types",
        summary: "Combinators, `?` error propagation, Display + Error + From implementations.",
        hints: &[
            "Implement `std::fmt::Display` and `std::error::Error` for your custom `AppError` enum.",
            "Implementing `From<ParseIntError> for AppError` lets `?` convert automatically.",
            "Use `opt.ok_or(AppError::Missing)?` to lift `Option` into `Result`.",
        ],
    },

    // Track 2: Intermediate Rust (06-10)
    Exercise {
        id: 6,
        track: "02_intermediate_rust",
        track_title: "Track 2: Intermediate Rust, Traits & Lifetimes",
        crate_name: "ex06_collections_and_hashmaps",
        rel_dir: "exercises/02_intermediate_rust/ex06_collections_and_hashmaps",
        title: "HashMap Entry API, BTreeMap & Borrow Tricks",
        summary: "entry().or_insert_with(), avoiding double lookup/borrow conflicts, BTreeMap ordering.",
        hints: &[
            "`map.entry(key).or_insert(0)` mutates in a single hash lookup without borrow conflicts.",
            "For nested maps (`HashMap<String, Vec<String>>`), use `.entry(k).or_default().push(v)`.",
            "Use `BTreeMap` when deterministic sorted key iteration is required.",
        ],
    },
    Exercise {
        id: 7,
        track: "02_intermediate_rust",
        track_title: "Track 2: Intermediate Rust, Traits & Lifetimes",
        crate_name: "ex07_traits_and_generics",
        rel_dir: "exercises/02_intermediate_rust/ex07_traits_and_generics",
        title: "Traits, Static Dispatch & `dyn Trait`",
        summary: "Generic trait bounds, impl Trait vs dyn Trait object safety, AsRef<str> ergonomics.",
        hints: &[
            "Use `fn foo(s: impl AsRef<str>)` to accept `&str`, `String`, `Cow<str>`, etc. seamlessly.",
            "A trait is dyn-compatible only if methods don't return `Self` or have generic type parameters.",
            "`Vec<Box<dyn Shape>>` stores heterogeneous shapes via dynamic dispatch.",
        ],
    },
    Exercise {
        id: 8,
        track: "02_intermediate_rust",
        track_title: "Track 2: Intermediate Rust, Traits & Lifetimes",
        crate_name: "ex08_iterators_and_closures",
        rel_dir: "exercises/02_intermediate_rust/ex08_iterators_and_closures",
        title: "Custom Iterators, Combinators & Fn/FnMut/FnOnce",
        summary: "Implementing Iterator, lazy ChunkIter/Fibonacci, Fn vs FnMut vs FnOnce bounds.",
        hints: &[
            "Implementing `Iterator` only requires `type Item` and `fn next(&mut self) -> Option<Self::Item>`.",
            "`FnOnce` consumes captured state (callable once); `FnMut` mutates; `Fn` only borrows `&self`.",
            "Prefer `filter_map` and `windows` over manual index loops.",
        ],
    },
    Exercise {
        id: 9,
        track: "02_intermediate_rust",
        track_title: "Track 2: Intermediate Rust, Traits & Lifetimes",
        crate_name: "ex09_lifetimes_and_borrow_splitting",
        rel_dir: "exercises/02_intermediate_rust/ex09_lifetimes_and_borrow_splitting",
        title: "Explicit Lifetimes & Split Borrowing",
        summary: "Multiple lifetimes ('a, 'b), structs borrowing &'a str, splitting &mut slices.",
        hints: &[
            "When returning one of two input references, annotate distinct `'a` and `'b` if their lifetimes are independent.",
            "Use `slice.split_at_mut(mid)` to get two disjoint `&mut [T]` halves simultaneously.",
            "Rust allows borrowing two DIFFERENT fields of a struct mutably at the same time (`(&mut s.a, &mut s.b)`), provided you don't go through `&mut self` methods.",
        ],
    },
    Exercise {
        id: 10,
        track: "02_intermediate_rust",
        track_title: "Track 2: Intermediate Rust, Traits & Lifetimes",
        crate_name: "ex10_closures_hrtb_and_cow",
        rel_dir: "exercises/02_intermediate_rust/ex10_closures_hrtb_and_cow",
        title: "HRTBs (`for<'a>`) & Zero-Alloc `Cow<'a, str>`",
        summary: "Higher-ranked trait bounds for closures and zero-copy Cow borrowed-vs-owned paths.",
        hints: &[
            "`Cow::Borrowed(s)` allocates nothing when no normalization is needed; `Cow::Owned(String)` allocates only when modified.",
            "`for<'a> Fn(&'a str) -> &'a str` lets a function pass short-lived local `&str` references into a closure.",
        ],
    },

    // Track 3: Interior Mutability & Smart Pointers (11-14)
    Exercise {
        id: 11,
        track: "03_interior_mutability_and_smart_pointers",
        track_title: "Track 3: Interior Mutability & Smart Pointers",
        crate_name: "ex11_box_rc_and_weak_cycles",
        rel_dir: "exercises/03_interior_mutability_and_smart_pointers/ex11_box_rc_and_weak_cycles",
        title: "Box<T>, Rc<T> & Breaking Cycles with Weak<T>",
        summary: "Recursive Box AST/List, shared Rc ownership, parent Weak pointers to prevent memory leaks.",
        hints: &[
            "Recursive enums/structs need indirection (`Box<Expr>`) so the compiler knows their finite size.",
            "Use `Rc::downgrade(&parent)` for back-pointers (`Weak<Node>`) so reference counts reach 0 on drop!",
            "Call `weak.upgrade()` to temporarily obtain `Option<Rc<Node>>`.",
        ],
    },
    Exercise {
        id: 12,
        track: "03_interior_mutability_and_smart_pointers",
        track_title: "Track 3: Interior Mutability & Smart Pointers",
        crate_name: "ex12_cell_refcell_interior_mutability",
        rel_dir: "exercises/03_interior_mutability_and_smart_pointers/ex12_cell_refcell_interior_mutability",
        title: "Cell<T>, RefCell<T> & Dynamic Borrow Traps",
        summary: "Copy-based Cell, runtime-checked RefCell, scoping Ref/RefMut drops to avoid BorrowMutError.",
        hints: &[
            "`Cell::get`/`set` works for `Copy` types with zero runtime borrow panics.",
            "Never hold a `Ref` from `.borrow()` across a `.borrow_mut()` call — scope borrows in `{ ... }` or drop explicitly!",
            "Use `try_borrow_mut()` when conflicting dynamic borrows should return an error instead of panicking.",
        ],
    },
    Exercise {
        id: 13,
        track: "03_interior_mutability_and_smart_pointers",
        track_title: "Track 3: Interior Mutability & Smart Pointers",
        crate_name: "ex13_drop_raii_and_zeroize",
        rel_dir: "exercises/03_interior_mutability_and_smart_pointers/ex13_drop_raii_and_zeroize",
        title: "RAII Drop Guards & Secret Zeroization",
        summary: "ScopeGuard running cleanup on normal exit OR panic unwind, plus Drop-based buffer zeroing.",
        hints: &[
            "`impl Drop for ScopeGuard<F>` runs automatically on return, `?` early exit, AND panic unwind.",
            "Add a `dismiss(mut self)` method using `Option<F>` (`.take()`) or `ManuallyDrop` to disarm the guard.",
            "Use `std::ptr::write_volatile` or `fill(0)` + `std::sync::atomic::compiler_fence` in `Drop` so secret zeroing isn't optimized away.",
        ],
    },
    Exercise {
        id: 14,
        track: "03_interior_mutability_and_smart_pointers",
        track_title: "Track 3: Interior Mutability & Smart Pointers",
        crate_name: "ex14_pin_and_self_referential_basics",
        rel_dir: "exercises/03_interior_mutability_and_smart_pointers/ex14_pin_and_self_referential_basics",
        title: "Pin<&mut T>, Unpin & PhantomPinned",
        summary: "Why moving breaks self-referential structs, Box::pin, and safe pinned projections.",
        hints: &[
            "Include `std::marker::PhantomPinned` so your struct is `!Unpin`.",
            "`Box::pin(val)` allocates on the heap and returns `Pin<Box<T>>` that cannot be moved out of safe code.",
            "Inside `unsafe`, `Pin::get_unchecked_mut` lets you initialize the self-pointer after heap pinning.",
        ],
    },

    // Track 4: Concurrency & Sync (15-19)
    Exercise {
        id: 15,
        track: "04_concurrency_and_sync",
        track_title: "Track 4: Fearless Concurrency, Atomics & Sync",
        crate_name: "ex15_threads_scoped_and_channels",
        rel_dir: "exercises/04_concurrency_and_sync/ex15_threads_scoped_and_channels",
        title: "std::thread::scope & mpsc Channels",
        summary: "Borrowing stack slices across threads without Arc/'static using thread::scope, plus mpsc.",
        hints: &[
            "`std::thread::scope(|s| { ... })` joins all spawned threads before returning, so threads can borrow local `&[T]` and `&mut [T]`!",
            "Split a `&mut [T]` into disjoint chunks with `.chunks_mut(chunk_size)` before spawning scoped workers.",
            "Drop all `mpsc::Sender` clones so the receiver's `rx.iter()` terminates cleanly.",
        ],
    },
    Exercise {
        id: 16,
        track: "04_concurrency_and_sync",
        track_title: "Track 4: Fearless Concurrency, Atomics & Sync",
        crate_name: "ex16_arc_mutex_rwlock_deadlocks",
        rel_dir: "exercises/04_concurrency_and_sync/ex16_arc_mutex_rwlock_deadlocks",
        title: "Arc<Mutex>, Deadlock-Free Lock Ordering & Poisoning",
        summary: "Concurrent bank transfers ordered by account ID to eliminate AB-BA deadlocks.",
        hints: &[
            "If Thread 1 locks A then B while Thread 2 locks B then A, they deadlock! Always lock the lower ID first.",
            "If `from.id == to.id`, lock only once (or return early) — locking the same `std::sync::Mutex` twice deadlocks!",
            "Handle `PoisonError` via `.unwrap_or_else(|e| e.into_inner())` if recovering from poisoned locks.",
        ],
    },
    Exercise {
        id: 17,
        track: "04_concurrency_and_sync",
        track_title: "Track 4: Fearless Concurrency, Atomics & Sync",
        crate_name: "ex17_condvar_and_barrier",
        rel_dir: "exercises/04_concurrency_and_sync/ex17_condvar_and_barrier",
        title: "Condvar wait_while & Reusable Sync Barrier",
        summary: "Spurious-wakeup-safe Condvar bounded queue and N-party reusable generation barrier.",
        hints: &[
            "Always use `cvar.wait_while(guard, |state| !predicate(state))` — never a single `wait()` in an `if`.",
            "For a reusable barrier, track a `generation: usize` so slow threads from round G don't slip into round G+1.",
            "Call `notify_all()` when the N-th thread flips `generation` and resets `count = 0`.",
        ],
    },
    Exercise {
        id: 18,
        track: "04_concurrency_and_sync",
        track_title: "Track 4: Fearless Concurrency, Atomics & Sync",
        crate_name: "ex18_atomics_and_memory_ordering",
        rel_dir: "exercises/04_concurrency_and_sync/ex18_atomics_and_memory_ordering",
        title: "Atomics, Acquire/Release & CAS Loops",
        summary: "Lock-free AtomicMax via compare_exchange_weak and Acquire/Release publication.",
        hints: &[
            "`fetch_max` exists in std, or write the `compare_exchange_weak(cur, new, Ordering::AcqRel, Ordering::Acquire)` loop yourself!",
            "Producer writes data then `flag.store(true, Ordering::Release)`; consumer checks `flag.load(Ordering::Acquire)` before reading.",
        ],
    },
    Exercise {
        id: 19,
        track: "04_concurrency_and_sync",
        track_title: "Track 4: Fearless Concurrency, Atomics & Sync",
        crate_name: "ex19_send_sync_and_typestate",
        rel_dir: "exercises/04_concurrency_and_sync/ex19_send_sync_and_typestate",
        title: "Send/Sync Markers & Compile-Time Typestate",
        summary: "PhantomData typestate Connection<Disconnected> -> Connection<Connected> -> Authenticated.",
        hints: &[
            "Parameterize `Connection<State>` with zero-sized marker structs (`Disconnected`, `Connected`) + `PhantomData<State>`.",
            "Consuming methods `fn connect(self) -> Connection<Connected>` make invalid state transitions a compile error!",
            "To make a type `!Send`, embed `PhantomData<*const ()>` or `PhantomData<Rc<()>>`.",
        ],
    },

    // Track 5: Classic & Subtle Rust Gotchas (20-24)
    Exercise {
        id: 20,
        track: "05_rust_gotchas",
        track_title: "Track 5: Classic & Subtle Rust Gotchas",
        crate_name: "ex20_mutex_guard_across_await_and_temporaries",
        rel_dir: "exercises/05_rust_gotchas/ex20_mutex_guard_across_await_and_temporaries",
        title: "Temporary Lifetime Extension & Lock-Across-Await",
        summary: "Why `if let Some(x) = map.lock().unwrap().get(k)` holds the lock for the whole block!",
        hints: &[
            "`if let Some(v) = m.lock().unwrap().get(k) { ... }` keeps the `MutexGuard` alive until the END of the `if`/`else` chain!",
            "Fix by cloning/extracting the value in a short statement `let v = m.lock().unwrap().get(k).cloned();` BEFORE `if let` or `.await`.",
            "Same rule for `match` scrutinees: extract before matching if the body re-locks!",
        ],
    },
    Exercise {
        id: 21,
        track: "05_rust_gotchas",
        track_title: "Track 5: Classic & Subtle Rust Gotchas",
        crate_name: "ex21_panic_safety_and_unwind",
        rel_dir: "exercises/05_rust_gotchas/ex21_panic_safety_and_unwind",
        title: "Exception/Panic Unwind Safety in Mutating APIs",
        summary: "Keeping invariants valid even if a user-supplied closure panics mid-operation.",
        hints: &[
            "If you `mem::take` a `Vec` out of `&mut self` (or `RefCell`), run a user callback `f(&mut item)`, and `f` panics, the `Vec` would be left empty unless a `Drop` guard restores it!",
            "Put a `struct Restore<'a, T>(&'a mut Vec<T>, Vec<T>)` with `impl Drop` that restores items even on unwind.",
        ],
    },
    Exercise {
        id: 22,
        track: "05_rust_gotchas",
        track_title: "Track 5: Classic & Subtle Rust Gotchas",
        crate_name: "ex22_integer_overflow_slices_and_utf8",
        rel_dir: "exercises/05_rust_gotchas/ex22_integer_overflow_slices_and_utf8",
        title: "usize Underflow, UTF-8 Slicing Panics & chunks_exact",
        summary: "Preventing `0usize - 1` panics and mid-codepoint `&s[..n]` panics on multi-byte UTF-8.",
        hints: &[
            "Never slice `&s[..max_bytes]` blindly — walk `.char_indices()` or check `s.is_char_boundary(i)` downward!",
            "Use `len.saturating_sub(k)` instead of `len - k` on `usize`.",
            "Use `.windows(n)` / `.chunks_exact(n)` rather than index math like `0..v.len() - 1` (which panics when `v.is_empty()`!).",
        ],
    },
    Exercise {
        id: 23,
        track: "05_rust_gotchas",
        track_title: "Track 5: Classic & Subtle Rust Gotchas",
        crate_name: "ex23_drop_order_and_hashmap_dos_eq",
        rel_dir: "exercises/05_rust_gotchas/ex23_drop_order_and_hashmap_dos_eq",
        title: "`let _ = guard` Trap, Drop Order & Hash/Eq",
        summary: "Why `let _ = mutex.lock()` drops IMMEDIATELY while `let _g = mutex.lock()` holds till scope end.",
        hints: &[
            "`let _ = expr;` does NOT bind a variable — it drops `expr` immediately on that line!",
            "In `struct`, fields drop in DECLARATION ORDER (top to bottom) — declare dependent guards BEFORE the data they point to!",
            "For custom `PartialEq` + `Hash`, any two values that compare equal MUST produce identical hashes.",
        ],
    },
    Exercise {
        id: 24,
        track: "05_rust_gotchas",
        track_title: "Track 5: Classic & Subtle Rust Gotchas",
        crate_name: "ex24_macro_hygiene_and_generics_gotchas",
        rel_dir: "exercises/05_rust_gotchas/ex24_macro_hygiene_and_generics_gotchas",
        title: "Macro Hygiene, Trailing Commas & Turbofish",
        summary: "Writing hygienic `macro_rules!` (`$crate`, trailing `$(,)?`), and resolving generic ambiguity.",
        hints: &[
            "Accept optional trailing commas with `$( $k:expr => $v:expr ),* $(,)?`.",
            "Wrap multi-statement macro expansions in `{ ... }` so they act as a single expression.",
            "Use turbofish `parse::<i64>()` when type inference is ambiguous.",
        ],
    },

    // Track 6: Async Rust & Boss Concurrency Gauntlet (25-32)
    Exercise {
        id: 25,
        track: "06_async_and_boss_concurrency",
        track_title: "Track 6: Async Rust & Boss Concurrency Gauntlet",
        crate_name: "ex25_futures_by_hand_wakers",
        rel_dir: "exercises/06_async_and_boss_concurrency/ex25_futures_by_hand_wakers",
        title: "Hand-Rolled `Future::poll` & `Waker` Mechanics",
        summary: "Implement a thread-backed Oneshot / Delay Future manually using Pin, Context, and Waker.",
        hints: &[
            "If not ready yet in `poll`, store `cx.waker().clone()` under a mutex BEFORE returning `Poll::Pending`.",
            "When the background event fires (or `complete(val)` is called), set the value, take the `Waker`, unlock, and call `waker.wake()`!",
            "Avoid missed wakeups: re-check readiness after storing the waker (or hold the mutex for both check + waker store).",
        ],
    },
    Exercise {
        id: 26,
        track: "06_async_and_boss_concurrency",
        track_title: "Track 6: Async Rust & Boss Concurrency Gauntlet",
        crate_name: "ex26_async_channels_select_cancellation",
        rel_dir: "exercises/06_async_and_boss_concurrency/ex26_async_channels_select_cancellation",
        title: "`tokio::select!` Cancellation Safety",
        summary: "Collecting batches from two async streams under tick deadlines without dropping buffered items.",
        hints: &[
            "If `tokio::select!` cancels a branch that has already read an item or partially filled a buffer, that work is LOST unless stored outside the `select!`!",
            "Keep `buf: Vec<T>` outside the loop; `mpsc::Receiver::recv` is cancel-safe, while a multi-recv helper `recv_n()` is NOT cancel-safe!",
            "Use `biased;` or drain remaining ready items cleanly when flushing on shutdown.",
        ],
    },
    Exercise {
        id: 27,
        track: "06_async_and_boss_concurrency",
        track_title: "Track 6: Async Rust & Boss Concurrency Gauntlet",
        crate_name: "ex27_async_worker_pool_backpressure",
        rel_dir: "exercises/06_async_and_boss_concurrency/ex27_async_worker_pool_backpressure",
        title: "Bounded Async Worker Pool with Graceful Drain",
        summary: "Bounded mpsc queue, backpressure submit with timeout, and clean shutdown join.",
        hints: &[
            "Spawn `workers` tasks sharing `Arc<tokio::sync::Mutex<mpsc::Receiver<Job>>>` (or a dispatcher task).",
            "To `shutdown`: drop the `Sender` (e.g. `Option<mpsc::Sender>.take()` under lock) so workers drain queued jobs and exit, then `.await` all `JoinHandle`s!",
            "Note: if `submit` holds an `mpsc::Permit` reserved via `tx.reserve().await`, dropping the `tx` stops new submits while existing permits complete cleanly.",
        ],
    },
    Exercise {
        id: 28,
        track: "06_async_and_boss_concurrency",
        track_title: "Track 6: Async Rust & Boss Concurrency Gauntlet",
        crate_name: "ex28_async_singleflight",
        rel_dir: "exercises/06_async_and_boss_concurrency/ex28_async_singleflight",
        title: "Async Singleflight (Drop-Safe Coalescing)",
        summary: "Coalesce concurrent async calls per key; dropping one caller future must NOT abort peers.",
        hints: &[
            "Spawn the shared future onto a Tokio task (`tokio::spawn`) so dropping one caller's `.await` does NOT cancel the in-flight computation for other callers!",
            "Await results via `tokio::sync::watch` or `broadcast` or `Arc<Notify>` + `OnceLock`.",
            "Remember `JoinError::is_panic()` so panics in the spawned task are captured and surfaced cleanly.",
        ],
    },
    Exercise {
        id: 29,
        track: "06_async_and_boss_concurrency",
        track_title: "Track 6: Async Rust & Boss Concurrency Gauntlet",
        crate_name: "ex29_async_rate_limiter_token_bucket",
        rel_dir: "exercises/06_async_and_boss_concurrency/ex29_async_rate_limiter_token_bucket",
        title: "Async Token Bucket Rate Limiter",
        summary: "Lock-free-across-await Token Bucket with reservation, drop-refund guard, and virtual clock.",
        hints: &[
            "NEVER hold `std::sync::MutexGuard` across `.await` (it is `!Send` and deadlocks!). Lock, compute `wait_dur`, reserve tokens, DROP guard, then `sleep(wait_dur).await`.",
            "Wrap the sleeping reservation in a `Drop` guard that refunds tokens if the `acquire().await` future is cancelled/dropped before sleeping finishes!",
        ],
    },
    Exercise {
        id: 30,
        track: "06_async_and_boss_concurrency",
        track_title: "Track 6: Async Rust & Boss Concurrency Gauntlet",
        crate_name: "ex30_fifo_weighted_semaphore",
        rel_dir: "exercises/06_async_and_boss_concurrency/ex30_fifo_weighted_semaphore",
        title: "Async FIFO-Fair Weighted Semaphore",
        summary: "Prevent heavy-waiter starvation; dropping a cancelled head waiter future must wake peers!",
        hints: &[
            "Maintain a `VecDeque<Arc<Waiter>>` under a `std::sync::Mutex`, where each `Waiter` has `weight`, `granted: AtomicBool`, and `Notify`.",
            "Use a `Drop` guard on the waiter future: if dropped BEFORE `granted`, remove from the queue and wake any newly unblocked waiters behind it; if dropped AFTER `granted`, call `release(weight)`!",
        ],
    },
    Exercise {
        id: 31,
        track: "06_async_and_boss_concurrency",
        track_title: "Track 6: Async Rust & Boss Concurrency Gauntlet",
        crate_name: "ex31_actor_supervisor_and_graceful_stop",
        rel_dir: "exercises/06_async_and_boss_concurrency/ex31_actor_supervisor_and_graceful_stop",
        title: "Tokio Actor Mailbox & Panic-Restarting Supervisor",
        summary: "Typed actor mailbox, JoinHandle panic catching, sliding restart window, graceful drain.",
        hints: &[
            "Run the actor loop inside `tokio::spawn`: if the `JoinHandle` returns `Err(e)` where `e.is_panic()`, record timestamp and respawn unless `restarts > max_restarts` within `window`.",
            "Keep the `mpsc::Receiver` inside `Arc<tokio::sync::Mutex<mpsc::Receiver<M>>>` (or pass ownership back on non-panic? On panic, `tokio::sync::Mutex` is NOT poisoned!) so queued messages survive restarts!",
        ],
    },
    Exercise {
        id: 32,
        track: "06_async_and_boss_concurrency",
        track_title: "Track 6: Async Rust & Boss Concurrency Gauntlet",
        crate_name: "ex32_concurrent_dag_executor",
        rel_dir: "exercises/06_async_and_boss_concurrency/ex32_concurrent_dag_executor",
        title: "Async Concurrent DAG Task Scheduler",
        summary: "Cycle detection (Kahn's), max_concurrency Semaphore, dynamic ready queue, fail-fast abort.",
        hints: &[
            "Validate missing deps, self-deps, and cycles with Kahn's algorithm before spawning any tasks.",
            "Spawn ready tasks bounded by `Arc<tokio::sync::Semaphore>` (`acquire_owned().await`), reporting completion `(id, Result)` over an `mpsc` channel to the coordinator loop.",
            "On the first `Err`, abort/cancel remaining tasks cleanly and return the error.",
        ],
    },
];

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("next");
    let rest = if args.len() > 1 { &args[1..] } else { &[] };

    let code = match cmd {
        "help" | "-h" | "--help" => {
            print_usage();
            0
        }
        "list" | "ls" | "status" => cmd_list(),
        "next" => cmd_next(),
        "verify" | "test" | "check" => cmd_verify(rest),
        "hint" => cmd_hint(rest),
        "watch" => cmd_watch(rest),
        "all" => cmd_all(),
        other => {
            if let Some(ex) = find_exercise(other) {
                run_exercise(ex)
            } else {
                eprintln!("error: unknown command or exercise {:?}\n", other);
                print_usage();
                2
            }
        }
    };
    std::process::exit(code);
}

fn print_usage() {
    println!("rust-crucible — Rust training from ownership basics to hardest async & concurrency");
    println!();
    println!("Usage:");
    println!("  cargo run -p crucible -- <command> [args]");
    println!();
    println!("Commands:");
    println!("  list               Show all 32 exercises and PASS/TODO status");
    println!("  next               Run the first unsolved exercise (default)");
    println!("  verify <id|name>   Test one exercise crate (`cargo test -p <crate>`)");
    println!("  hint [id] [level]  Show progressive hints");
    println!("  watch [id|name]    Watch src/lib.rs and re-run tests automatically on save");
    println!("  all                Run `cargo test --workspace --exclude crucible`");
}

fn find_exercise(q: &str) -> Option<&'static Exercise> {
    let q = q.trim();
    if let Ok(id) = q.parse::<usize>() {
        return EXERCISES.iter().find(|e| e.id == id);
    }
    let lower = q.to_lowercase();
    EXERCISES
        .iter()
        .find(|e| e.crate_name.to_lowercase() == lower)
        .or_else(|| {
            EXERCISES.iter().find(|e| {
                e.crate_name.to_lowercase().contains(&lower)
                    || e.title.to_lowercase().contains(&lower)
            })
        })
}

fn test_passes_quiet(ex: &Exercise) -> bool {
    Command::new("cargo")
        .args(["test", "-p", ex.crate_name, "--quiet"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn cmd_list() -> i32 {
    println!("Evaluating all {} exercises (shared workspace target/ makes this fast after first compile)...", EXERCISES.len());
    let mut passed = 0usize;
    let mut last_track = "";
    for ex in EXERCISES {
        if ex.track != last_track {
            println!("\n▸ {} ({})", ex.track_title, ex.track);
            last_track = ex.track;
        }
        let ok = test_passes_quiet(ex);
        let tag = if ok {
            passed += 1;
            "[PASS]"
        } else {
            "[TODO]"
        };
        println!(
            "  {} {:02}  {:<48} {}/src/lib.rs",
            tag, ex.id, ex.title, ex.rel_dir
        );
    }
    println!("\nProgress: {}/{} exercises passed", passed, EXERCISES.len());
    if passed < EXERCISES.len() {
        println!("Run `cargo run -p crucible -- next` to work on the next exercise.");
    } else {
        println!("Congratulations! You conquered the entire Rust Crucible!");
    }
    0
}

fn find_next_unsolved() -> Option<&'static Exercise> {
    EXERCISES.iter().find(|ex| !test_passes_quiet(ex))
}

fn cmd_next() -> i32 {
    match find_next_unsolved() {
        Some(ex) => run_exercise(ex),
        None => {
            println!("All {} exercises pass!", EXERCISES.len());
            0
        }
    }
}

fn cmd_verify(args: &[String]) -> i32 {
    if args.is_empty() {
        return cmd_next();
    }
    let query = args.join(" ");
    match find_exercise(&query) {
        Some(ex) => run_exercise(ex),
        None => {
            eprintln!("error: exercise {:?} not found", query);
            2
        }
    }
}

fn run_exercise(ex: &Exercise) -> i32 {
    println!("══ Exercise {:02}: {} ══", ex.id, ex.title);
    println!("Track: {}", ex.track_title);
    println!("Goal:  {}", ex.summary);
    println!("Edit:  {}/src/lib.rs", ex.rel_dir);
    println!("Tests: {}/tests/tests.rs\n", ex.rel_dir);

    let status = Command::new("cargo")
        .args(["test", "-p", ex.crate_name, "--", "--nocapture"])
        .status();

    match status {
        Ok(s) if s.success() => {
            println!("\n✓ Exercise {:02} passed!", ex.id);
            if ex.id < EXERCISES.len() {
                let next = &EXERCISES[ex.id];
                println!(
                    "  Up next: {:02} — {} ({}/src/lib.rs)",
                    next.id, next.title, next.rel_dir
                );
            }
            0
        }
        _ => {
            println!("\n✗ Exercise {:02} is not passing yet.", ex.id);
            println!("  Need a hint? Run: cargo run -p crucible -- hint {}", ex.id);
            1
        }
    }
}

fn cmd_hint(args: &[String]) -> i32 {
    let ex = match args.first() {
        Some(q) => match find_exercise(q) {
            Some(e) => e,
            None => {
                eprintln!("error: exercise {:?} not found", q);
                return 2;
            }
        },
        None => find_next_unsolved().unwrap_or(&EXERCISES[0]),
    };
    let max_level = args
        .get(1)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(ex.hints.len());

    println!("Hints for {:02}: {} ({}/src/lib.rs)\n", ex.id, ex.title, ex.rel_dir);
    for (i, h) in ex.hints.iter().enumerate() {
        if i + 1 > max_level {
            break;
        }
        println!("  Hint {}: {}", i + 1, h);
    }
    0
}

fn cmd_watch(args: &[String]) -> i32 {
    let pinned = !args.is_empty();
    let mut target = if pinned {
        match find_exercise(&args.join(" ")) {
            Some(e) => e,
            None => {
                eprintln!("error: exercise not found");
                return 2;
            }
        }
    } else {
        match find_next_unsolved() {
            Some(e) => e,
            None => {
                println!("All exercises already pass!");
                return 0;
            }
        }
    };

    let mut last_mod: Option<SystemTime> = None;
    loop {
        let file = format!("{}/src/lib.rs", target.rel_dir);
        if let Ok(meta) = fs::metadata(Path::new(&file)) {
            if let Ok(m) = meta.modified() {
                if last_mod.map(|prev| m > prev).unwrap_or(true) {
                    last_mod = Some(m);
                    print!("\x1B[2J\x1B[1;1H");
                    println!("◉ Watching {} (Ctrl+C to stop)\n", file);
                    let rc = run_exercise(target);
                    if rc == 0 && !pinned {
                        if let Some(next_ex) = find_next_unsolved() {
                            if next_ex.id != target.id {
                                target = next_ex;
                                last_mod = None;
                                println!("\n→ Advancing watch to {:02}: {}...", target.id, target.title);
                                thread::sleep(Duration::from_millis(1200));
                                continue;
                            }
                        } else {
                            println!("\nAll {} exercises complete!", EXERCISES.len());
                            return 0;
                        }
                    }
                }
            }
        }
        thread::sleep(Duration::from_millis(450));
    }
}

fn cmd_all() -> i32 {
    let status = Command::new("cargo")
        .args(["test", "--workspace", "--exclude", "crucible"])
        .status();
    if status.map(|s| s.success()).unwrap_or(false) {
        0
    } else {
        1
    }
}
