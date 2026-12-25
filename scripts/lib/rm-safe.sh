#!/usr/bin/env bash
# Disaster-prevention helpers for destructive filesystem operations.
#
# Source (idempotently) from dev.sh modules or standalone scripts:
#   source "$(dirname "${BASH_SOURCE[0]}")/lib/rm-safe.sh"
#
# Every filesystem rm in this repo must go through rm_safe / rm_safe_under so
# an empty or mis-expanded shell variable can never delete "/", the repo, or
# anything outside its expected base directory.

if ! declare -F rm_safe >/dev/null 2>&1; then

_rm_die() {
    if declare -F err >/dev/null 2>&1; then
        err "$1"
    else
        printf 'ERROR: %s\n' "$1" >&2
    fi
    exit 1
}

# Refuse empty, filesystem-root, and dot targets (trailing slashes stripped).
_rm_check_target() {
    local t="${1:-}"
    [[ -n "$t" ]] || _rm_die "rm guard: refusing empty target"
    t="${t%/}"
    [[ "$t" != "/" ]] || _rm_die "rm guard: refusing filesystem root: $t"
    case "$t" in
        .|..) _rm_die "rm guard: refusing target: $t" ;;
    esac
}

# rm guarded against empty/root/dot targets.
# Usage: rm_safe -rf -- "$path" [more paths...]
rm_safe() {
    local flags=()
    while [[ $# -gt 0 ]]; do
        case "$1" in
            --) shift; break ;;
            -*) flags+=("$1"); shift ;;
            *) break ;;
        esac
    done
    [[ $# -gt 0 ]] || _rm_die "rm guard: missing target"
    local target
    for target in "$@"; do
        _rm_check_target "$target"
    done
    command rm "${flags[@]}" -- "$@"
}

# rm confined to a base directory: every target must live under "$base".
# Usage: rm_safe_under "$ROOT" -rf -- "$ROOT/data/reports"
rm_safe_under() {
    local base="${1:?rm guard: missing base}"; shift
    local flags=()
    while [[ $# -gt 0 ]]; do
        case "$1" in
            --) shift; break ;;
            -*) flags+=("$1"); shift ;;
            *) break ;;
        esac
    done
    [[ $# -gt 0 ]] || _rm_die "rm guard: missing target"
    local target
    for target in "$@"; do
        _rm_check_target "$target"
        case "$target" in
            "$base"/*) : ;;
            *) _rm_die "rm guard: $target is not under $base" ;;
        esac
    done
    command rm "${flags[@]}" -- "$@"
}

# Abort unless "$1" looks like the repo root. Call before any destructive op
# that derives paths from ROOT / SCRIPT_DIR so a mis-resolved base cannot
# point at "/", a homedir, or some other directory.
assert_repo_root() {
    local root="${1:?rm guard: missing root}"
    local marker=""
    if [[ -f "$root/.git" ]]; then
        marker="$(head -c 7 "$root/.git" 2>/dev/null || true)"
    fi
    if [[ ! -f "$root/Cargo.toml" || ( ! -d "$root/.git" && "$marker" != "gitdir:" ) ]]; then
        _rm_die "rm guard: $root is not the repo root; refusing destructive op"
    fi
}

fi
