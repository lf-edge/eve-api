//! # EVE API Rust Bindings
//!
//! This crate provides auto-generated Rust protobuf bindings for the
//! [EVE Device API](https://github.com/lf-edge/eve-api), enabling communication
//! between EVE-compatible edge devices and controllers.
//!
//! ## Overview
//!
//! The types are generated at build time by [prost](https://github.com/tokio-rs/prost)
//! from every `.proto` file under `proto/` in this repository, so they always
//! match the Go and Python bindings built from the same commit.
//!
//! The [`crypto`] module adds backend-independent traits for the
//! [OBJECT-SIGNING](https://github.com/lf-edge/eve-api/blob/main/OBJECT-SIGNING.md)
//! protocol: signing and verifying `AuthContainer` envelopes around any message.
//!
//! ## Modules
//!
//! Each module corresponds to a protobuf package from the EVE API:
//!
//! - [`common`] — Shared types: `HashAlgorithm`, `CipherBlock`, `CipherContext`, etc.
//! - [`auth`] — `AuthBody`, `AuthContainer` for message signing envelopes
//! - [`register`] — `ZRegisterMsg` for device onboarding
//! - [`config`] — `EdgeDevConfig`, `ConfigRequest`, `ConfigResponse`
//! - [`certs`] — `ZControllerCert`, `ZCert` for certificate management
//! - [`attest`] — `ZAttestReq`, `ZAttestResponse` for TPM attestation
//! - [`info`] — `ZInfoMsg` for device/app status reporting
//! - [`metrics`] — `ZMetricMsg` for resource usage reporting
//! - [`logs`] — `LogBundle`, `LogEntry` for device logging
//! - [`flowlog`] — `FlowMessage` for network flow statistics
//! - [`uuid`] — `UuidRequest`, `UuidResponse`
//! - [`hardwarehealth`] — `ZHardwareHealth` for hardware health reports
//! - [`profile`] — `LocalProfile` for local profile server
//! - [`proxy`] — SCEP proxy messages for certificate enrollment
//! - [`nestedappinstancemetrics`] — nested application inventory, logs, metrics
//!
//! ## Example
//!
//! ```rust
//! use eve_api::register::ZRegisterMsg;
//! use prost::Message;
//!
//! let msg = ZRegisterMsg {
//!     pem_cert: bytes::Bytes::from_static(b"my-cert"),
//!     serial: "DEVICE-001".to_string(),
//!     soft_serial: "SOFT-001".to_string(),
//!     ..Default::default()
//! };
//!
//! // Serialize to protobuf wire format
//! let encoded = msg.encode_to_vec();
//! assert!(!encoded.is_empty());
//!
//! // Deserialize back
//! let decoded = ZRegisterMsg::decode(encoded.as_slice()).unwrap();
//! assert_eq!(decoded.serial, "DEVICE-001");
//! ```

// ── crypto ─────────────────────────────────────────────────────────────
// Traits for the OBJECT-SIGNING protocol; documented in crypto/mod.rs.
pub mod crypto;

// Each module below includes the code prost generates for one proto package.
// `#[allow(clippy::all, rustdoc::all)]` keeps clippy and rustdoc lints on
// generated code and proto comments from failing `-D warnings` builds;
// build.rs fails if a package has no module here.

// ── evecommon ──────────────────────────────────────────────────────────
/// Common types shared across EVE API packages.
///
/// Includes `HashAlgorithm`, `CipherBlock`, `CipherContext`,
/// `DiskDescription`, `RadioAccessTechnology`, and more.
#[allow(clippy::all, rustdoc::all)]
pub mod common {
    include!(concat!(env!("OUT_DIR"), "/org.lfedge.eve.common.rs"));
}

// ── auth ───────────────────────────────────────────────────────────────
/// Authentication envelope messages.
///
/// The [`AuthContainer`] wraps every API request/response to provide
/// end-to-end integrity via ECDSA signatures, even through TLS MitM proxies.
#[allow(clippy::all, rustdoc::all)]
pub mod auth {
    include!(concat!(env!("OUT_DIR"), "/org.lfedge.eve.auth.rs"));
}

// ── register ───────────────────────────────────────────────────────────
/// Device registration (onboarding) messages.
#[allow(clippy::all, rustdoc::all)]
pub mod register {
    include!(concat!(env!("OUT_DIR"), "/org.lfedge.eve.register.rs"));
}

// ── certs ──────────────────────────────────────────────────────────────
/// Controller certificate management messages.
#[allow(clippy::all, rustdoc::all)]
pub mod certs {
    include!(concat!(env!("OUT_DIR"), "/org.lfedge.eve.certs.rs"));
}

// ── attest ─────────────────────────────────────────────────────────────
/// Attestation and trust-anchoring messages (TPM quotes, nonces, keys).
#[allow(clippy::all, rustdoc::all)]
pub mod attest {
    include!(concat!(env!("OUT_DIR"), "/org.lfedge.eve.attest.rs"));
}

// ── config ─────────────────────────────────────────────────────────────
/// Device and application configuration messages.
///
/// The central type is [`EdgeDevConfig`] which carries the complete
/// desired state for a device.
#[allow(clippy::all, rustdoc::all)]
pub mod config {
    include!(concat!(env!("OUT_DIR"), "/org.lfedge.eve.config.rs"));
}

// ── info ───────────────────────────────────────────────────────────────
/// Device and application status/information messages.
#[allow(clippy::all, rustdoc::all)]
pub mod info {
    include!(concat!(env!("OUT_DIR"), "/org.lfedge.eve.info.rs"));
}

