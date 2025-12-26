use gip_protocol::bank::Bank;
use gip_protocol::network::GipNetwork;
use gip_protocol::persistence::Database;
use gip_protocol::types::*;

#[tokio::test]
async fn test_full_payment_flow() {
    let db = Database::new("sqlite::memory:").await.unwrap();
    let network = GipNetwork::new(db);
    let chase = Bank::new("Chase");
    let hsbc = Bank::new("HSBC");

    let alice = GPI::new("alice", "chase", "us");
    let bob = GPI::new("bob", "hsbc", "uk");

    let intent = chase
        .create_pay_intent(alice, bob, 1000, Currency::USD)
        .await
        .unwrap();
    let accept = hsbc.receive_pay_intent(&intent).await.unwrap();

    let final_msg = network.process_payment(&intent, &accept).await;

    assert!(final_msg.is_ok());
    let msg = final_msg.unwrap();
    assert_eq!(msg.status, "FINAL");
    assert_eq!(msg.tx_id, intent.tx_id);
}

#[tokio::test]
async fn test_signature_validation_failure() {
    let db = Database::new("sqlite::memory:").await.unwrap();
    let network = GipNetwork::new(db);
    let chase = Bank::new("Chase");
    let hsbc = Bank::new("HSBC");

    let intent = chase
        .create_pay_intent(
            GPI::new("a", "b", "c"),
            GPI::new("d", "e", "f"),
            100,
            Currency::USD,
        )
        .await
        .unwrap();

    // Tamper with signature
    let mut tampered_intent = intent.clone();
    tampered_intent.signature = "bad_sig".to_string();

    // Receiver should reject it
    let accept_res = hsbc.receive_pay_intent(&tampered_intent).await;
    assert!(accept_res.is_err());
}
