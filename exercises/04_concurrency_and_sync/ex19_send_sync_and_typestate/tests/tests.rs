use ex19_send_sync_and_typestate::*;

#[test]
fn test_typestate_transitions() {
    let c = Client::new("wss://api.local").connect();
    assert!(Client::new("x").connect().authenticate("").is_err());
    let authed = c.authenticate("secret").unwrap();
    assert_eq!(authed.send_command("PING"), "wss://api.local:secret:PING");
}
