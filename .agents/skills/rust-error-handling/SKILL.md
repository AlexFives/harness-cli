---
name: rust-error-handling
description: Choose the Rust error type between domain, application layer, and adapter, add context, and keep anyhow out of ports.
---

# Errors in Rust

1. Identify the layer. The domain and application layer declare their own
   error enums. The binary boundary and adapters may use `anyhow`.
2. A port returns an error type of its own layer, not `anyhow::Error`.
3. The adapter translates an external error into a port error and keeps the
   source through `source`.
4. The message describes the action and input but does not reveal secrets.
5. Add a test for the error variant that the calling code sees.

Check `mise run rust:check`: `unwrap` and `expect` are banned in library
code.
