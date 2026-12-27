# BabelOverlord Architecture (v0.3 — Execution Spine)

BabelOverlord is the orchestration spine of BabelStack. It defines contracts, discovery, authorization, execution, tracing, and composition. Subsystem implementations live in their own repositories and integrate through adapters.

## Acceptance path

```
Discover → Validate → Authorize → Execute → Evaluate → Trace
```

## Control plane components

1. **Plugin registry** (`babel-registry`) — filesystem discovery of `.babel-plugin.yaml` manifests, capability index, version-aware resolution.
2. **Permission engine** (`babel-permission`) — default-deny grants of capabilities and named permissions; every decision recorded.
3. **Capability layer** (`babel-capability`) — typed request/response, handler trait, explicit backend interface (`NativeBackend` off by default).
4. **Orchestrator** (`babel-overlord`) — façade wiring resolve → authorize → validate → execute → audit.
5. **Trace journal** (`babel-trace`) — authorization, invocation start/complete/failure events with correlation IDs.
6. **Workflow engine** (`babel-workflow`) — sequential DAGs of capability invocations with permission mediation.
7. **CLI** (`babel-cli`) — discover, validate, inspect, invoke, demo.

## Execution backends

| Backend | Status |
|---------|--------|
| In-process handlers (tests / trusted demos) | ✅ |
| WASM/WASI | Planned primary isolation boundary |
| Native | Disabled by default |

## Safety invariants

- No implicit native execution
- No permission bypass on the invoke path
- Explicit deadlines on requests
- Structured failures (`CapabilityError`, `OverlordError`)
- Invocation IDs and parent trace IDs preserved in the journal

## Subsystem adapter boundaries

BabelCompiler, Neuralese, MetaField, BabelForge, SELF-State, TensorGate, BabelDistiller, BabelCodec, DRAGON//GATE, BabelRadio, CANtheon, throne-room, gematrAI, Spacetime, DOVA — **adapters only** in this repository.
