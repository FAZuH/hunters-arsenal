# Commit Scopes

A scoped commit message is `type(scope): subject`, e.g. `refactor(app): ...`.
Scope is a human-readable convention; it has no effect on bump logic.

| Scope        | Area                                                                | Files                                        |
|--------------|---------------------------------------------------------------------|----------------------------------------------|
| `app`        | Application shell: entry, routing, layout, state, shared formatting | `src/main.rs`, `src/app.rs`, `src/route.rs`, `src/state.rs`, `src/fmt.rs` |
| `components` | Shared reusable UI primitives and the calculator components         | `src/components/`                            |
| `wynn`       | Wynncraft probability and domain calculations                       | `src/wynn/`                                  |
| `ui`         | Styling and static assets                                           | `input.css`, `assets/`                       |

## Choosing a scope

- Cross-cutting changes: pick the scope of the dominant change and keep the
  message focused on it. If a change spans two equal areas, use the one that
  best matches the user-visible effect.
- Domain math with no UI belongs to `wynn`; wiring it into a calculator
  belongs to `components`.

## Committing without a scope

Scope is optional. Prefer one when the change is contained to a single area;
omit it for changes that are genuinely repository-wide (e.g. dependency bumps
touching multiple scopes).
