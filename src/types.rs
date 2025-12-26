use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GPI(pub String);

impl fmt::Display for GPI {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl GPI {
    pub fn new(local: &str, institution: &str, country: &str) -> Self {
        GPI(format!("{}@{}.{}", local, institution, country))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Currency {
    USD,
    EUR,
    GBP,
    CNY,
    JPY,
    INR,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Message {
    #[serde(rename = "PAY_INTENT")]
    PayIntent(PayIntent),
    #[serde(rename = "PAY_ACCEPT")]
    PayAccept(PayAccept),
    #[serde(rename = "PAY_FINAL")]
    PayFinal(PayFinal),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayIntent {
    pub tx_id: Uuid,
    pub from: GPI,
    pub to: GPI,
    pub amount: u64,
    pub currency: Currency,
    pub timestamp: DateTime<Utc>,
    pub signature: String,     // Signed by Sender Bank
    pub sender_pubkey: String, // Hex public key
}

impl PayIntent {
    pub fn payload_bytes(&self) -> Vec<u8> {
        // Construct canonical byte representation for signing
        format!(
            "{}:{}:{}:{}:{}:{}",
            self.tx_id,
            self.from,
            self.to,
            self.amount,
            json_currency(&self.currency),
            self.timestamp.timestamp()
        )
        .into_bytes()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayAccept {
    pub tx_id: Uuid,
    pub receiver: GPI,
    pub signature: String,       // Signed by Receiver Bank
    pub receiver_pubkey: String, // Hex public key
}

impl PayAccept {
    pub fn payload_bytes(&self) -> Vec<u8> {
        format!("{}:{}:ACCEPT", self.tx_id, self.receiver).into_bytes()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayFinal {
    pub tx_id: Uuid,
    pub status: String,
    pub timestamp: DateTime<Utc>,
    pub signature: String, // Signed by GIP Network
}

fn json_currency(c: &Currency) -> String {
    serde_json::to_string(c)
        .unwrap_or_default()
        .replace("\"", "")
}
