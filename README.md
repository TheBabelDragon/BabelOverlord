# BabelOverlord

**Central agent-plugin and capability orchestration system for BabelStack.**

BabelOverlord provides the foundation for dynamic plugin discovery, typed capability composition, default-deny authorization, auditable execution, and minimal workflow orchestration across the BabelStack ecosystem.

## Status

**v0.1.0 — Foundation**

| Milestone | Status |
|-----------|--------|
| Rust workspace & modular architecture | ✅ |
| Versioned BabelPlugin specification | ✅ |
| Machine-readable capability manifests | ✅ |
| Plugin registry & discovery | ✅ |
| Typed capability interfaces | ✅ |
| Default-deny permission engine | ✅ |
| Execution tracing & audit journal | ✅ |
| Minimal workflow composition engine | ✅ |
| CLI for discovery, validation, inspection | ✅ |
| Python & Rust SDK foundations | ✅ |
| WASM/WASI isolation backend | 🔜 planned |
| Native execution | ❌ disabled by default |

## Architecture

Plugins provide and consume capabilities. Agents discover and compose plugins dynamically. Typed inputs/outputs/schemas. Explicit authorization before execution. Version and dependency compatibility. Auditable execution traces. Clear subsystem ownership boundaries. WASM/WASI isolation as planned execution backend. Native execution disabled by default.

## Quick start

```bash
cargo build --release
cargo run -p babel-cli -- discover
cargo run -p babel-cli -- validate manifests/plugins/babel.example.echo.babel-plugin.yaml
cargo run -p babel-cli -- demo
```

Acceptance path: Discover → Validate → Authorize → Execute → Evaluate → Trace.

## Workspace crates

| Crate | Role |
|-------|------|
| `babel-plugin-spec` | Versioned manifest schema & validation |
| `babel-capability` | Typed capability interfaces |
| `babel-registry` | Plugin discovery & capability index |
| `babel-permission` | Default-deny permission engine |
| `babel-trace` | Audit journal |
| `babel-workflow` | Minimal workflow composition |
| `babel-overlord` | Orchestrator façade |
| `babel-cli` | CLI binary |

## Ecosystem adapters

Reference capability contracts only for: BabelCompiler, Neuralese, MetaField, BabelForge, SELF-State, TensorGate, BabelDistiller, BabelCodec, DRAGON//GATE, BabelRadio, CANtheon, throne-room, gematrAI, Spacetime, DOVA.

## License

Apache-2.0
