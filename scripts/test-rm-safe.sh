#!/usr/bin/env bash
# Adversarial tests for scripts/lib/rm-safe.sh.
# Plain bash, no dependencies. Run directly or via ./dev.sh lint.
set -euo pipefail

# shellcheck source-path=scripts
# shellcheck source=lib/rm-safe.sh
source "$(dirname "$0")/lib/rm-safe.sh"

PASS=0
FAIL=0

# expect <expected_exit> <name> <fn> <args...>
# Runs "<fn> <args>" in a subshell; expected_exit is the code it must return.
expect() {
    local expected="$1" name="$2" fn="$3"
    shift 3
    local actual=0
    ( "$fn" "$@" ) >/dev/null 2>&1 || actual=$?
    if [[ "$actual" == "$expected" ]]; then
        PASS=$((PASS + 1))
    else
        FAIL=$((FAIL + 1))
        printf 'FAIL: %s (expected exit %s, got %s)\n' "$name" "$expected" "$actual"
    fi
}

# assert_missing <name> <path> / assert_exists <name> <path>
assert_missing() {
    if [[ ! -e "$2" ]]; then
        PASS=$((PASS + 1))
    else
        FAIL=$((FAIL + 1))
        printf 'FAIL: %s still exists\n' "$1"
    fi
}

assert_exists() {
    if [[ -e "$2" ]]; then
        PASS=$((PASS + 1))
    else
        FAIL=$((FAIL + 1))
        printf 'FAIL: %s is missing\n' "$1"
    fi
}

# Refusals: these must exit non-zero without deleting anything.
expect 1 "empty target"            rm_safe -rf -- ""
expect 1 "filesystem root /"       rm_safe -rf -- "/"
expect 1 "double slash //"         rm_safe -rf -- "//"
expect 1 "root with trailing slash" rm_safe -rf -- "/"
expect 1 "single dot"              rm_safe -rf -- "."
expect 1 "double dot"              rm_safe -rf -- ".."
expect 1 "dot with slash"          rm_safe -rf -- "./"
expect 1 "missing target"          rm_safe -rf

# rm_safe_under refuses escapes from base.
expect 1 "empty target under base"     rm_safe_under /tmp -rf -- ""
expect 1 "root under base"             rm_safe_under /tmp -rf -- "/"
expect 1 "outside base"                rm_safe_under /tmp -rf -- "/etc"
expect 1 "sibling of base"             rm_safe_under /tmp/x -rf -- "/tmp/y"
expect 1 "base itself"                 rm_safe_under /tmp -rf -- "/tmp"
expect 1 "missing base"                rm_safe_under "" -rf -- "/tmp/ok"
expect 1 "missing target under base"   rm_safe_under /tmp -rf

# assert_repo_root refuses non-repo roots.
expect 1 "repo root check on /tmp"  assert_repo_root /tmp
expect 1 "repo root check empty"    assert_repo_root ""
REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
expect 0 "repo root check on repo"  assert_repo_root "$REPO_ROOT"

# Worktree roots: a linked worktree has .git as a FILE (gitdir: pointer), not
# a directory. A real worktree marker must pass; a bare .git file must not.
TMP="$(mktemp -d)"
touch "$TMP/Cargo.toml"
printf 'gitdir: /some/real/gitdir\n' > "$TMP/.git"
expect 0 "repo root check on fake worktree" assert_repo_root "$TMP"
printf 'not a git marker\n' > "$TMP/.git"
expect 1 "repo root check on fake .git file" assert_repo_root "$TMP"
rm -rf -- "$TMP"

# Positive: guarded rm deletes only the intended path.
TMP="$(mktemp -d)"
mkdir -p "$TMP/keep" "$TMP/rmdir/sub"
touch "$TMP/keep/file" "$TMP/rmfile"
expect 0 "rm_safe deletes file"     rm_safe -f -- "$TMP/rmfile"
assert_missing "rmfile after rm_safe" "$TMP/rmfile"
expect 0 "rm_safe_under deletes dir" rm_safe_under "$TMP" -rf -- "$TMP/rmdir"
assert_missing "rmdir after rm_safe_under" "$TMP/rmdir"
mkdir -p "$TMP/sub"
touch "$TMP/a.txt" "$TMP/sub/b.txt"
expect 0 "rm_safe_under deletes two files" rm_safe_under "$TMP" -f -- "$TMP/a.txt" "$TMP/sub/b.txt"
if [[ ! -e "$TMP/a.txt" && ! -e "$TMP/sub/b.txt" ]]; then
    PASS=$((PASS + 1))
else
    FAIL=$((FAIL + 1))
    printf 'FAIL: multi-target files not deleted\n'
fi
expect 0 "rm_safe_under deletes keep dir" rm_safe_under "$TMP" -rf -- "$TMP/keep"
assert_missing "keep dir after rm_safe_under" "$TMP/keep"
assert_exists "tmp base survives" "$TMP"
rm -rf -- "$TMP"

# Guarded rm must never delete a refused target even when a legit one is given.
TMP="$(mktemp -d)"
touch "$TMP/keep"
if ( rm_safe -f -- "" "$TMP/keep" ) >/dev/null 2>&1; then
    FAIL=$((FAIL + 1))
    printf 'FAIL: refused mix executed rm\n'
else
    PASS=$((PASS + 1))
fi
assert_exists "keep survives refused mix" "$TMP/keep"
rm -rf -- "$TMP"
echo ""
echo "rm-safe tests: $PASS passed, $FAIL failed"
[[ "$FAIL" -eq 0 ]]
