use std::{format, string::ToString, time::Duration, vec::Vec};

use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::{
    CertificateNumber, UnitNumber,
    register::{Answer, ENDPOINT, Entry, Links, MAX_ANSWER, Query, RegisterError, Timestamp, data, short},
};

/// Asks the register, blocking, one request at a time.
///
/// ```no_run
/// use zerez::{Client, Use, civil::date};
///
/// let client = Client::new();
/// if let Some(entry) = client.unit("ZE-KAXY-0FY3-0003".parse()?)? {
///     let usability = entry.certificate.usable_for(Use::FirstConnection, date(2026, 12, 28));
///     println!("{}: {usability}", entry.model);
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// It uses the interface behind the search page of zerez.net, which needs no account, is not
/// documented and can change. TLS is the operating system's: on Linux, building needs the headers
/// of OpenSSL. For another HTTP client, or async, see [`register`](crate::register).
#[derive(Debug, Clone)]
pub struct Client {
    agent: ureq::Agent,
    endpoint: std::string::String,
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

impl Client {
    /// A client for the public register that waits up to 30 seconds for an answer.
    #[must_use]
    pub fn new() -> Self {
        Self::with(ENDPOINT, Duration::from_secs(30))
    }

    /// A client for another address, such as a proxy or a test server, and another time limit.
    #[must_use]
    pub fn with(endpoint: &str, timeout: Duration) -> Self {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .http_status_as_error(false)
            .max_redirects(0)
            .tls_config(tls)
            .build();
        Self { agent: config.into(), endpoint: endpoint.to_string() }
    }

    fn send(&self, query: &Query) -> Result<Vec<u8>, RegisterError> {
        let unavailable = |error: ureq::Error| RegisterError::Unavailable(short(&error.to_string()));
        let mut response = self
            .agent
            .post(&self.endpoint)
            .header("Content-Type", "application/json")
            .send(query.body())
            .map_err(unavailable)?;
        let limit = u64::try_from(MAX_ANSWER).unwrap_or(u64::MAX);
        let body = response.body_mut().with_config().limit(limit).read_to_vec().map_err(unavailable)?;
        let status = response.status();
        if !status.is_success() {
            // The register explains a refusal in JSON; a gateway in between does not.
            return Err(match data(&body) {
                Err(refused @ RegisterError::Refused(_)) => refused,
                _ => RegisterError::Unavailable(format!("HTTP {}", status.as_u16())),
            });
        }
        Ok(body)
    }

    fn ask(&self, query: &Query) -> Result<Answer, RegisterError> {
        Answer::read(&self.send(query)?, Timestamp::now())
    }

    /// The entry of one unit, or `None` if the register does not have it.
    ///
    /// # Errors
    /// If the register gives no answer that can be read.
    pub fn unit(&self, number: UnitNumber) -> Result<Option<Entry>, RegisterError> {
        Ok(self.units(&[number])?.pop().flatten())
    }

    /// The entries of many units, in the order of `numbers`; `None` for a unit the register does
    /// not have. One request for each 100 numbers.
    ///
    /// # Errors
    /// If the register gives no answer that can be read.
    pub fn units(&self, numbers: &[UnitNumber]) -> Result<Vec<Option<Entry>>, RegisterError> {
        let mut found = Vec::new();
        for query in Query::units(numbers) {
            found.extend(self.ask(&query)?.all()?);
        }
        found.sort_by_key(|entry| entry.unit);
        Ok(numbers
            .iter()
            .map(|number| {
                let place = found.binary_search_by_key(number, |entry| entry.unit).ok()?;
                found.get(place).cloned()
            })
            .collect())
    }

    /// The entries of all units of a certificate; empty if the register does not have it.
    ///
    /// # Errors
    /// If the register gives no answer that can be read.
    pub fn certificate(&self, number: CertificateNumber) -> Result<Vec<Entry>, RegisterError> {
        self.ask(&Query::certificate(number))?.all()
    }

    /// The first 50 entries that have every word in the model, the holder or a number; none
    /// without a word.
    ///
    /// # Errors
    /// If the register gives no answer that can be read.
    pub fn search(&self, words: &str) -> Result<Answer, RegisterError> {
        Query::search(words).map_or_else(|| Ok(Answer::default()), |query| self.ask(&query))
    }

    /// Which certificate replaces or extends this one.
    ///
    /// # Errors
    /// If the register gives no answer that can be read.
    pub fn links(&self, number: CertificateNumber) -> Result<Links, RegisterError> {
        Links::read(&self.send(&Query::links(number))?)
    }
}
