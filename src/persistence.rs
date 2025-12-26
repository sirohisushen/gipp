use crate::types::{PayAccept, PayFinal, PayIntent};
use anyhow::Result;
use sqlx::{Pool, Sqlite, sqlite::SqlitePoolOptions};
use uuid::Uuid;

#[derive(Clone)]
pub struct Database {
    pool: Pool<Sqlite>,
}

impl Database {
    pub async fn new(db_url: &str) -> Result<Self> {
        // Create DB file if not exists requires correct URL format: sqlite://file.db?mode=rwc
        let pool = SqlitePoolOptions::new()
            .max_connections(50) // High concurrency
            .connect(db_url)
            .await?;

        let db = Database { pool };
        db.init_schema().await?;
        Ok(db)
    }

    async fn init_schema(&self) -> Result<()> {
        // Optimize for speed and concurrency
        sqlx::query("PRAGMA journal_mode = WAL;")
            .execute(&self.pool)
            .await?;
        sqlx::query("PRAGMA synchronous = NORMAL;")
            .execute(&self.pool)
            .await?;
        sqlx::query("PRAGMA busy_timeout = 5000;")
            .execute(&self.pool)
            .await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS transactions (
                tx_id TEXT PRIMARY KEY,
                sender TEXT NOT NULL,
                receiver TEXT NOT NULL,
                amount INTEGER NOT NULL,
                currency TEXT NOT NULL,
                status TEXT NOT NULL,
                intent_sig TEXT,
                accept_sig TEXT,
                final_sig TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_status ON transactions(status);
            
            CREATE TABLE IF NOT EXISTS audit_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                tx_id TEXT NOT NULL,
                event TEXT NOT NULL,
                timestamp TEXT NOT NULL
            );",
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn log_intent(&self, intent: &PayIntent) -> Result<()> {
        let currency_str = serde_json::to_string(&intent.currency)?.replace("\"", "");
        sqlx::query(
            "INSERT INTO transactions (tx_id, sender, receiver, amount, currency, status, intent_sig, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, datetime('now'), datetime('now'))"
        )
        .bind(intent.tx_id.to_string())
        .bind(intent.from.to_string())
        .bind(intent.to.to_string())
        .bind(intent.amount as i64)
        .bind(currency_str)
        .bind("PENDING")
        .bind(&intent.signature)
        .execute(&self.pool)
        .await?;

        self.audit(intent.tx_id, "INTENT_RECEIVED").await?;
        Ok(())
    }

    pub async fn log_accept(&self, accept: &PayAccept) -> Result<()> {
        sqlx::query(
            "UPDATE transactions SET status = 'ACCEPTED', accept_sig = ?, updated_at = datetime('now') WHERE tx_id = ?"
        )
        .bind(&accept.signature)
        .bind(accept.tx_id.to_string())
        .execute(&self.pool)
        .await?;

        self.audit(accept.tx_id, "ACCEPT_RECEIVED").await?;
        Ok(())
    }

    pub async fn log_finality(&self, final_msg: &PayFinal) -> Result<()> {
        sqlx::query(
            "UPDATE transactions SET status = 'FINALIZED', final_sig = ?, updated_at = datetime('now') WHERE tx_id = ?"
        )
        .bind(&final_msg.signature)
        .bind(final_msg.tx_id.to_string())
        .execute(&self.pool)
        .await?;

        self.audit(final_msg.tx_id, "FINALIZED").await?;
        Ok(())
    }

    async fn audit(&self, tx_id: Uuid, event: &str) -> Result<()> {
        sqlx::query(
            "INSERT INTO audit_logs (tx_id, event, timestamp) VALUES (?, ?, datetime('now'))",
        )
        .bind(tx_id.to_string())
        .bind(event)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
