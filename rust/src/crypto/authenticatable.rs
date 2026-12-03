// SPDX-License-Identifier: Apache-2.0

//! Blanket `Authenticatable` trait for AuthContainer wrapping/unwrapping.
//!
//! Every `prost::Message + Default` automatically gets `AuthContainer`
//! construction and extraction via the blanket impl below. This codifies
//! the EVE [OBJECT-SIGNING](https://github.com/lf-edge/eve-api/blob/main/OBJECT-SIGNING.md)
//! protocol — any Rust consumer of the EVE API gets this for free.
//!
//! # Usage
//!
//! ```rust,ignore
//! use eve_api::crypto::Authenticatable;
//! use eve_api::register::ZRegisterMsg;
//!
//! // Wrap: message → signed AuthContainer
//! let msg = ZRegisterMsg { serial: "DEV-001".into(), ..Default::default() };
//! let container = msg.to_auth_container(&crypto)?;
//!
//! // Extract without verification
//! let msg = ZRegisterMsg::from_auth_container(&container)?;
//!
//! // Extract with signature verification
//! let msg = ZRegisterMsg::from_auth_container_verified(&container, cert_der, &crypto)?;
//! ```
//!
//! # Signing Convention
//!
//! The signature is computed over the raw `AuthBody.payload` bytes (the
//! serialized inner message), **NOT** the serialized `AuthBody` protobuf
//! wrapper. This matches EVE's Go implementation (`signAuthData()`).
//!
//! # `sender_cert` Field
//!
//! `to_auth_container()` leaves `sender_cert` empty, and the receiver finds
//! the sender by `sender_cert_hash`. For `register`, where the controller
//! may not know the onboarding certificate, use
//! `to_auth_container_with_sender_cert()`, which also includes the
//! certificate.
//!
//! # Encrypted containers
//!
//! Encrypted containers (`cipher_context` and `cipher_data`) are not
//! supported. `to_auth_container()` never sets those fields. Extraction
//! ignores them and reads only `protected_payload`, so an encrypted
//! container, which has none, fails with [`CryptoError::AuthMissingField`].

use base64::Engine;
use bytes::Bytes;
use prost::Message;

use crate::auth::{AuthBody, AuthContainer};
use crate::common::HashAlgorithm;

use super::{CryptoError, CryptoProvider};

/// Trait for fluent AuthContainer wrapping/unwrapping of protobuf messages.
///
/// Automatically implemented for every `prost::Message + Default` type via
/// blanket impl — no per-type boilerplate needed.
pub trait Authenticatable: Message + Default + Sized {
    /// Wrap this message in a signed `AuthContainer`.
    ///
    /// Signs with whatever key the provider holds, so the provider you pass
    /// decides which key is used (onboarding or device).
    ///
    /// # Arguments
    ///
    /// * `crypto` — provides signing and certificate access
    ///
    /// # Returns
    ///
    /// A fully-assembled `AuthContainer` ready to be serialized and sent,
    /// with `algo` SHA256_32BYTES and an empty `sender_cert`.
    fn to_auth_container<C: CryptoProvider>(
        &self,
        crypto: &C,
    ) -> Result<AuthContainer, CryptoError> {
        // 1. Serialize the inner message → payload bytes
        let payload = self.encode_to_vec();

        // 2. Sign the raw payload bytes (NOT the serialized AuthBody wrapper)
        let signature = crypto.sign(&payload)?;

        // 3. Wrap in AuthBody
        let auth_body = AuthBody {
            payload: Bytes::from(payload),
        };

        // 4. Assemble the AuthContainer
        Ok(AuthContainer {
            protected_payload: Some(auth_body),
            algo: HashAlgorithm::Sha25632bytes as i32,
            sender_cert_hash: Bytes::copy_from_slice(crypto.signing_cert_hash()),
            signature_hash: Bytes::from(signature),
            sender_cert: Bytes::new(),
            cipher_context: None,
            cipher_data: None,
        })
    }

    /// Like [`to_auth_container`](Self::to_auth_container), and also puts the
    /// signing certificate in `sender_cert`, as the base64 (standard
    /// alphabet) of its PEM encoding.
    ///
    /// OBJECT-SIGNING requires this for `register`: the controller may not
    /// know the onboarding certificate, so `sender_cert_hash` alone cannot
    /// identify the sender.
    fn to_auth_container_with_sender_cert<C: CryptoProvider>(
        &self,
        crypto: &C,
    ) -> Result<AuthContainer, CryptoError> {
        let mut container = self.to_auth_container(crypto)?;
        let pem = crypto.signing_cert_pem();
        container.sender_cert = Bytes::from(
            base64::engine::general_purpose::STANDARD
                .encode(pem)
                .into_bytes(),
        );
        Ok(container)
    }

