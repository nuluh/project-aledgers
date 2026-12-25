# aledge.rs

Yet another budget manager — headless, frontend-ready, and built in Rust.

aledge.rs (A Ledgers) is a framework-agnostic personal finance and budgeting backend with HTTP REST and Model Context Protocol (MCP) as first-class interfaces. Build your own web, mobile, or desktop frontend using any framework, integrate it into existing applications, or manage your finances directly through AI assistants, scripts, and automations.

Headless does not mean frontend-unfriendly. The goal is to provide a complete backend that is ready to power a frontend without prescribing how that frontend is built.

## Design principles

- **Frontend-ready, framework-agnostic.** Provide consistent, documented API contracts that clients can consume independently of their language, framework, or platform.
- **Headless by design.** No mandatory graphical interface or bundled frontend.
- **HTTP REST and MCP first.** Treat both as primary interfaces: REST for conventional applications and integrations, MCP for AI assistants and agents.
- **Built in Rust.** Implement the backend in Rust.
- **One source of truth.** REST and MCP share the same domain logic, validation, authorization, and persistent data.
- **Data ownership.** Prioritize portable financial data and self-hostable deployment.
- **Predictable financial operations.** Use precise monetary arithmetic, explicit write operations, and auditable changes.

## Intended scope

- Accounts and balances
- Income, expenses, and transfers
- Transaction categories
- Budgets and spending limits
- Recurring transactions
- Financial summaries and reports
- Data import and export

## Conceptual architecture

```text
 Web / mobile / desktop clients       AI assistants / agents
 Any frontend framework / scripts          Automations
                 |                              |
             HTTP REST                         MCP
                 |                              |
                 +--------------+---------------+
                                |
                     Shared application layer
                                |
                   Rust finance and budgeting core
                                |
                           Data storage
```

Both interfaces should enforce the same permissions and financial rules. MCP should expose intentional, well-defined operations rather than unrestricted access to the database. Frontends should be able to consume the REST API without depending on MCP or backend implementation details.

## Project status

Early-stage project. A minimal Rust server scaffold exists with a REST health endpoint and MCP health tool. The financial features described above are intended scope, not implemented functionality. Storage, financial API contracts, and deployment details are not yet finalized.

## Development

Install a current stable Rust toolchain, then run:

```sh
cargo run
```

The development server listens on `http://127.0.0.1:8080`.

```sh
curl http://127.0.0.1:8080/health
# {"status":"ok"}
```

For MCP, connect a Streamable HTTP client to `http://127.0.0.1:8080/mcp` and call the read-only `health` tool. Both interfaces use the same shared operation.

```sh
cargo test --workspace
cargo test -p aledgers-users
```

The smoke tests exercise the REST response, MCP initialization, tool discovery, and the health tool. The scaffold is for local development only: it has no authentication, persistence, or financial operations. Do not expose it publicly.

### User identity library

`aledgers-users` is an independently importable, dependency-free Rust crate.
It maps an authenticated identity's issuer and subject to a stable ID within
one in-memory registry. It does not validate tokens, persist users, or expose
REST/MCP user operations yet. Do not use its IDs for persistent financial data.

```rust
use aledgers_users::Users;

let mut users = Users::new();
let id = users.get_or_create("https://accounts.google.com", "12345");
assert_eq!(id, users.get_or_create("https://accounts.google.com", "12345"));
```

Generate its API documentation with `cargo doc -p aledgers-users --no-deps`.

### Layout

- `crates/aledgers-users/` — independent user identity registry
- `src/main.rs` — executable entry point
- `src/lib.rs` — application composition and shared health operation
- `src/rest.rs` — REST adapter (Axum)
- `src/mcp.rs` — MCP adapter (official Rust SDK)
- `tests/smoke.rs` — in-process HTTP and MCP smoke tests

Axum and the Rust MCP SDK are backend implementation choices; neither constrains the frontend framework.

