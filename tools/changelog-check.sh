#!/bin/sh
# Check that CHANGELOG.md is ready for the release of a version: its newest entry is that version,
# with a date and some text. `cargo release` runs it through `make pre-release`.
#
# Usage: tools/changelog-check.sh <version> [<changelog>]
set -eu

version=${1:?usage: changelog-check.sh <version> [<changelog>]}
changelog=${2:-$(dirname "$0")/../CHANGELOG.md}

fail() {
    echo "changelog-check: $1" >&2
    exit 1
}

[ -r "$changelog" ] || fail "cannot read $changelog"

newest=$(grep -m 1 '^## ' "$changelog") || fail "$changelog has no entry"
date=${newest#"## $version ("}
[ "$date" != "$newest" ] || fail "the newest entry must be '## $version (YYYY-MM-DD)', but is '$newest'"
case $date in
    [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]")") ;;
    *) fail "the entry of $version needs a date, '## $version (YYYY-MM-DD)', but is '$newest'" ;;
esac

# The text between the first and the second entry; headings alone do not count.
awk '/^## / { entries++; next } entries == 1 && NF && !/^#/ { found = 1 } END { exit !found }' "$changelog" ||
    fail "the entry of $version is empty"
