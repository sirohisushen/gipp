use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyPair {
    // We store bytes to make it easily serializable, but typically you'd treat private keys more effectively
    pub secret: [u8; 32],
    pub public: [u8; 32],
}

impl KeyPair {
    pub fn generate() -> Self {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();

        Self {
            secret: signing_key.to_bytes(),
            public: verifying_key.to_bytes(),
        }
    }

    pub fn sign(&self, message: &[u8]) -> String {
        let signing_key = SigningKey::from_bytes(&self.secret);
        let signature: Signature = signing_key.sign(message);
        hex::encode(signature.to_bytes())
    }

    pub fn public_key_hex(&self) -> String {
        hex::encode(self.public)
    }
}

pub fn verify_signature(public_key_hex: &str, message: &[u8], signature_hex: &str) -> bool {
    let Ok(public_bytes) = hex::decode(public_key_hex) else {
        return false;
    };
    let Ok(sig_bytes) = hex::decode(signature_hex) else {
        return false;
    };

    let Ok(public_bytes_array) = public_bytes.try_into() else {
        return false;
    };
    let Ok(sig_bytes_array) = sig_bytes.try_into() else {
        return false;
    };

    let Ok(verifying_key) = VerifyingKey::from_bytes(&public_bytes_array) else {
        return false;
    };
    let signature = Signature::from_bytes(&sig_bytes_array);

    verifying_key.verify(message, &signature).is_ok()
}
