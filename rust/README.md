# EVE API — Rust Bindings

Rust protobuf bindings for the [EVE Device API v2](https://github.com/lf-edge/eve-api),
auto-generated at build time from `.proto` definitions using
[prost](https://github.com/tokio-rs/prost).

The crate contains the generated message structs and enums, a few re-exports,
API constants, and backend-independent traits for signing messages
(see [Signing](#signing)). It has no HTTP client and no crypto backend.

## Modules

Each module corresponds to a protobuf package from the EVE API:

| Module | Protobuf package | Key types |
|---|---|---|
| `common` | `org.lfedge.eve.common` | `HashAlgorithm`, `CipherBlock`, `CipherContext` |
| `auth` | `org.lfedge.eve.auth` | `AuthBody`, `AuthContainer` |
| `register` | `org.lfedge.eve.register` | `ZRegisterMsg` |
| `certs` | `org.lfedge.eve.certs` | `ZControllerCert`, `ZCert` |
| `config` | `org.lfedge.eve.config` | `EdgeDevConfig`, `ConfigRequest`, `ConfigResponse` |
| `attest` | `org.lfedge.eve.attest` | `ZAttestReq`, `ZAttestResponse` |
| `info` | `org.lfedge.eve.info` | `ZInfoMsg` |
| `metrics` | `org.lfedge.eve.metrics` | `ZMetricMsg` |
| `logs` | `org.lfedge.eve.logs` | `LogBundle`, `LogEntry` |
| `flowlog` | `org.lfedge.eve.flowlog` | `FlowMessage` |
| `uuid` | `org.lfedge.eve.uuid` | `UuidRequest`, `UuidResponse` |
| `hardwarehealth` | `org.lfedge.eve.hardwarehealth` | `ZHardwareHealth` |
| `profile` | `org.lfedge.eve.profile` | `LocalProfile` |
| `proxy` | `org.lfedge.eve.proxy` | SCEP proxy messages |
| `nestedappinstancemetrics` | `org.lfedge.eve.nestedappinstancemetrics` | nested app inventory, logs, metrics |

## Usage

```rust
use eve_api::register::ZRegisterMsg;
use prost::Message;

let msg = ZRegisterMsg {
    pem_cert: bytes::Bytes::from_static(b"my-cert"),
    serial: "DEVICE-001".to_string(),
    soft_serial: "SOFT-001".to_string(),
    ..Default::default()
};

// Serialize to protobuf wire format
let encoded = msg.encode_to_vec();

// Deserialize
let decoded = ZRegisterMsg::decode(encoded.as_slice()).unwrap();
assert_eq!(decoded.serial, "DEVICE-001");
```

## Convenience re-exports

Commonly used types are re-exported from the crate root:

```rust
use eve_api::{AuthBody, AuthContainer, HashAlgorithm, EdgeDevConfig, ZRegisterMsg};
```

Constants:

```rust
assert_eq!(eve_api::API_VERSION, "v2");
assert_eq!(eve_api::API_PATH_PREFIX, "/api/v2/edgedevice");
```

## Signing

The `crypto` module codifies [OBJECT-SIGNING](../OBJECT-SIGNING.md) without
depending on a crypto library:

- `Signer` signs bytes with the device key (ECDSA P-256 over SHA-256,
  fixed-size R‖S) and verifies a sender's signature against its DER
  certificate.
- `CertStore` gives the signing and device certificates and their hashes
  (SHA-256 of the DER encoding); `OnboardCertStore` and `DeviceCertStore`
  cover the two phases.
- `CryptoProvider` is `Signer + CertStore`, implemented automatically.
- `Authenticatable`, implemented for every message, wraps a message in a
  signed `AuthContainer` and unwraps it, with or without verification.
  Verification checks `algo`, the length of `sender_cert_hash` and the
  signature against a sender certificate the caller already trusts (never
  the container's own `sender_cert`). `to_auth_container_with_sender_cert` also includes the signing
  certificate, which `register` requires. Encrypted containers are not
  supported.
- `CryptoError` is the shared error type; backends map their own errors into it.

```rust,ignore
use eve_api::crypto::Authenticatable;

let container = msg.to_auth_container(&provider)?;   // sign
let msg = ZRegisterMsg::from_auth_container_verified(&container, sender_cert_der, &provider)?;
```

A backend (software keys, TPM, HSM, ...) implements `Signer` and `CertStore`.

## How bindings are generated

There are no pre-generated `.rs` files. `build.rs` compiles every
`proto/<package>/*.proto` file (the same set the Go and Python generators use)
with `prost-build` during `cargo build`. The generated code lands in `$OUT_DIR`
and is included via `include!()` in `src/lib.rs`.

A new `.proto` file in an existing package is picked up automatically. A new
package also needs a module in `src/lib.rs`; the build fails until it has one.

`register.proto` imports `validate/validate.proto` from
[protoc-gen-validate](https://github.com/bufbuild/protoc-gen-validate) for its
validation rules; the build uses the pinned copy in
`rust/third_party/protoc-gen-validate`. prost ignores the rules.

## Requirements

- Rust 1.85 or newer (edition 2024); CI builds with 1.100.1.
- `protoc`, the Protocol Buffers compiler: `prost-build` runs it to parse the
  `.proto` files. It must be on `PATH`, or set `PROTOC` to its path. The
  devcontainer has it.

`build.rs` downloads nothing; Cargo fetches the crate dependencies as usual.

## Using the crate

The crate is built from `../proto`, so it is not published to crates.io. Use
it as a git dependency (Cargo finds the package in `rust/`):

```toml
[dependencies]
eve-api = { git = "https://github.com/lf-edge/eve-api" }
```

or as a path dependency on a checkout. `eve_api::prost` and `eve_api::bytes`
re-export the versions the generated types use.

## Building

```sh
cargo build          # generates and compiles bindings
cargo test           # roundtrip tests and doc examples
cargo clippy         # lint (clippy and rustdoc are silenced only inside the generated modules)
```

Or from the repository root:

```sh
make rust            # build release
make rust-test       # run tests
make rust-check      # clippy (all targets) + fmt check + docs, warnings are errors
```

## Dependencies

| Crate | Purpose |
|---|---|
| `prost` | Protobuf runtime (derive `Message`) |
| `prost-types` | Well-known protobuf types |
| `bytes` | Zero-copy `Bytes` for binary fields |
| `thiserror` | `CryptoError` |
| `base64` | PEM encoding of certificates, `sender_cert` |
| `prost-build` | Build-time proto compilation |

## License

Apache-2.0 — see [LICENSE](../LICENSE).
