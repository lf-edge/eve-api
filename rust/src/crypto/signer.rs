// SPDX-License-Identifier: Apache-2.0

//! Core signing and verification trait for the EVE OBJECT-SIGNING protocol.
//!
//! The [`Signer`] trait is the minimal interface needed by
//! [`Authenticatable`](super::Authenticatable) and by API clients for
//! day-to-day `AuthContainer` construction and verification.
//!
//! Implementations live outside this crate: for example a software signer
//! (e.g. on `ring`) or a TPM-backed one (e.g. on `tss-esapi`).
//!
//! # Algorithms
//!
//! Device keys are ECDSA P-256. `sign()` hashes with SHA-256 and returns a
//! **fixed-size R‖S** signature (64 bytes), as `AuthContainer.signature_hash`
//! requires. This is distinct from the ASN.1 DER encoding used by TLS;
//! converting between the two is the TLS layer's job.
//!
//! `verify()` checks a signature made with the key in the sender's
//! certificate, usually the controller's. EVE accepts ECDSA (R‖S) and RSA
//! (PKCS#1 v1.5) controller certificates, so a backend should support the
//! algorithms its controller uses and return
//! [`CryptoError::UnsupportedAlgorithm`] for others.
//!
//! # Verification needs no secrets
//!
//! Verification uses only the public key from the certificate, so a backend
//! can do it in software even when its private key is in a TPM. EVE's
//! `verifyAuthSig()` in `controllerconn/authen.go` does the same.

use std::fmt::Debug;

use super::CryptoError;

/// Core signing and verification operations for the EVE OBJECT-SIGNING protocol.
///
/// Uses concrete [`CryptoError`] (not an associated error type) so that
/// [`Authenticatable`](super::Authenticatable) and API clients can use `?`
/// without `From` bounds at every call site.
///
/// # Thread Safety
///
/// Implementations must be `Send + Sync` so the provider can be shared
/// across async tasks (e.g., held inside an `Arc` in the API client).
///
/// # Example
///
/// ```rust,ignore
/// use eve_api::crypto::{Signer, CryptoError};
///
/// fn sign_payload(signer: &impl Signer, data: &[u8]) -> Result<Vec<u8>, CryptoError> {
///     signer.sign(data)
/// }
/// ```
pub trait Signer: Send + Sync + Debug {
    /// Sign `data` with ECDSA-P256-SHA256.
    ///
    /// Returns a fixed-size R‖S signature (64 bytes for P-256) suitable
    /// for `AuthContainer.signature_hash`.
    ///
    /// The implementation hashes `data` with SHA-256 internally before
    /// signing — callers pass the raw payload bytes, not a pre-computed
    /// digest.
    fn sign(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError>;

    /// Verify `signature` over `data` with the public key from the given
    /// DER-encoded X.509 certificate, hashing `data` with SHA-256.
    ///
    /// For an ECDSA key the signature is fixed-size R‖S, as `sign()`
    /// produces. See the [module docs](self) for the algorithms EVE accepts.
    ///
    /// Returns `Ok(true)` if the signature is valid, `Ok(false)` if it is
    /// structurally well-formed but does not match, or `Err` if verification
    /// cannot be performed (e.g., unsupported key type, malformed cert).
    ///
    /// Verification needs no private key, so a TPM-backed signer can do it
    /// in software.
    fn verify(&self, data: &[u8], signature: &[u8], cert_der: &[u8]) -> Result<bool, CryptoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal mock signer for testing trait bounds and usage patterns.
    #[derive(Debug)]
    struct MockSigner;

    impl Signer for MockSigner {
        fn sign(&self, data: &[u8]) -> Result<Vec<u8>, CryptoError> {
            // Return data length as a fake "signature" for testing
            Ok(vec![data.len() as u8; 64])
        }

        fn verify(
            &self,
            _data: &[u8],
            signature: &[u8],
            _cert_der: &[u8],
        ) -> Result<bool, CryptoError> {
            // Accept any 64-byte signature
            Ok(signature.len() == 64)
        }
    }

    #[test]
    fn signer_is_usable_through_a_generic_bound() {
        fn sign_and_verify(s: &impl Signer, data: &[u8]) -> Result<bool, CryptoError> {
            let sig = s.sign(data)?;
            s.verify(data, &sig, b"cert")
        }

        let signer = MockSigner;
        assert!(sign_and_verify(&signer, b"payload").unwrap());
    }
}
