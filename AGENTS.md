# Rules for AI agents working in this repository

Binding for every AI tool. [docs/WORKFLOW.md](docs/WORKFLOW.md) holds the rules
shared by all four repositories: style, branches, locks, parallel work, progress,
merge, decisions, tests, protected files. Read it completely before changing
anything. This file holds only what is special here.

| When | Read |
|---|---|
| Take a ticket | [tickets/BOARD.md](tickets/BOARD.md) **on `dev`**, then `rd.md` and `eval.md` of the ticket |
| Create, move or archive a ticket | [tickets/README.md](tickets/README.md) |
| Run or write tests | [docs/TESTING.md](docs/TESTING.md) |
| Scope, order or boundaries of a part | [docs/PRODUCT_PLAN.md](docs/PRODUCT_PLAN.md) |
| Background | [README.md](README.md), [docs/PLAN.md](docs/PLAN.md) |

The protocol is specified in the LoHuWiKa repository (`docs/protocol/`, task
SIL-00). Never change the message set here without changing it there first.

## Hard limits

Details: WORKFLOW.md.

- **Lock first, then work.** Lock = `tickets/NNN-slug/LOCK.md` on `dev`.
- **`main` and tags:** only Henry, or his AI on his explicit order.
- **Never** force-push or delete a permanent branch (`main`, `dev`).
- **Protected files** (this file too): change only with Henry's order or a closed
  decision.
- **Never manipulate tests.** Never loosen a tolerance or limit to make a test
  pass. If one looks wrong, open a decision.
- **No secrets, private data, e-mail addresses or local user paths** in files.

## Every change

- Positive and negative tests. Protocol errors must give an exact error
  message and must never hang; tests use timeouts.
- Licence per folder (see README). Do not copy code from a GPL-3.0 folder into
  a GPL-2.0-only context. `simavr/` code (GPL-3.0) runs as its own program and
  is never linked with QEMU.
- Rust dependencies: no crate that is available only under Apache-2.0, because
  QEMU also contains GPL-2.0-only parts. `ciborium` is therefore blocked.
- No panic on user input. Errors have a stable code and exact text.
- Before every Rust commit: format, lint and licence checks of
  [docs/TESTING.md](docs/TESTING.md), and the tests that WORKFLOW.md, "When to run
  what", asks for.
- Never commit vendor SDKs, ROM images that are not clearly redistributable,
  or anything under ST SLA0044. Download scripts instead.
- English for code, comments, docs and commit messages; commits
  `area: summary` (areas: bridge, cli, qemu, simavr, renode, examples, docs, ci,
  repo, tickets), signed off with `git commit -s`.
- Add an entry with version impact to CHANGELOG.md.
