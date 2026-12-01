---
name: rust-module-layout
description: Lay out a new Rust module by purpose, with minimal visibility and rustdoc for the public API.
---

# Module structure

1. Name the module by purpose: `review`, `artifact`, `auth`.
2. Keep the public interface small: a type, a constructor, scenario methods.
3. Keep internal functions private; widen visibility as needed.
4. For public methods describe input, errors, and guarantees in rustdoc.
5. If a module gains several responsibilities, split it by scenario, not by
   file type.
