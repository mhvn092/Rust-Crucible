use ex05_option_result_and_errors::*;
use std::error::Error;

#[test]
fn test_parse_port_and_error_trait() {
    assert_eq!(parse_port(&["host=localhost", "port=8080"]), Ok(8080));
    assert_eq!(
        parse_port(&["host=localhost"]),
        Err(ConfigError::MissingKey("port".into()))
    );
    assert_eq!(parse_port(&["port=0"]), Err(ConfigError::PortOutOfRange(0)));

    let err = parse_port(&["port=abc"]).unwrap_err();
    assert!(matches!(err, ConfigError::InvalidPort(_)));
    assert!(err.source().is_some());
    assert!(!err.to_string().is_empty());
}
