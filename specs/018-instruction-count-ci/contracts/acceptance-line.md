# Contract: accepting an increase

One line in the message of a commit that belongs to the change:

```text
Bench-Accept: <target> <reason>
```

| Part | Rule |
|------|------|
| `Bench-Accept:` | Starts the line, in this spelling. Blanks and one list mark (`*` or `-`) may come before it, because merging by squash writes the old messages as a list |
| `<target>` | Up to the next blank: a benchmark file, `file::function`, or a full name as in the report |
| `<reason>` | The rest of the line, not empty. Lines after it are not read, and may continue the text |

It can stand anywhere in the message. Several lines are allowed. Example:

```text
Bench-Accept: latlng_rect_bounder::add_latlng_as_latlng_1000 upstream's square root, 6 instructions more per point
```

| Case | Result |
|------|--------|
| Target and reason valid, benchmark over the limit | Accepted; listed with the reason |
| Target valid, nothing over the limit | Mentioned; no effect |
| Another benchmark is over the limit too | That one still fails the check |
| No reason, or still `<reason>` | Fails: "`Bench-Accept: …` gives no reason" with the commit |
| No such benchmark or file | Fails: "no benchmark is called …", with the closest name if there is one |
| Benchmark file exists but was not measured, because `FILES` left it out | Mentioned as not checked; no effect |
| The benchmark's file failed | The failure stays a failure; a name in that file is not judged |
| `*`, `all` or the like | Fails as an unknown name |

When the check fails, it prints one such line for each benchmark over the limit, with `<reason>` to fill in.

On `master`, the commits just pushed are read. A line lost in a squash is not found, and the check fails.
