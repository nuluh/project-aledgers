# Aledgers

Yet another budget manager, but headless. HTTP REST and MCP first.

Aledgers is a personal finance and budgeting backend designed to be used through APIs rather than a mandatory graphical interface. Manage your finances from your own applications, scripts, automations, or AI assistants without being tied to a particular frontend.

## Design principles

- **Headless by design.** The backend is the product; any web, mobile, or desktop interface is an optional client.
- **REST first.** Expose financial data and operations through a documented HTTP REST API.
- **MCP first.** Treat the Model Context Protocol (MCP) as a first-class interface for AI assistants and agents, not an afterthought.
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
 Apps / scripts / integrations       AI assistants / agents
              |                               |
          HTTP REST                          MCP
              |                               |
              +---------------+---------------+
                              |
                   Shared application layer
                              |
                   Finance and budgeting core
                              |
                         Data storage
```

Both interfaces should enforce the same permissions and financial rules. MCP should expose intentional, well-defined operations rather than unrestricted access to the database.

## Project status

Early-stage project. This README describes the intended direction, not implemented functionality. The technology stack, storage model, API contracts, and deployment details are not yet finalized.
