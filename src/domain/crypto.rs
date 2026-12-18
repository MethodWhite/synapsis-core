pub trait CryptoProvider: Send + Sync {
    fn encrypt(
        &self,
        _key: &[u8],
        _data: &[u8],
        _algorithm: PqcAlgorithm,
    ) -> Result<Vec<u8>, String> {
        Err("CryptoProvider::encrypt is not implemented".to_string())
    }
    fn decrypt(
        &self,
        _key: &[u8],
        _data: &[u8],
        _algorithm: PqcAlgorithm,
    ) -> Result<Vec<u8>, String> {
        Err("CryptoProvider::decrypt is not implemented".to_string())
    }
    fn supported_algorithms(&self) -> Vec<&str> {
        Vec::new()
    }
    fn random_bytes(&self, _len: usize) -> Result<Vec<u8>, String> {
        Err("CryptoProvider::random_bytes is not implemented".to_string())
    }
}
#[derive(Debug, Clone, Default)]
pub struct DefaultCryptoProvider;
impl CryptoProvider for DefaultCryptoProvider {}
/// Compatibility placeholder only. This type does not implement cryptographic operations;
/// callers must use the explicit, feature-gated `core::pqc` API until a provider is implemented.
#[derive(Debug, Clone, Default)]
pub struct PqcryptoProvider;
impl PqcryptoProvider {
    pub fn new() -> Self {
        Self
    }
}
impl CryptoProvider for PqcryptoProvider {}
/// Post-quantum cryptographic algorithms supported by Synapsis.
///
/// Uses standardized NIST algorithms:
/// - **ML-KEM** (FIPS 203) — Key-Encapsulation Mechanism, formerly Kyber
/// - **ML-DSA** (FIPS 204) — Digital Signature Algorithm, formerly Dilithium
/// - **AES-256-GCM** — Fallback symmetric encryption
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PqcAlgorithm {
    MlKem512,
    MlKem768,
    MlKem1024,
    MlDsa2,
    MlDsa3,
    MlDsa5,
    Aes256Gcm,
}
pub fn hash_password(_password: &str) -> Result<String, String> {
    Err("password hashing is not implemented; refusing to return a placeholder hash".to_string())
}
pub fn verify_password(_password: &str, _hash: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_providers_fail_closed_instead_of_returning_empty_successes() {
        let providers: [&dyn CryptoProvider; 2] = [&DefaultCryptoProvider, &PqcryptoProvider];
        for provider in providers {
            assert!(
                provider
                    .encrypt(&[0; 32], b"secret", PqcAlgorithm::Aes256Gcm)
                    .is_err()
            );
            assert!(
                provider
                    .decrypt(&[0; 32], b"ciphertext", PqcAlgorithm::Aes256Gcm)
                    .is_err()
            );
            assert!(provider.random_bytes(32).is_err());
            assert!(provider.supported_algorithms().is_empty());
        }
    }

    #[test]
    fn password_helpers_do_not_accept_placeholder_values() {
        assert!(hash_password("password").is_err());
        assert!(!verify_password("password", "hashed"));
    }
}
