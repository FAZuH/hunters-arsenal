#!/usr/bin/env bash

# Development helper script
# Usage: ./dev.sh [command1] [command2] ...
#   commands: format | lint | test | build | dev [port] | ci | ci-format | ci-test | ci-build | docs | all | help
#   plus any commands provided by modules (dev-*.sh, dev/*.sh, scripts/dev-*.sh)
#   Multiple commands can be specified and will execute left to right

set -e

# Resolve script directory so module discovery works from any CWD
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
inf() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

scs() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

err() {
    echo -e "${RED}[ERROR]${NC} $1"
}

wrn() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

# --- Module registry ---
# Modules define cmd_<name>() functions (hyphens in the command name map to
# underscores) and register a one-line help description via dev_desc.

declare -A CMD_DESCS
declare -a CMD_ORDER

dev_desc() {
    local cmd="$1"
    local desc="$2"
    if [[ -z "${CMD_DESCS[$cmd]+x}" ]]; then
        CMD_ORDER+=("$cmd")
    fi
    CMD_DESCS[$cmd]="$desc"
}

# --- Project config ---
# Guarded rm for destructive ops (house rule: every rm goes through rm-safe).
# shellcheck source=scripts/lib/rm-safe.sh
source "${SCRIPT_DIR}/scripts/lib/rm-safe.sh"

# Optional dev.conf files set env vars for core commands. Same locations and
# precedence as modules (scripts/dev.conf, dev/dev.conf, dev.conf; last wins),
# but loaded before core commands so help text can reflect the config.

load_config() {
    local pat f
    for pat in "scripts/dev.conf" "dev/dev.conf" "dev.conf"; do
        shopt -s nullglob
        for f in ${SCRIPT_DIR}/${pat}; do
            [ -f "$f" ] || continue
            inf "Loading config: ${f#"${SCRIPT_DIR}/"}"
            # shellcheck disable=SC1090 # config is discovered at runtime
            # Same rule as discover_modules: one bad file must not take dev.sh
            # down, and this runs first, so an unguarded failure here would stop
            # the module pass from ever running.
            if ! source "$f"; then
                wrn "config failed to load, skipping: ${f#"${SCRIPT_DIR}/"}"
            fi
        done
        shopt -u nullglob
    done
}

load_config

# --- Core commands ---

cmd_format() {
    inf "Formatting code..."
    cargo +nightly fmt --all
    scs "Formatting completed"
}
dev_desc format "Format code with \"cargo +nightly fmt --all\""

cmd_lint() {
    inf "Linting code..."
    cargo clippy --workspace --all-targets --all-features --no-deps --fix --allow-dirty
    cmd_lint_shell
    scs "Linting completed"
}
dev_desc lint "Run linter with \"cargo clippy --all-targets --all-features --no-deps --fix --allow-dirty\" + shell lint"

