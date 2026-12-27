# BabelOverlord

**Central agent-plugin and capability orchestration system for BabelStack.**

BabelOverlord provides dynamic plugin discovery, typed capability composition, default-deny authorization, auditable execution, and minimal workflow orchestration.

## Status

**v0.3.0 — Execution Spine**

| Milestone | Status |
|-----------|--------|
| Rust workspace & modular architecture | ✅ |
| Versioned BabelPlugin specification | ✅ |
| Machine-readable capability manifests | ✅ |
| Plugin registry & discovery | ✅ |
| Typed capability interfaces | ✅ |
| Default-deny permission engine | ✅ |
| Capability execution lifecycle | ✅ |
| Execution tracing & audit journal | ✅ |
| Minimal workflow composition engine | ✅ |
| Orchestrator façade (public API) | ✅ |
| CLI for discovery, validation, inspection | ✅ |
| Acceptance tests (deny / invoke / invalid / missing / audit) | ✅ |
| WASM/WASI isolation backend | 🔜 planned |
| Native execution | ❌ disabled by default |

## Architecture

Plugins provide and consume **capabilities**. Agents discover and compose plugins dynamically.

**Acceptance path:** Discover → Validate → Authorize → Execute → Evaluate → Trace

- Typed inputs/outputs/schemas
- Explicit authorization before execution (default-deny)
- Version-aware capability resolution
- No implicit native execution
- Explicit deadlines and structured failures
- Audit of authorization and invocation lifecycle
- WASM/WASI as the intended isolation boundary

## Quick start

```bash
cargo build --release
cargo run -p babel-cli -- discover
cargo run -p babel-cli -- validate manifests/plugins/babel.example.echo.babel-plugin.yaml
cargo run -p babel-cli -- capabilities
cargo run -p babel-cli -- demo
```

Invoke with an explicit grant:

```bash
cargo run -p babel-cli -- invoke babel.example.echo \
  --grant --principal agent-1 \
  --input '{"message":"hello"}'
```

## Workspace crates

| Crate | Role |
|-------|------|
| `babel-plugin-spec` | Versioned manifest schema & validation |
| `babel-capability` | Typed capability interfaces & backends |
| `babel-registry` | Plugin discovery & capability index |
| `babel-permission` | Default-deny permission engine |
| `babel-trace` | Audit journal |
| `babel-workflow` | Minimal workflow composition |
| `babel-transport` | Transport adapter traits |
| `babel-coord` | In-process coordination bus |
| `babel-overlord` | Orchestrator façade |
| `babel-cli` | CLI binary (`babel-overlord`) |

## Safety constraints

- **Default-deny** authorization: no grant → no execution
- **Native execution disabled** unless explicitly enabled
- No bypass of permission checks on the invoke path
- Invocation identity preserved across the audit trail
- Subsystem integrations stay behind adapters (no MetaField/TensorGate coupling in-core)

## License

Apache-2.0
