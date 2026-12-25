# Friheim UI SDK

Plugin SDK for Friheim client UI extensions.

Status: architecture TODO, not implemented yet.

Planned shape:

- Stable traits/types for registering windows, drawing, receiving input/events and requesting data from the client host.
- Plugins emit intents only; they do not access sockets, credentials or raw game state.
- The client host translates intents into versioned protocol packets.
- The server remains authoritative for items, zeny, fees, limits, escrow and mail.
- SDK and protocol are versioned together.
- WASM sandboxing is a possible future evolution, not the first version.

See the umbrella project: https://github.com/admorelli/friheim
