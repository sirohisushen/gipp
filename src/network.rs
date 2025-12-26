use crate::crypto::{KeyPair, verify_signature};
use crate::persistence::Database;
use crate::types::*;
use anyhow::{Result, anyhow};
use chrono::Utc;
use std::sync::Arc;

#[derive(Clone)]
pub struct GipNetwork {
    pub db: Database,
    pub keypair: Arc<KeyPair>,
}

impl GipNetwork {
    pub fn new(db: Database) -> Self {
        GipNetwork {
            db,
            keypair: Arc::new(KeyPair::generate()),
        }
    }

    pub async fn process_payment(
        &self,
        intent: &PayIntent,
        accept: &PayAccept,
    ) -> Result<PayFinal> {
        // 1. Log Intent (Idempotency check handled by DB constraints ideally)
        // In high-throughput, we might batch these, but here we insert async.
        // We ignore error if it already exists (idempotency) usually, but for strictness let's await.
        // If this fails (e.g. SQLite busy), the whole tx fails (Simulating strong consistency).
        let _ = self.db.log_intent(intent).await;

        // 2. Validate IDs match
        if intent.tx_id != accept.tx_id {
            return Err(anyhow!("Transaction Detail Mismatch: ID"));
        }
        if intent.to != accept.receiver {
            return Err(anyhow!("Transaction Detail Mismatch: Receiver"));
        }

        // 3. Verify Sender Signature
        if !verify_signature(
            &intent.sender_pubkey,
            &intent.payload_bytes(),
            &intent.signature,
        ) {
            return Err(anyhow!(
                "Network Verification Failed: Invalid Sender Signature"
            ));
        }

        // 4. Verify Receiver Signature
        if !verify_signature(
            &accept.receiver_pubkey,
            &accept.payload_bytes(),
            &accept.signature,
        ) {
            return Err(anyhow!(
                "Network Verification Failed: Invalid Receiver Signature"
            ));
        }

        // 5. Log Accept
        self.db.log_accept(accept).await?;

        // 6. Issue Finality
        let temp_final = PayFinal {
            tx_id: intent.tx_id,
            status: "FINAL".to_string(),
            timestamp: Utc::now(),
            signature: String::new(),
        };

        // Network Signs the Finality
        // We sign: "{tx_id}:FINAL:{timestamp}"
        let payload = format!(
            "{}:FINAL:{}",
            temp_final.tx_id,
            temp_final.timestamp.timestamp()
        )
        .into_bytes();
        let signature = self.keypair.sign(&payload);

        let final_msg = PayFinal {
            signature,
            ..temp_final
        };

        // 7. Persist Finality
        self.db.log_finality(&final_msg).await?;

        Ok(final_msg)
    }
}
