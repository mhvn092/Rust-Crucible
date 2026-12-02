//! Exercise 19: Compile-Time Typestate Pattern & `PhantomData`

use std::marker::PhantomData;

pub struct Disconnected;
pub struct Connected;
pub struct Authenticated;

/// `Client<State>` enforces at COMPILE TIME that you must `connect()` then `authenticate()`
/// before calling `send_command()`!
pub struct Client<State> {
    endpoint: String,
    token: Option<String>,
    _state: PhantomData<State>,
}

impl Client<Disconnected> {
    pub fn new(endpoint: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
            token: None,
            _state: PhantomData,
        }
    }

    pub fn connect(self) -> Client<Connected> {
        // TODO: transition Disconnected -> Connected
        todo!()
    }
}

impl Client<Connected> {
    pub fn authenticate(self, token: impl Into<String>) -> Result<Client<Authenticated>, &'static str> {
        // TODO: reject empty token, else transition Connected -> Authenticated
        let _ = token.into();
        todo!()
    }
}

impl Client<Authenticated> {
    pub fn send_command(&self, cmd: &str) -> String {
        // TODO: format "<endpoint>:<token>:<cmd>"
        let _ = cmd;
        todo!()
    }
}
