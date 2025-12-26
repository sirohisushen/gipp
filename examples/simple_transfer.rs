use gip_protocol::bank::Bank;
use gip_protocol::network::GipNetwork;
use gip_protocol::persistence::Database;
use gip_protocol::types::*;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Running GIP Example: Simple Transfer");

    // In-memory DB for example
    let db = Database::new("sqlite::memory:").await?;
    let network = GipNetwork::new(db);

    let citi = Bank::new("Citi");
    let barclays = Bank::new("Barclays");

    let sender = GPI::new("user1", "citi", "us");
    let receiver = GPI::new("user2", "barclays", "uk");

    println!("Transferring 150.00 EUR from {} to {}", sender, receiver);

    let intent = citi
        .create_pay_intent(sender, receiver, 15000, Currency::EUR)
        .await?;

    let accept = barclays.receive_pay_intent(&intent).await?;
    let finality = network.process_payment(&intent, &accept).await?;

    println!("Finalized: {} at {}", finality.status, finality.timestamp);
    println!("Final Signature: {}", finality.signature);

    Ok(())
}