    /// Extract this message type from an `AuthContainer` without verification.
    ///
    /// Use this only when the transport layer (TLS) already guarantees
    /// authenticity, or when verification is handled separately.
    fn from_auth_container(container: &AuthContainer) -> Result<Self, CryptoError> {
        let payload =
            container
                .protected_payload
                .as_ref()
                .ok_or(CryptoError::AuthMissingField {
                    field: "protected_payload",
                })?;
        Self::decode(payload.payload.as_ref())
            .map_err(|e| CryptoError::parse("protobuf", format!("{e}")))
    }

    /// Extract this message type from a verified `AuthContainer`.
    ///
    /// Before decoding the payload this checks, in order:
    ///
    /// 1. `algo` is SHA256_16BYTES or SHA256_32BYTES, otherwise
    ///    [`CryptoError::AuthUnsupportedAlgo`];
    /// 2. `sender_cert_hash` has the length `algo` implies (16 or 32
    ///    bytes), otherwise [`CryptoError::CertificateHashMismatch`];
    /// 3. the signature over the raw payload verifies with the public key
    ///    in `sender_cert_der`, otherwise [`CryptoError::SignatureMismatch`].
    ///
    /// # Choosing `sender_cert_der`
    ///
    /// This function does not check that `sender_cert_hash` identifies
    /// `sender_cert_der`. The caller must do that: pass a certificate it
    /// already trusts, found by `sender_cert_hash`. For a controller
    /// message that is the controller's signing certificate, verified
    /// against the device's root CA; EVE hashes it over the PEM bytes the
    /// controller sent. Never pass the container's own `sender_cert`:
    /// anyone can put a certificate there, and the signature would then
    /// prove nothing.
    ///
    /// # Arguments
    ///
    /// * `container` — the received `AuthContainer`
    /// * `sender_cert_der` — DER-encoded X.509 certificate of the sender,
    ///   chosen as above
    /// * `crypto` — provides the `verify()` implementation
    fn from_auth_container_verified<C: CryptoProvider>(
        container: &AuthContainer,
        sender_cert_der: &[u8],
        crypto: &C,
    ) -> Result<Self, CryptoError> {
        check_cert_hash(container)?;

        let protected =
            container
                .protected_payload
                .as_ref()
                .ok_or(CryptoError::AuthMissingField {
                    field: "protected_payload",
                })?;

        let valid = crypto.verify(
            &protected.payload,
            &container.signature_hash,
            sender_cert_der,
        )?;

        if !valid {
            return Err(CryptoError::SignatureMismatch);
        }

        Self::decode(protected.payload.as_ref())
            .map_err(|e| CryptoError::parse("protobuf", format!("{e}")))
    }
}

/// Checks that `algo` is a supported hash algorithm and that
/// `sender_cert_hash` has the length it implies, as EVE does before
/// verifying a container.
fn check_cert_hash(container: &AuthContainer) -> Result<(), CryptoError> {
    let expected_len = match HashAlgorithm::try_from(container.algo) {
        Ok(HashAlgorithm::Sha25616bytes) => 16,
        Ok(HashAlgorithm::Sha25632bytes) => 32,
        _ => {
            return Err(CryptoError::AuthUnsupportedAlgo {
                algo: container.algo,
            });
        }
    };
    let len = container.sender_cert_hash.len();
    if len != expected_len {
        return Err(CryptoError::CertificateHashMismatch {
            expected: format!("{expected_len}-byte hash"),
            actual: format!("{len} bytes"),
        });
    }
    Ok(())
}

/// Zero-cost blanket impl — every protobuf message gets this for free.
impl<T> Authenticatable for T where T: Message + Default {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{CertStore, DeviceCertStore, Signer};
    use crate::register::ZRegisterMsg;
    use crate::uuid::UuidResponse;
    use std::fmt;
    use std::hash::{DefaultHasher, Hash, Hasher};

    // ── Mock crypto provider ───────────────────────────────────────────

    /// A fake 64-byte "signature" that depends on the signer's certificate
    /// and on every byte signed, so changing either makes verification fail.
    fn mock_signature(cert_der: &[u8], data: &[u8]) -> Vec<u8> {
        (0..8u8)
            .flat_map(|block| {
                let mut h = DefaultHasher::new();
                (block, cert_der, data).hash(&mut h);
                h.finish().to_be_bytes()
            })
            .collect()
    }

    struct MockCrypto {
        cert_store: DeviceCertStore,
    }

