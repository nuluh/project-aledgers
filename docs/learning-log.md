# Rust learning log

Aledgers is both a financial application and a practical Rust learning project.
The starting point is familiarity with TypeScript, React and Python, not prior
Rust experience.

## How we learn

1. Write the smallest understandable implementation that works.
2. Show how to use it, and explain unfamiliar Rust syntax.
3. Reproduce a mistake or limitation with a concrete example.
4. Introduce a better practice only when it solves that problem.
5. Test the improvement and record the reasoning.
6. Commit useful learning increments, including deliberately simple experiments.
   Clearly label experimental code and its limitations; do not expose it as
   production functionality.

Keep public APIs documented with Rustdoc (`///` and `//!`), including examples,
invariants, and relevant `# Panics` and `# Errors` sections. Prefer runnable
documentation examples. Do not fix every theoretical limitation immediately:
record it and revisit it in the appropriate lesson. Keep dependencies and crate
boundaries minimal, but make meaningful functionality independently importable.

## 01 — User identity (implemented)

Reference: [users foundation](https://github.com/nuluh/project-aledgers/commit/c47634697e96f70296e4a5d3b2bcede56f3204f5).
Source: [aledgers-users](../crates/aledgers-users/src/lib.rs).

Goal: map a trusted external identity to an internal user ID. This is a
dependency-free library, not an OAuth implementation or a financial account.

### Attempt A: a familiar array and function

A TypeScript developer might start with an array of user objects, find by email,
and allocate an ID from its length. The equivalent illustrative Rust code:

```rust
struct User {
    id: u64,
    email: String,
}

fn get_or_create(users: &mut Vec<User>, email: &str) -> u64 {
    for user in users.iter() {
        if user.email == email {
            return user.id;
        }
    }
    let id = users.len() as u64 + 1;
    users.push(User { id, email: email.to_owned() });
    id
}
```

This works for a simple append-only collection. Now consider these mistakes:

- IDs 1, 2, 3 exist. Remove ID 1, then add a user. Length + 1 produces ID 3 again.
- Any caller holding the vector can clear it or insert a duplicate ID.
- Alice changes her email. Looking her up by the new email creates another user.
- A plain `u64` user ID can accidentally be passed where an account ID is expected.

These are teaching examples, not separate tested versions of the committed crate.

### Attempt B: a small encapsulated library

The committed implementation addresses those problems with private storage,
a separate increasing counter, the `(issuer, subject)` identity pair, and a
typed ID. It intentionally still uses a vector and linear search.

```rust
use aledgers_users::Users;

let mut users = Users::new();
let alice = users.get_or_create("https://accounts.google.com", "123");
let bob = users.get_or_create("https://accounts.google.com", "456");
assert_ne!(alice, bob);
assert_eq!(alice, users.get_or_create("https://accounts.google.com", "123"));
```

The example assumes a trusted, previously authenticated identity. Never treat
caller-supplied issuer/subject strings or a numeric ID as authentication.

| Rust concept | Familiar analogy / purpose |
| --- | --- |
| `lib.rs`, `pub` | Library entry point and public exports |
| `struct`, `impl` | Data and methods, roughly comparable to a class |
| `Vec<User>` | Growable typed array |
| `&mut self` | Exclusive mutable borrow, not ownership transfer |
| `&str`, `String` | Borrowed text versus owned, growable string |
| `to_owned()` | Allocate owned text for later storage |
| `UserId(u64)` | Newtype; a distinct ID type checked by the compiler |
| `#[derive(...)]` | Compiler-generated trait implementations |
| Final expression without semicolon | Implicit return value |
| `#[test]`, Rustdoc examples | Built-in executable checks |

Verified at the foundation commit: three registry unit tests, two existing
server smoke tests and one Rustdoc example passed offline; the new crate passed
Clippy and documentation generation. GitHub CI also passed.

## 02 — Persistence and recoverable errors (next, planned)

### Experiment: restart the registry

```rust
use aledgers_users::Users;

let mut first = Users::new();
let alice = first.get_or_create("google", "123");
let bob = first.get_or_create("google", "456");
assert_eq!(alice.as_u64(), 1);
assert_eq!(bob.as_u64(), 2);

// Simulate a process restart.
let mut restarted = Users::new();
let bob_after_restart = restarted.get_or_create("google", "456");
assert_eq!(bob_after_restart, alice);
assert_ne!(bob_after_restart, bob);
```

Expected: the new registry assigns Bob ID 1. IDs are registry-local, not durable
identities. Persisting financial records against these IDs would be unsafe.

Next, try saving data to a local file, starting with a straightforward write.
Reproduce an I/O failure by writing to an invalid or unwritable location.
Compare a panic from `unwrap()` with returning a `Result<T, E>` and propagating
errors using `?`. Keep the file-based exercise as a learning increment, not a
claim of production durability.

## Learning backlog (planned, not implemented)

| Limitation or question | Experiment / concept to revisit |
| --- | --- |
| Vector lookup is O(n) | Compare linear lookup with a HashMap using larger input sets |
| Counter overflow panics | Inspect `checked_add` and `expect`; compare a recoverable `Result` |
| Registry resets on restart | File I/O, loading and serialization, durable identity |
| `&mut self` requires exclusive access | Reproduce concurrent registration needs; explore threads, Arc and Mutex |
| File writes can fail or be interrupted | Error propagation, transactions, SQLite constraints and durable IDs |
| Numeric IDs have registry-local meaning | Serialization, data ownership, persistent ID scope |
| Identity input must be trusted | OAuth/OIDC token validation, asynchronous operations |
| REST and MCP are not connected to users yet | Shared authenticated context and a minimal current-user operation |

The proposed learning sequence is file I/O and Result, loading/parsing and
Option, concurrency, SQLite, OAuth, then authenticated REST/MCP integration.
Collection performance and panic handling can be explored when helpful.
The ordering is flexible; actual requirements determine what ships.

## Production boundary

Do not use the current registry for real financial data or expose the
unauthenticated server publicly. Durable identity, verified authentication,
and ownership enforcement must exist before real multi-user financial
operations. No generic storage framework, speculative roles, or additional
crates are required simply to advance a lesson.

## Offline development

With the restored VM environment activated, run:

```sh
cargo test --offline --locked --workspace --all-targets
cargo test --offline --locked --workspace --doc
cargo doc --offline --locked -p aledgers-users --no-deps
```

The local lockfile must reflect the current workspace. Prefer existing vendored
dependencies; deliberately refresh the offline bundle only if a new dependency
is actually required. Keep public APIs documented and preserve the distinction
between expected experiment outcomes and observed test results.
