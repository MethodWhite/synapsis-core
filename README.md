# Synapsis Core

`synapsis-core` is the Rust library layer for shared Synapsis domain types, storage, orchestration primitives, and optional cryptographic code. The network/MCP application is maintained separately in [MethodWhite/synapsis](https://github.com/MethodWhite/synapsis).

## Status and boundaries

- The crate is version `0.9.0` and uses Rust 2024 edition.
- Default features are empty. `postgres` adds the PostgreSQL store; `full` enables it. `pqc` enables the optional `prusia-vault/pqc` integration.
- The PQC module contains ML-KEM and ML-DSA code paths, but they are not enabled by default and do not, by themselves, secure Synapsis network transport, the application database, Klidara's EVM wallet, or x402 settlement.
- `CryptoProvider`/`PqcryptoProvider` are abstraction points, not proof of a production-ready provider. Verify their implementation before using them to protect sensitive material.
- This crate is not a wallet, token issuer, or blockchain client.

## Build and test

```bash
cargo check --locked
cargo test --locked

# Optional PQC path
cargo test --locked --features pqc

# Optional PostgreSQL implementation
cargo test --locked --features postgres
```

The PQC feature currently follows the pinned/dependency resolution for `prusia-vault`; record and review that exact revision in release builds. Run feature-enabled CI on every supported platform before publishing claims about PQC support.

## Related documentation

- [Synapsis application](https://github.com/MethodWhite/synapsis)
- [Synapsis cryptographic posture and PQC roadmap](https://github.com/MethodWhite/synapsis/blob/main/docs/CRYPTOGRAPHIC-POSTURE.md)
- [Klidara cryptographic roadmap](https://github.com/MethodWhite/klidara/blob/main/docs/CRYPTOGRAPHIC-ROADMAP.md)

## License

Business Source License 1.1. See [LICENSE](LICENSE) for the exact terms.
