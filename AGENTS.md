# Friheim UI SDK — agent guide

Planned plugin SDK for Friheim client UI extensions: stable traits/types for
registering windows, drawing, receiving input/events and requesting data
from the client host. Friheim is a free, no-pay-to-win Ragnarok Online
Renewal server family (Pure/Swift/Storm; first server: Midgard Pure).
The 1–5x / 6–20x / 50–100x figures are internal design bands: each
server's exact rate is set by Friheim and fixed for everyone — players
choose a server, never an XP rate.

**Language rule (Allan, 2026-12-25):** Friheim product and repos are
English-first; translations are generated later from the English source.
Conversation/memory with Allan stay pt-PT; do not write new product or
repo text in Portuguese.

**Status: architecture TODO, not implemented yet.** Until the design in
`TODO.md` is decided, work here is design documentation only. Do not scaffold
crates, traits or examples speculatively (YAGNI) — the first implementation
follows the agreed host API in `friheim-client`, not the other way round.

## Boundaries

Belongs here (once implementation starts): the versioned SDK crate — window
registration, drawing/input/event traits, intent types, host
request/response types, and the SDK/protocol versioning contract.

Does not belong here:

- The plugin host itself → `friheim-client` (fork of rustnarok-client; the
  only Friheim patch there should be the host, kept minimal for rebasing).
- Any concrete window (Auction House etc.) → its own repo, e.g.
  `friheim-market-ui`, consumed as a compiled, versioned crate.
- Business rules → `friheim-server` (rAthena fork), which is authoritative
  for items, zeny, fees, limits, escrow and mail.
- Distribution/update of plugins → `friheim-launcher`.
- Note: the upstream rustnarok-client add-on mechanism (external JSON process
  for NPC chat/whispers) is **not** a UI plugin system; do not build on it.

Component versions are pinned by the umbrella repo `admorelli/friheim` in
`versions.lock.json`; SDK and protocol versions move together and are locked
there. PACKETVER is 20250402.

## Security boundary (non-negotiable design rule)

- Plugins emit **intents only**. A plugin never gets a socket, credentials,
  or raw game state; it cannot send packets or read memory.
- The client host validates/translates intents into versioned protocol
  packets; the server re-validates everything and decides outcomes. A
  compromised or buggy plugin must not be able to create items/zeny, bypass
  fees/limits, or act as another account.
- Design every trait with least privilege: typed data snapshots in, typed
  intents out. No `Any`/raw-buffer escape hatches "for flexibility".
- WASM sandboxing is a possible future evolution; it must not block or
  distort the first compiled-crate version.

## Layered architecture

Presentation → BLL → DML, dependencies only downward, no skipping, no cycles:

- **Presentation** — what plugins are: windows, layout, drawing, input.
  Presentation holds no business rules; it renders host-provided state and
  emits intents.
- **BLL** — domain decisions: in the client host only as *presentation
  logic* (formatting, local validation for UX); authoritatively on the
  server. The SDK must not smuggle BLL into plugins via helper "rules"
  crates.
- **DML** — network/protocol, GRF/files, downloads: owned by the client
  host/launcher, invisible to plugins. The SDK surface must not expose DML
  types (packet structs, GRF handles, paths).

Support tooling (codegen, examples, test hosts) stays separate from the SDK
crate and uncoupled from any concrete window.

## Design and code practice (when implementation starts)

- Small, readable API; every public trait/type documented with its contract
  and versioning implications. Breaking the SDK is a protocol event: bump
  versions deliberately and update the umbrella lock.
- No `unwrap()` in production paths unless justified in a comment; errors
  cross the host/plugin boundary as typed results, never panics.
- Tests at the BLL/DML seams: intent encoding, version negotiation, host
  rejection of invalid intents — without needing game data. Official game
  data is never committed anywhere.
- Reuse: this SDK is the shared crate other Friheim UI repos depend on
  (versioned, not copied). A further shared crate only at the second real
  use. Cargo workspace inheritance (`workspace.dependencies`, lints, edition)
  where it fits; `cargo fmt` and `cargo clippy -- -D warnings` clean.
- Small focused commits; no secrets in git.

## Verification

Today: design changes are verified by review against `TODO.md` and the
umbrella `docs/design.md` — check the security boundary and layering above
explicitly. Once code exists:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

Keep `TODO.md` current and record cross-repo progress in the project
`PROGRESS.md`; on long tasks report status roughly every 5 minutes. Do not
push unless explicitly asked.

## Future work: shared AI harness (APM) — not yet

Planned, not implemented: a shared AI-agent harness for all Friheim repos
via APM (Microsoft Agent Package Manager), proposed repo
`admorelli/friheim-harness` (`.apm/{skills,instructions,agents,prompts,hooks}/`,
`apm.yml` + `apm.lock.yaml` per repo, `apm install --frozen`). Until then
this `AGENTS.md` is the source of truth; do not create that repo or install
APM unless explicitly asked. Tracked in the umbrella `TODO.md`.
