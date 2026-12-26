# BabelOverlord Architecture (v0.1)

BabelOverlord is the orchestration spine of BabelStack. It defines contracts, discovery, authorization, tracing, and composition. Subsystem implementations live in their own repositories.

## Acceptance path

Discover → Validate → Authorize → Execute → Evaluate → Trace

## Execution backends

| Backend | Status |
|---------|--------|
| WASM/WASI | Planned primary |
| Native | Disabled by default |

## Subsystem adapter boundaries

BabelCompiler, Neuralese, MetaField, BabelForge, SELF-State, TensorGate, BabelDistiller, BabelCodec, DRAGON//GATE, BabelRadio, CANtheon, throne-room, gematrAI, Spacetime, DOVA — adapters only in this repo.