cmd_lint_shell() {
    inf "Linting shell scripts..."
    bash -n dev.sh scripts/*.sh scripts/lib/*.sh
    shellcheck -x dev.sh scripts/*.sh scripts/lib/*.sh
    inf "Running rm-safe guard tests..."
    bash scripts/test-rm-safe.sh
    scs "Shell scripts clean"
}
dev_desc lint-shell "bash -n + shellcheck + rm-safe guard tests on dev.sh and scripts/"

cmd_test() {
    inf "Running tests..."
    cargo test --workspace --all-targets --all-features --no-fail-fast
    scs "Tests completed"
}
dev_desc test "Run tests with \"cargo test --all-features --no-fail-fast\""

cmd_ci_format() {
    inf "Checking format..."
    cargo +nightly fmt --all -- --check
    scs "Format check passed"
}

cmd_ci_test() {
    inf "Building Tailwind CSS..."
    tailwindcss -i input.css -o assets/tailwind.css
    inf "Running Cargo check..."
    cargo check --features server
    inf "Linting code..."
    cargo clippy --all-features --all-targets --no-deps -- -D warnings
    inf "Building docs..."
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --features server
    inf "Running tests..."
    cargo test --features server --no-fail-fast
    scs "Test checks passed"
}

cmd_ci_build() {
    inf "Building Tailwind CSS..."
    tailwindcss -i input.css -o assets/tailwind.css
    inf "Running Cargo check..."
    cargo check --all-features
    inf "Linting code..."
    cargo clippy --all-features --all-targets --no-deps -- -D warnings
    inf "Building release with dx..."
    DIOXUS_PUBLIC_DIR=public dx build --release --debug-symbols=false
    scs "Build checks passed"
}

cmd_ci() {
    inf "Running CI checks..."
    cmd_ci_format
    cmd_ci_test
    cmd_ci_build
    scs "CI checks completed"
}
dev_desc ci "Run the same checks as CI"
dev_desc ci-format "Check formatting with \"cargo +nightly fmt --all -- --check\""
dev_desc ci-test "Run CI test checks with \"cargo test --features server --no-fail-fast\""
dev_desc ci-build "Run CI build checks with \"dx build --release --debug-symbols=false\""

cmd_build() {
    inf "Building release..."
    tailwindcss -i input.css -o assets/tailwind.css
    if [ -n "${DEV_BINARY:-}" ]; then
        # --debug-symbols=false: dx defaults it to true, which makes wasm-opt
        # re-emit DWARF and crash on recent rustc versions.
        dx build --release --fullstack --debug-symbols=false
        # Run-binary mode serves the built public dir, not the source asset_dir
        # that dx serve uses. Copy static assets so raw /assets/* paths (e.g.
        # tailwind.css) resolve for the compiled binary.
        local bin="${DEV_BINARY}" public_dir assets_dir
        [[ "${bin}" != /* ]] && bin="${SCRIPT_DIR}/${bin}"
        public_dir="$(dirname "${bin}")/public"
        assets_dir="${SCRIPT_DIR}/assets"
        if [ -d "${assets_dir}" ]; then
            inf "Copying static assets to ${public_dir#"${SCRIPT_DIR}/"}/assets..."
            mkdir -p "${public_dir}/assets"
            cp -a "${assets_dir}/." "${public_dir}/assets/"
        fi
    else
        dx build --release
    fi
    scs "Release build completed"
}

if [ -n "${DEV_BINARY:-}" ]; then
    dev_desc build "Build release with \"tailwindcss + dx build --release --fullstack\""
else
    dev_desc build "Build release with \"tailwindcss + dx build --release\""
fi

cmd_docs() {
    inf "Compiling Mermaid diagrams..."

    if ! command -v opencode-diagram.sh &> /dev/null; then
        err "opencode-diagram.sh not found — install it from FAZuH/agent scripts/, then re-run" >&2
        return 1
    fi

    # Create output directory
    mkdir -p docs/diagrams

    # Compile each .mmd file to PNG
    inf "Processing .mmd diagram files..."

    for file in docs/diagrams/*.mmd; do
        if [ -f "$file" ]; then
            filename=$(basename "$file" .mmd)
            inf "Compiling $filename.mmd..."
            if ! opencode-diagram.sh "$file"; then
                err "Failed to render $filename.mmd" >&2
                return 1
            fi
        fi
    done

    scs "Mermaid diagrams compiled to docs/diagrams/"
}
dev_desc docs "Compile Mermaid diagrams to images"

cmd_dev() {
    local port="${1:-8080}"

    if [ -n "${DEV_BINARY:-}" ]; then
        inf "Building release..."
        cmd_build
        local bin="${DEV_BINARY}"
        [[ "${bin}" != /* ]] && bin="${SCRIPT_DIR}/${bin}"
        if [ -n "${DEV_CONFIG:-}" ]; then
            inf "Running ${bin} with ${DEV_CONFIG}..."
            CONFIG_PATH="${DEV_CONFIG}" "${bin}"
        else
            inf "Running ${bin}..."
            "${bin}"
        fi
        scs "Dev server stopped"
        return
    fi

    inf "Starting dev server on port ${port}..."
    set -em
    tailwindcss -i input.css -o assets/tailwind.css --watch &>/dev/null &
    TAILWIND_PID=$!
    trap 'kill $TAILWIND_PID 2>/dev/null' EXIT
    dx serve --port "${port}"
    scs "Dev server stopped"
}

if [ -n "${DEV_BINARY:-}" ]; then
    dev_desc dev "Build release then run ${DEV_BINARY}${DEV_CONFIG:+ with ${DEV_CONFIG}}"
else
    dev_desc dev "Run \"dx serve --port <port>\" (default: 8080)"
fi

cmd_all() {
    inf "Running all tasks..."
    cmd_format
    cmd_lint
    cmd_test
    cmd_build
    scs "All tasks completed"
}
dev_desc all "Run format, lint, test, and build in sequence"

# --- Module discovery ---
# Source order is precedence: last-loaded wins. The synced baseline
# (scripts/dev-*.sh) loads first, so project-local modules (dev/*.sh,
# dev-*.sh) can override it.

discover_modules() {
    local pat f
    for pat in "scripts/dev-*.sh" "dev/*.sh" "dev-*.sh"; do
        shopt -s nullglob
        for f in ${SCRIPT_DIR}/${pat}; do
            [ -f "$f" ] || continue
            inf "Loading module: $(basename "$f")"
            # shellcheck disable=SC1090 # modules are discovered at runtime
            # A module that fails to load must not take dev.sh down with it:
            # the remaining modules and every built-in command still work, and
            # the missing name is the only thing the agent has to act on.
            # A module that calls `exit` at load time still ends the script -
            # that is the shell, not this guard, so a module must not exit
            # outside its own command function.
            if ! source "$f"; then
                wrn "module failed to load, skipping: $f"
            fi
        done
        shopt -u nullglob
    done
}

discover_modules

# --- Help function ---

show_help() {
    cat << EOF
Development Helper Script

Usage: ./dev.sh [command1] [command2] ...

Commands:
EOF
    local cmd
    for cmd in "${CMD_ORDER[@]}"; do
        printf '  %-12s - %s\n' "$cmd" "${CMD_DESCS[$cmd]}"
    done
    cat << EOF

Multiple commands can be specified and will execute sequentially from left to right.

Examples:
  ./dev.sh format                  # Format code
  ./dev.sh lint                    # Run linter
  ./dev.sh test                    # Run tests
  ./dev.sh build                   # Build release
  ./dev.sh ci                      # Run the same checks as CI
EOF
    if [ -n "${DEV_BINARY:-}" ]; then
        printf '  ./dev.sh dev                     # Build + run %s\n' "${DEV_BINARY}"
    else
        cat << EOF
  ./dev.sh dev                     # Dev server on port 8080
  ./dev.sh dev 8081                # Dev server on port 8081
EOF
    fi
    cat << EOF
  ./dev.sh format lint             # Format then lint
  ./dev.sh all                     # Run format, lint, test, and build

EOF
}

# Execute a single command
execute_command() {
    local command="$1"
    local fn="cmd_${command//-/_}"

    case "$command" in
        help)
            show_help
            ;;
        all)
            cmd_all
            ;;
        *)
            if declare -F "$fn" &>/dev/null; then
                "$fn"
            else
                err "Unknown command: $command"
                show_help
                exit 1
            fi
            ;;
    esac
}

# Main execution
if [ $# -eq 0 ]; then
    show_help
    exit 0
fi

while [ $# -gt 0 ]; do
    case "$1" in
        dev)
            shift
            if [ $# -gt 0 ] && [[ "$1" =~ ^[0-9]+$ ]]; then
                cmd_dev "$1"
                shift
            else
                cmd_dev
            fi
            ;;
        e2e|e2e-ui|e2e-solo|e2e-codegen|e2e-server|e2e-server-stop)
            # The e2e family takes flags/args (e.g. --rebuild, a spec file),
            # so forward every remaining argument and stop chaining.
            fn="cmd_${1//-/_}"
            shift
            "$fn" "$@"
            break
            ;;
        *)
            execute_command "$1"
            shift
            ;;
    esac
done