    impl MockCrypto {
        fn new(cert_id: u8) -> Self {
            Self {
                cert_store: DeviceCertStore::new(vec![cert_id; 100], vec![cert_id; 32]),
            }
        }
    }

    impl fmt::Debug for MockCrypto {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("MockCrypto").finish()
        }
    }

    impl Signer for MockCrypto {
        fn sign(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError> {
            Ok(mock_signature(self.signing_cert_der(), data))
        }

        fn verify(
            &self,
            data: &[u8],
            signature: &[u8],
            cert_der: &[u8],
        ) -> Result<bool, CryptoError> {
            Ok(signature == mock_signature(cert_der, data))
        }
    }

    impl CertStore for MockCrypto {
        fn signing_cert_der(&self) -> &[u8] {
            self.cert_store.signing_cert_der()
        }
        fn signing_cert_hash(&self) -> &[u8] {
            self.cert_store.signing_cert_hash()
        }
        fn device_cert_der(&self) -> &[u8] {
            self.cert_store.device_cert_der()
        }
        fn device_cert_hash(&self) -> &[u8] {
            self.cert_store.device_cert_hash()
        }
    }

    fn register_msg(serial: &str) -> ZRegisterMsg {
        ZRegisterMsg {
            serial: serial.to_string(),
            soft_serial: "SOFT-67890".to_string(),
            ..Default::default()
        }
    }

    // ── Tests ──────────────────────────────────────────────────────────

    #[test]
    fn container_carries_payload_algo_and_cert_hash() {
        let crypto = MockCrypto::new(0xAA);
        let msg = register_msg("DEV-001");

        let container = msg.to_auth_container(&crypto).unwrap();

        let payload = &container.protected_payload.as_ref().unwrap().payload;
        assert_eq!(payload.as_ref(), msg.encode_to_vec().as_slice());
        assert_eq!(container.algo, HashAlgorithm::Sha25632bytes as i32);
        assert_eq!(
            container.sender_cert_hash.as_ref(),
            crypto.signing_cert_hash()
        );
        assert!(
            container.sender_cert.is_empty(),
            "sender_cert is left for the caller to fill in"
        );
        assert!(container.cipher_context.is_none());
        assert!(container.cipher_data.is_none());
    }

    #[test]
    fn signature_covers_the_raw_payload_not_the_auth_body() {
        let crypto = MockCrypto::new(0xAA);
        let msg = register_msg("DEV-001");

        let container = msg.to_auth_container(&crypto).unwrap();

        let payload = msg.encode_to_vec();
        assert_eq!(
            container.signature_hash.as_ref(),
            mock_signature(crypto.signing_cert_der(), &payload).as_slice()
        );
        let auth_body = container.protected_payload.as_ref().unwrap();
        assert_ne!(
            container.signature_hash.as_ref(),
            mock_signature(crypto.signing_cert_der(), &auth_body.encode_to_vec()).as_slice()
        );
    }

    #[test]
    fn roundtrip_without_verification() {
        let crypto = MockCrypto::new(0xAA);
        let original = register_msg("SN-12345");

        let container = original.to_auth_container(&crypto).unwrap();

        assert_eq!(
            ZRegisterMsg::from_auth_container(&container).unwrap(),
            original
        );
    }

    #[test]
    fn roundtrip_with_verification() {
        let crypto = MockCrypto::new(0xAA);
        let original = register_msg("DEV-002");

        let container = original.to_auth_container(&crypto).unwrap();
        let extracted = ZRegisterMsg::from_auth_container_verified(
            &container,
            crypto.signing_cert_der(),
            &crypto,
        )
        .unwrap();

        assert_eq!(extracted, original);
    }

    #[test]
    fn verification_fails_for_a_changed_signature() {
        let crypto = MockCrypto::new(0xAA);
        let mut container = register_msg("DEV-003").to_auth_container(&crypto).unwrap();
        container.signature_hash = Bytes::from(vec![0xFF; 64]);

        let result = ZRegisterMsg::from_auth_container_verified(
            &container,
            crypto.signing_cert_der(),
            &crypto,
        );

        assert!(matches!(result, Err(CryptoError::SignatureMismatch)));
    }

    #[test]
    fn verification_fails_for_a_changed_payload_of_the_same_length() {
        let crypto = MockCrypto::new(0xAA);
        let mut container = register_msg("DEV-003").to_auth_container(&crypto).unwrap();
        let forged = register_msg("DEV-004").encode_to_vec();
        container.protected_payload.as_mut().unwrap().payload = Bytes::from(forged);

        let result = ZRegisterMsg::from_auth_container_verified(
            &container,
            crypto.signing_cert_der(),
            &crypto,
        );

        assert!(matches!(result, Err(CryptoError::SignatureMismatch)));
    }

    #[test]
    fn verification_fails_against_another_senders_cert() {
        let signer = MockCrypto::new(0xAA);
        let other = MockCrypto::new(0xBB);
        let container = register_msg("DEV-005").to_auth_container(&signer).unwrap();

        let result = ZRegisterMsg::from_auth_container_verified(
            &container,
            other.signing_cert_der(),
            &signer,
        );

        assert!(matches!(result, Err(CryptoError::SignatureMismatch)));
    }

    #[test]
    fn missing_payload_is_reported_with_and_without_verification() {
        let crypto = MockCrypto::new(0xAA);
        let container = AuthContainer {
            protected_payload: None,
            ..register_msg("DEV-006").to_auth_container(&crypto).unwrap()
        };
        let missing = |r: Result<ZRegisterMsg, CryptoError>| {
            matches!(
                r,
                Err(CryptoError::AuthMissingField {
                    field: "protected_payload"
                })
            )
        };

        assert!(missing(ZRegisterMsg::from_auth_container(&container)));
        assert!(missing(ZRegisterMsg::from_auth_container_verified(
            &container,
            crypto.signing_cert_der(),
            &crypto,
        )));
    }

    #[test]
    fn with_sender_cert_adds_the_base64_pem_signing_cert() {
        use base64::Engine;
        let crypto = MockCrypto::new(0xAA);
        let msg = register_msg("DEV-007");

        let container = msg.to_auth_container_with_sender_cert(&crypto).unwrap();

        let pem = base64::engine::general_purpose::STANDARD
            .decode(&container.sender_cert)
            .unwrap();
        assert_eq!(pem, crypto.signing_cert_pem());
        assert_eq!(
            AuthContainer {
                sender_cert: Bytes::new(),
                ..container
            },
            msg.to_auth_container(&crypto).unwrap()
        );
    }

    #[test]
    fn verification_rejects_an_unsupported_algo() {
        let crypto = MockCrypto::new(0xAA);
        for algo in [HashAlgorithm::Invalid as i32, 99] {
            let mut container = register_msg("DEV-008").to_auth_container(&crypto).unwrap();
            container.algo = algo;

            let result = ZRegisterMsg::from_auth_container_verified(
                &container,
                crypto.signing_cert_der(),
                &crypto,
            );

            assert!(
                matches!(result, Err(CryptoError::AuthUnsupportedAlgo { algo: a }) if a == algo),
                "algo {algo}: {result:?}"
            );
        }
    }

    #[test]
    fn verification_rejects_a_cert_hash_of_the_wrong_length_for_algo() {
        let crypto = MockCrypto::new(0xAA);
        let mut container = register_msg("DEV-009").to_auth_container(&crypto).unwrap();
        container.sender_cert_hash = container.sender_cert_hash.slice(..16);

        let result = ZRegisterMsg::from_auth_container_verified(
            &container,
            crypto.signing_cert_der(),
            &crypto,
        );

        assert!(
            matches!(result, Err(CryptoError::CertificateHashMismatch { .. })),
            "{result:?}"
        );
    }

    #[test]
    fn verification_accepts_a_16_byte_cert_hash() {
        let crypto = MockCrypto::new(0xAA);
        let original = register_msg("DEV-010");
        let mut container = original.to_auth_container(&crypto).unwrap();
        container.algo = HashAlgorithm::Sha25616bytes as i32;
        container.sender_cert_hash = container.sender_cert_hash.slice(..16);

        let extracted = ZRegisterMsg::from_auth_container_verified(
            &container,
            crypto.signing_cert_der(),
            &crypto,
        )
        .unwrap();

        assert_eq!(extracted, original);
    }

    #[test]
    fn undecodable_payload_is_a_parse_error() {
        let container = AuthContainer {
            protected_payload: Some(AuthBody {
                payload: Bytes::from_static(&[0xFF, 0xFF, 0xFF]),
            }),
            ..Default::default()
        };

        assert!(matches!(
            ZRegisterMsg::from_auth_container(&container),
            Err(CryptoError::Parse { .. })
        ));
    }

    #[test]
    fn works_for_any_message_type() {
        let crypto = MockCrypto::new(0xAA);
        let msg = UuidResponse {
            uuid: "6ba7b810-9dad-11d1-80b4-00c04fd430c8".to_string(),
            ..Default::default()
        };

        let container = msg.to_auth_container(&crypto).unwrap();

        assert_eq!(UuidResponse::from_auth_container(&container).unwrap(), msg);
    }
}
