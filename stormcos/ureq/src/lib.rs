//! ureq's interface as craft-font-store uses it, with no HTTP client behind it: every request is
//! [`Error::Disabled`], before a name is looked up or a socket is made. StormCOS packages WordCraft
//! with this in ureq's place, so that no code in the program can fetch anything over HTTP, and so
//! that ring (C and assembly) is not linked. Fonts and updates come from the system's packages.

use std::convert::Infallible;
use std::fmt;
use std::time::Duration;

/// Why a request failed.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// An HTTP status other than 2xx; never made here.
    StatusCode(u16),
    /// A time limit passed; never made here.
    Timeout(Timeout),
    /// This build makes no requests.
    Disabled,
}

/// Which time limit passed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Timeout {
    /// The whole request.
    Global,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::StatusCode(code) => write!(f, "HTTP {code}"),
            Error::Timeout(_) => f.write_str("timed out"),
            Error::Disabled => f.write_str("this package makes no network requests"),
        }
    }
}

impl std::error::Error for Error {}

/// A proxy; there is none to name.
#[derive(Clone, Debug)]
pub enum Proxy {}

/// An agent's settings, which nothing reads.
#[derive(Clone, Debug, Default)]
pub struct Config(());

/// Takes the settings of ureq's builder.
#[derive(Clone, Debug, Default)]
pub struct ConfigBuilder(());

impl ConfigBuilder {
    #[must_use]
    pub fn proxy(self, _: Option<Proxy>) -> Self {
        self
    }
    #[must_use]
    pub fn https_only(self, _: bool) -> Self {
        self
    }
    #[must_use]
    pub fn user_agent(self, _: &str) -> Self {
        self
    }
    #[must_use]
    pub fn timeout_connect(self, _: Option<Duration>) -> Self {
        self
    }
    #[must_use]
    pub fn timeout_recv_response(self, _: Option<Duration>) -> Self {
        self
    }
    #[must_use]
    pub fn timeout_global(self, _: Option<Duration>) -> Self {
        self
    }
    #[must_use]
    pub fn max_redirects(self, _: u32) -> Self {
        self
    }
    #[must_use]
    pub fn http_status_as_error(self, _: bool) -> Self {
        self
    }
    #[must_use]
    pub fn build(self) -> Config {
        Config(())
    }
}

/// An agent that refuses every request.
#[derive(Clone, Debug)]
pub struct Agent(());

impl Agent {
    #[must_use]
    pub fn config_builder() -> ConfigBuilder {
        ConfigBuilder(())
    }
    #[must_use]
    pub fn new_with_config(_: Config) -> Self {
        Agent(())
    }
    #[must_use]
    pub fn get(&self, _: &str) -> Request {
        Request(())
    }
}

/// A request that is never sent.
#[derive(Debug)]
pub struct Request(());

impl Request {
    /// Always [`Error::Disabled`].
    pub fn call(self) -> Result<Response, Error> {
        Err(Error::Disabled)
    }
}

/// An answer, which there never is.
#[derive(Debug)]
pub struct Response(Infallible);

/// An answer's body, which there never is.
#[derive(Debug)]
pub struct Body(Infallible);

impl Response {
    #[must_use]
    pub fn body(&self) -> &Body {
        match self.0 {}
    }
    pub fn body_mut(&mut self) -> &mut Body {
        match self.0 {}
    }
}

impl Body {
    #[must_use]
    pub fn content_length(&self) -> Option<u64> {
        match self.0 {}
    }
    pub fn with_config(&mut self) -> &mut Self {
        self
    }
    pub fn limit(&mut self, _: u64) -> &mut Self {
        self
    }
    pub fn reader(&mut self) -> std::io::Empty {
        match self.0 {}
    }
}

#[cfg(test)]
mod tests {
    use super::{Agent, Error};

    #[test]
    fn every_request_is_refused() {
        let agent = Agent::new_with_config(Agent::config_builder().https_only(true).build());
        assert!(matches!(agent.get("https://example.com/").call(), Err(Error::Disabled)));
    }
}
