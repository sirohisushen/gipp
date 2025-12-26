use crate::crypto::{KeyPair, verify_signature};
use crate::types::*;
use anyhow::{Result, anyhow};
use chrono::Utc;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub struct Bank {
    pub name: String,
    pub keypair: Arc<KeyPair>, // Arc because we clone banks in simulation
}

impl Bank {
    pub fn new(name: &str) -> Self {
        Bank {
            name: name.to_string(),
            keypair: Arc::new(KeyPair::generate()),
        }
    }

    pub fn get_public_key(&self) -> String {
        self.keypair.public_key_hex()
    }

    // Sender bank action
    pub async fn create_pay_intent(
        &self,
        from: GPI,
        to: GPI,
        amount: u64,
        currency: Currency,
    ) -> Result<PayIntent> {
        let tx_id = Uuid::new_v4();
        let timestamp = Utc::now();

        let temp_intent = PayIntent {
            tx_id,
            from: from.clone(),
            to: to.clone(),
            amount,
            currency: currency.clone(),
            timestamp,
            signature: String::new(), // Placeholder
            sender_pubkey: self.get_public_key(),
        };

        let signature = self.keypair.sign(&temp_intent.payload_bytes());

        Ok(PayIntent {
            signature,
            ..temp_intent
        })
    }

    // Receiver bank action
    pub async fn receive_pay_intent(&self, intent: &PayIntent) -> Result<PayAccept> {
        // 1. Verify Sender Signature
        if !verify_signature(
            &intent.sender_pubkey,
            &intent.payload_bytes(),
            &intent.signature,
        ) {
            return Err(anyhow!("Invalid Sender Signature"));
        }

        // 2. Business Logic (Compliance, etc)
        // In a real app, check account existence here.

        let temp_accept = PayAccept {
            tx_id: intent.tx_id,
            receiver: intent.to.clone(),
            signature: String::new(),
            receiver_pubkey: self.get_public_key(),
        };

        let signature = self.keypair.sign(&temp_accept.payload_bytes());

        Ok(PayAccept {
            signature,
            ..temp_accept
        })
    }
}