// ── metrics ────────────────────────────────────────────────────────────
/// Device and application metrics messages.
#[allow(clippy::all, rustdoc::all)]
pub mod metrics {
    include!(concat!(env!("OUT_DIR"), "/org.lfedge.eve.metrics.rs"));
}

// ── logs ───────────────────────────────────────────────────────────────
/// Device and application log messages.
#[allow(clippy::all, rustdoc::all)]
pub mod logs {
    include!(concat!(env!("OUT_DIR"), "/org.lfedge.eve.logs.rs"));
}

// ── flowlog ────────────────────────────────────────────────────────────
/// Network flow logging messages (TCP/UDP flows, DNS lookups).
#[allow(clippy::all, rustdoc::all)]
pub mod flowlog {
    include!(concat!(env!("OUT_DIR"), "/org.lfedge.eve.flowlog.rs"));
}

// ── eveuuid ────────────────────────────────────────────────────────────
/// UUID request/response messages for device identity.
#[allow(clippy::all, rustdoc::all)]
pub mod uuid {
    include!(concat!(env!("OUT_DIR"), "/org.lfedge.eve.uuid.rs"));
}

// ── hardwarehealth ─────────────────────────────────────────────────────
/// Hardware health reporting messages (ECC memory, storage, etc.).
#[allow(clippy::all, rustdoc::all)]
pub mod hardwarehealth {
    include!(concat!(
        env!("OUT_DIR"),
        "/org.lfedge.eve.hardwarehealth.rs"
    ));
}

// ── profile ────────────────────────────────────────────────────────────
/// Local profile and network status messages for Local Operator Console.
#[allow(clippy::all, rustdoc::all)]
pub mod profile {
    include!(concat!(env!("OUT_DIR"), "/org.lfedge.eve.profile.rs"));
}

// ── proxy ──────────────────────────────────────────────────────────────
/// SCEP proxy messages for certificate enrollment.
#[allow(clippy::all, rustdoc::all)]
pub mod proxy {
    include!(concat!(env!("OUT_DIR"), "/org.lfedge.eve.proxy.rs"));
}

// ── nestedappinstancemetrics ───────────────────────────────────────────
/// Nested (child) application instance metrics, logs, and inventory.
#[allow(clippy::all, rustdoc::all)]
pub mod nestedappinstancemetrics {
    include!(concat!(
        env!("OUT_DIR"),
        "/org.lfedge.eve.nestedappinstancemetrics.rs"
    ));
}

// ── Convenience re-exports ─────────────────────────────────────────────

pub use auth::{AuthBody, AuthContainer};
pub use common::{CipherBlock, CipherContext, HashAlgorithm};
pub use config::EdgeDevConfig;
pub use crypto::CryptoError;
pub use register::ZRegisterMsg;

/// The `bytes` crate the generated types use for `bytes` fields.
pub use bytes;
/// The `prost` crate the generated types use: `prost::Message` encodes and
/// decodes them without callers matching its version by hand.
pub use prost;

/// API version implemented by this crate.
pub const API_VERSION: &str = "v2";

/// Base path prefix for all API endpoints.
pub const API_PATH_PREFIX: &str = "/api/v2/edgedevice";

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;
    use prost::Message;

    fn roundtrip<M: Message + Default + PartialEq + std::fmt::Debug>(msg: &M) {
        let decoded = M::decode(msg.encode_to_vec().as_slice()).expect("decode");
        assert_eq!(&decoded, msg);
    }

    #[test]
    fn auth_container_roundtrips_with_nested_payload() {
        let inner = ZRegisterMsg {
            pem_cert: Bytes::from_static(b"-----BEGIN CERTIFICATE-----"),
            serial: "DEVICE-001".to_string(),
            ..Default::default()
        };
        let container = AuthContainer {
            protected_payload: Some(AuthBody {
                payload: inner.encode_to_vec().into(),
            }),
            algo: HashAlgorithm::Sha25632bytes as i32,
            sender_cert_hash: Bytes::from_static(&[0x11; 32]),
            signature_hash: Bytes::from_static(&[0x22; 64]),
            ..Default::default()
        };
        roundtrip(&container);

        let payload = &container.protected_payload.as_ref().unwrap().payload;
        assert_eq!(ZRegisterMsg::decode(payload.clone()).unwrap(), inner);
    }

    #[test]
    fn edge_dev_config_roundtrips() {
        let cfg = EdgeDevConfig {
            id: Some(config::UuiDandVersion {
                uuid: "6ba7b810-9dad-11d1-80b4-00c04fd430c8".to_string(),
                version: "42".to_string(),
            }),
            apps: vec![config::AppInstanceConfig {
                displayname: "app".to_string(),
                ..Default::default()
            }],
            ..Default::default()
        };
        roundtrip(&cfg);
    }

    #[test]
    fn unknown_fields_are_skipped_when_decoding() {
        // A newer peer may send fields this build does not know.
        let mut encoded = ZRegisterMsg {
            serial: "DEVICE-001".to_string(),
            ..Default::default()
        }
        .encode_to_vec();
        // Field 99, wire type 2 (length-delimited), 3 bytes.
        encoded.extend_from_slice(&[0x9a, 0x06, 3, b'n', b'e', b'w']);
        assert_eq!(
            ZRegisterMsg::decode(encoded.as_slice()).unwrap().serial,
            "DEVICE-001"
        );
    }

    #[test]
    fn files_no_other_proto_imports_are_compiled() {
        // Neither file is imported by another .proto, so these types exist
        // only because build.rs compiles every file under proto/.
        roundtrip(&profile::Signal::default());
        roundtrip(&nestedappinstancemetrics::RuntimeStatus::default());
    }
}
