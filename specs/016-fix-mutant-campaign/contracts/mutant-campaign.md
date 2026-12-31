# Contract: The Mutant Campaign

Extends the commands of spec 001 (`contracts/verify-commands.md`) and the `Test:` header of spec 007.
What is not listed here stays as it is.

## Command

`make verify-mutants [M="<ids or patterns>"]`, or `verify/run-mutants.sh <ids or patterns>`.

| Exit | Meaning |
|------|---------|
| 0 | no mutant survived and none ended in an error (`no-verdict` is allowed) |
| 1 | at least one survived or ended in an error |
| 2 | nothing ran: a bad selection or a bad header |

Standard output has one line per mutant, `<id> <outcome>`, then the summary
`run-mutants: N killed, N survived, N no-verdict, N error`. Both formats are unchanged. Outcomes
follow [data-model.md §3](../data-model.md).

## Patch headers

| Header | Meaning |
|--------|---------|
| `Mutant` | the id, equal to the file's |
| `Targets` | the properties the defect breaks |
| `Expect-Fail` | harnesses that must fail; empty when tests decide |
| `Test` | `<directory> <cargo test arguments>`; repeatable |
| `Defect` | one sentence |
| `Tier` | `slow`: weekly harnesses, **or per-change harnesses that need the longer limit to fail** |
| `Memory`, `Debug-Assertions` | unchanged |

At least one of `Expect-Fail` and `Test` selects a check. An `Expect-Fail` harness listed in
`known-timeouts.txt` should be named only when nothing else can decide the mutant.

## Logs

In `verify/target/mutant-worktrees/`:

| Log | Name |
|-----|------|
| a harness | `<id>.<module>.<harness>.log` |
| a test | `<id>.test<N>.<directory>.log`, `N` from 1 in header order, `/` in the directory as `_` |
| applying the patch | `<id>.apply.log` |

- No name contains `" : < > | * ?` or a line break.
- Two checks of one mutant never share a log.
- A message that names a log gives exactly its path.

## `verify/MUTANTS.md`

`| Id | Defect | Targets | Expect-Fail | Test | Outcome |`

- `Expect-Fail` holds proofs and `Test` holds tests. A cell with nothing in it is `–`.
- Several `Test` headers are joined with `; `. A `|` inside a cell is escaped.
- `Outcome` stays the last column, so earlier outcomes are still read and kept for mutants that did
  not run.
