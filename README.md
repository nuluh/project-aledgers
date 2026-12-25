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

Early-stage project. Rust is the implementation language. This README describes the intended direction, not implemented functionality. The Rust framework, storage model, API contracts, and deployment details are not yet finalized.
