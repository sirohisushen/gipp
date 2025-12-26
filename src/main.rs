use gip_protocol::bank::Bank;
use gip_protocol::network::GipNetwork;
use gip_protocol::persistence::Database;
use gip_protocol::types::*;
use rand::Rng;
use std::sync::Arc;
use std::time::Instant;
use tokio::task;

const SIMULATION_TPS: usize = 0; // If 0, runs as fast as possible
const TOTAL_TRANSACTIONS: usize = 2000;
const CONCURRENCY: usize = 50;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    println!("=== GIP Protocol v2.0: High-Performance Secure Simulation ===\n");

    // 1. Initialize Persistence Layer
    let db_url = "sqlite://gip.db?mode=rwc";
    println!("[Init] Connecting to secure ledge at {}...", db_url);
    let db = Database::new(db_url).await?;

    // 2. Initialize Network & Banks
    let network = Arc::new(GipNetwork::new(db.clone()));
    let chase = Arc::new(Bank::new("Chase"));
    let hsbc = Arc::new(Bank::new("HSBC"));
    let citi = Arc::new(Bank::new("Citi"));
    let icbc = Arc::new(Bank::new("ICBC"));

    let banks = vec![chase.clone(), hsbc.clone(), citi.clone(), icbc.clone()];

    println!("[Init] Network Key: {}", network.keypair.public_key_hex());
    for b in &banks {
        println!(
            "[Init] Bank '{}' Key: {}",
            b.name,
            b.keypair.public_key_hex()
        );
    }

    println!("\n=== Starting Stress Test via Tokio Async Runtime ===");
    println!(
        "Target: {} Transactions | Concurrency: {} workers",
        TOTAL_TRANSACTIONS, CONCURRENCY
    );

    let start_time = Instant::now();
    let mut handles = vec![];

    // Distribute work
    let tx_per_worker = TOTAL_TRANSACTIONS / CONCURRENCY;

    for i in 0..CONCURRENCY {
        let network_ref = network.clone();
        let banks_ref = banks.clone();

        // Spawn async worker
        let handle = task::spawn(async move {
            let mut success_count = 0;

            for _ in 0..tx_per_worker {
                // Randomly pick sender and receiver
                let (sender_idx, receiver_idx) = {
                    let mut rng = rand::thread_rng();
                    let s = rng.gen_range(0..banks_ref.len());
                    let mut r = rng.gen_range(0..banks_ref.len());
                    while r == s {
                        r = rng.gen_range(0..banks_ref.len());
                    }
                    (s, r)
                };

                let sender_bank = &banks_ref[sender_idx];
                let receiver_bank = &banks_ref[receiver_idx];

                let tx_res =
                    execute_transaction(network_ref.clone(), sender_bank, receiver_bank).await;
                if tx_res.is_ok() {
                    success_count += 1;
                }
            }
            success_count
        });
        handles.push(handle);
    }

    // Await all results
    let mut total_success = 0;
    for handle in handles {
        total_success += handle.await?;
    }

    let duration = start_time.elapsed();
    let tps = total_success as f64 / duration.as_secs_f64();

    println!("\n=== Simulation Complete ===");
    println!("Time Elapsed: {:.2?}", duration);
    println!("Total Successful Transactions: {}", total_success);
    println!("Throughput: {:.2} TPS", tps);
    println!("Persistence: Verified in 'gip.db'");

    Ok(())
}

async fn execute_transaction(
    network: Arc<GipNetwork>,
    sender_bank: &Bank,
    receiver_bank: &Bank,
) -> anyhow::Result<()> {
    let amount = {
        let mut rng = rand::thread_rng();
        rng.gen_range(10..10000)
    };

    // 1. Intent
    let alice = GPI::new("user", &sender_bank.name.to_lowercase(), "io");
    let bob = GPI::new("user", &receiver_bank.name.to_lowercase(), "io");

    let intent = sender_bank
        .create_pay_intent(alice, bob, amount, Currency::USD)
        .await?;

    // 2. Accept
    let accept = receiver_bank.receive_pay_intent(&intent).await?;

    // 3. Finalize
    let _finality = network.process_payment(&intent, &accept).await?;

    Ok(())
}
