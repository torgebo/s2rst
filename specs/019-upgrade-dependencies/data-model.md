# Data model: Upgrade dependencies

No data structures change. One record is kept, in [result.md](result.md):

**Held-back dependency** (FR-009): name; where it is used; version in use; latest version; reason (what
fixes it, or what an upgrade would break). Every direct dependency is either at its latest release or
in this list.
