---
name: threat-model
description: Draft a short threat model for a capability with assets, actors, trust boundaries, and data classes.
---

# Threat model

1. Copy the pack template to `docs/security/<capability>.md`.
2. List assets: data, credentials, money, and availability.
3. List actors: anonymous user, authenticated user, admin, service, and
   operator.
4. Mark trust boundaries: browser, API, queue, database, and third parties.
5. For each boundary list threats: spoofing, tampering, disclosure,
   denial, and elevation.
6. Pick controls for the highest risks and link them to code or tests.
7. Update the model when an interface, flow, or actor changes.
