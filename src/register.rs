//! What to ask the register, and how to read its answer. No network: send [`Query::body`] with
//! any HTTP client, or use [`Client`](crate::Client).
//!
//! This is the interface behind the search page of zerez.net. It needs no account, is not
//! documented, and can change at any time. Ask it considerately, one request at a time.
//!
//! Its server renegotiates TLS 1.2, which `rustls` does not support: the connection is reset. Give
//! your HTTP client the TLS of the operating system (`native-tls`).

use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::fmt;

pub use jiff::Timestamp;
use jiff::{civil::Date, tz::TimeZone};
use serde_json::{Value, json};

use crate::{Certificate, CertificateNumber, Kind, Power, Status, UnitNumber, ValidUntil};

/// Where to `POST` a [`Query`], with `Content-Type: application/json`.
pub const ENDPOINT: &str = "https://app-zerez-weeu-gatewaysvc-prod-01.azurewebsites.net/graphql/";

/// No answer to a [`Query`] is longer than this many bytes: stop reading there.
pub const MAX_ANSWER: usize = 8 * 1024 * 1024;

const UNITS_PER_QUERY: usize = 100;
const ENTRIES: &str = "query($where:UnitOverviewFilterInput,$take:Int){unitOverview(take:$take,where:$where,\
    order:[{unitCode:ASC}]){totalCount items{unitCode certificateNumber certificateTypeName \
    certificateValidityStatusName certificateIssueDate validityStartDate validityEndDate \
    certificateHolderName modelName category maxActivePower is4105 certificateNormIssueDateDescriptions}}}";
const LINKS: &str = "query($where:CertificateFilterInput){certificates(take:1,where:$where){items{\
    replacedByCertificate{certificateCode} extendedByCertificate{certificateCode}}}}";

/// One question to the register, as the body of a `POST` request to [`ENDPOINT`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query(String);

impl Query {
    fn entries(filter: &Value, take: usize) -> Self {
        Self(json!({"query": ENTRIES, "variables": {"where": filter, "take": take}}).to_string())
    }

    /// The entries of these units, 100 in each query. Read them with [`Answer::read`] and
    /// [`Answer::all`]; a unit that is missing there is not in the register.
    pub fn units(numbers: &[UnitNumber]) -> impl Iterator<Item = Self> + '_ {
        numbers.chunks(UNITS_PER_QUERY).map(|numbers| {
            let numbers: Vec<String> = numbers.iter().map(ToString::to_string).collect();
            Self::entries(&json!({"unitCode": {"in": numbers}}), UNITS_PER_QUERY)
        })
    }

    /// The entries of all units of a certificate, at most 1000. Read them with [`Answer::read`]
    /// and [`Answer::all`].
    #[must_use]
    pub fn certificate(number: CertificateNumber) -> Self {
        let start = alloc::format!("{number}-");
        Self::entries(&json!({"unitCode": {"startsWith": start}}), 1000)
    }

    /// The first 50 entries that have every word in the model, the holder, the ZEREZ number or
    /// the certifier's number, in any letter case; `None` without a word. Read them with
    /// [`Answer::read`].
    #[must_use]
    pub fn search(words: &str) -> Option<Self> {
        let every: Vec<Value> = words
            .split_whitespace()
            .map(|word| {
                json!({"or": [
                    {"modelName": {"contains": word}},
                    {"certificateHolderName": {"contains": word}},
                    {"unitCode": {"contains": word.to_uppercase()}},
                    {"certificateNumber": {"contains": word}},
                ]})
            })
            .collect();
        (!every.is_empty()).then(|| Self::entries(&json!({"and": every}), 50))
    }

    /// Which certificate replaces or extends this one. Read it with [`Links::read`].
    #[must_use]
    pub fn links(number: CertificateNumber) -> Self {
        let filter = json!({"certificateCode": {"eq": number.to_string()}});
        Self(json!({"query": LINKS, "variables": {"where": filter}}).to_string())
    }

    /// The JSON to send.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.0
    }
}

/// A unit in the register, with its certificate.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Entry {
    /// The number of the unit; it contains the number of the certificate.
    pub unit: UnitNumber,
    /// Kind, status and dates, ready for [`Certificate::usable_for`].
    ///
    /// The register writes 1900-01-01 for a day that is missing. A certificate only under
    /// VDE-AR-N 4105 has a day of issue and no last day; the register then repeats the first
    /// day as the last, or leaves both out. That becomes [`ValidUntil::NoEnd`], from the day of
    /// issue.
    pub certificate: Certificate,
    /// The kind of document in the register's own words.
    pub kind_text: String,
    /// The status in the register's own words.
    pub status_text: String,
    /// When the register was read. NELEV § 4(8) lets the user rely on what it said then.
    pub read_at: Timestamp,
    /// The day of issue.
    pub issued: Option<Date>,
    /// The number the certifier gave the document. Not a ZEREZ number.
    pub document_number: String,
    /// The holder of the certificate, usually the manufacturer.
    pub holder: Option<String>,
    /// The model.
    pub model: String,
    /// What the unit is, in the register's own words, such as `INVERTER`.
    pub category: String,
    /// The maximum active power, if the register states one that is exact to the milliwatt.
    pub max_active_power: Option<Power>,
    /// Whether the certificate is under the low-voltage rules (VDE-AR-N 4105), as NELEV § 2(4)
    /// asks for the simpler proof.
    pub low_voltage_rules: bool,
    /// The technical rules with their editions, in the register's own words.
    pub technical_rules: Option<String>,
}

/// The entries that match a [`Query`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Answer {
    /// The entries, in the order of their numbers.
    pub entries: Vec<Entry>,
    /// How many match. More than `entries` holds if the query has a limit.
    pub total: u64,
}

impl Answer {
    /// Reads the answer to a query for entries, received at `read_at`.
    ///
    /// # Errors
    /// If the register refuses the query, or its answer has changed shape.
    pub fn read(body: &[u8], read_at: Timestamp) -> Result<Self, RegisterError> {
        let data = data(body)?;
        let found = member(&data, "unitOverview")?;
        let entries =
            list(found, "items")?.iter().map(|value| entry(value, read_at)).collect::<Result<_, _>>()?;
        let total = member(found, "totalCount")?.as_u64().ok_or(RegisterError::Changed("totalCount"))?;
        Ok(Self { entries, total })
    }

    /// The entries, if none is missing. Only a search may leave some out.
    ///
    /// # Errors
    /// [`RegisterError::Incomplete`] if more match than the register gave: then a unit that is not
    /// here may still be registered.
    pub fn all(self) -> Result<Vec<Entry>, RegisterError> {
        let given = self.entries.len();
        if u64::try_from(given).is_ok_and(|given| given >= self.total) {
            Ok(self.entries)
        } else {
            Err(RegisterError::Incomplete { given, total: self.total })
        }
    }
}

/// The certificates that follow another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Links {
    /// The certificate that replaces it. That one may be replaced again.
    pub replaced_by: Option<CertificateNumber>,
    /// The certificate that extends it.
    pub extended_by: Option<CertificateNumber>,
}

impl Links {
    /// Reads the answer to [`Query::links`]. A certificate that is not in the register has none.
    ///
    /// # Errors
    /// If the register refuses the query, or its answer has changed shape.
    pub fn read(body: &[u8]) -> Result<Self, RegisterError> {
        let data = data(body)?;
        let Some(found) = list(member(&data, "certificates")?, "items")?.first() else {
            return Ok(Self::default());
        };
        let link = |name| match member(found, name)? {
            Value::Null => Ok(None),
            other => number(other, "certificateCode").map(Some),
        };
        Ok(Self { replaced_by: link("replacedByCertificate")?, extended_by: link("extendedByCertificate")? })
    }
}

/// Why there is no answer from the register. A number that is not registered is not an error.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RegisterError {
    /// The register could not be reached, or did not answer in time.
    Unavailable(String),
    /// The register refused the query; its first message, shortened.
    Refused(String),
    /// The answer is not what this version can read. The field that was missing or different.
    Changed(&'static str),
    /// The register gave fewer entries than match.
    Incomplete {
        /// How many it gave.
        given: usize,
        /// How many match.
        total: u64,
    },
}

impl fmt::Display for RegisterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(why) => write!(f, "the register is not available: {why}"),
            Self::Refused(why) => write!(f, "the register refused the query: {why}"),
            Self::Changed(field) => {
                write!(f, "the register's answer has changed and cannot be read: {field}")
            }
            Self::Incomplete { given, total } => {
                write!(f, "the register gave only {given} of {total} entries")
            }
        }
    }
}

impl core::error::Error for RegisterError {}

/// Foreign text for a message: one short line, control characters escaped.
pub(crate) fn short(text: &str) -> String {
    text.chars().take(200).flat_map(char::escape_debug).collect()
}

pub(crate) fn data(body: &[u8]) -> Result<Value, RegisterError> {
    let mut answer: Value = serde_json::from_slice(body).map_err(|_| RegisterError::Changed("JSON"))?;
    if let Some(error) = answer.get("errors").and_then(Value::as_array).and_then(|all| all.first()) {
        let message = error.get("message").and_then(Value::as_str).unwrap_or("no reason given");
        return Err(RegisterError::Refused(short(message)));
    }
    answer.get_mut("data").map(Value::take).ok_or(RegisterError::Changed("data"))
}

fn member<'a>(value: &'a Value, name: &'static str) -> Result<&'a Value, RegisterError> {
    value.get(name).ok_or(RegisterError::Changed(name))
}

fn list<'a>(value: &'a Value, name: &'static str) -> Result<&'a Vec<Value>, RegisterError> {
    member(value, name)?.as_array().ok_or(RegisterError::Changed(name))
}

fn optional(value: &Value, name: &'static str) -> Result<Option<String>, RegisterError> {
    match member(value, name)? {
        Value::Null => Ok(None),
        Value::String(text) => Ok(Some(text.trim().to_string())),
        _ => Err(RegisterError::Changed(name)),
    }
}

fn text(value: &Value, name: &'static str) -> Result<String, RegisterError> {
    optional(value, name)?.ok_or(RegisterError::Changed(name))
}

fn number<T: core::str::FromStr>(value: &Value, name: &'static str) -> Result<T, RegisterError> {
    text(value, name)?.parse().map_err(|_| RegisterError::Changed(name))
}

/// A day in Germany: the register writes some days as midnight there, in UTC.
fn day(value: &Value, name: &'static str) -> Result<Option<Date>, RegisterError> {
    let Some(text) = optional(value, name)? else { return Ok(None) };
    let changed = |_| RegisterError::Changed(name);
    let time: Timestamp = text.parse().map_err(changed)?;
    let germany = TimeZone::posix("CET-1CEST,M3.5.0,M10.5.0/3").map_err(changed)?;
    let day = germany.to_datetime(time).date();
    Ok((day.year() > 1900).then_some(day))
}

fn entry(value: &Value, read_at: Timestamp) -> Result<Entry, RegisterError> {
    let kind_text = text(value, "certificateTypeName")?;
    let status_text = text(value, "certificateValidityStatusName")?;
    let technical_rules = optional(value, "certificateNormIssueDateDescriptions")?;
    let issued = day(value, "certificateIssueDate")?;
    let start = day(value, "validityStartDate")?;
    let end = day(value, "validityEndDate")?;

    let only_low_voltage = technical_rules
        .as_deref()
        .is_some_and(|rules| rules.split(',').all(|rule| rule.trim().starts_with("VDE-AR-N 4105")));
    let (valid_from, valid_until) = match end {
        None if only_low_voltage => (start.or(issued), ValidUntil::NoEnd),
        Some(end) if only_low_voltage && start == Some(end) => (issued, ValidUntil::NoEnd),
        None => (start, ValidUntil::Unknown),
        Some(end) => (start, ValidUntil::Day(end)),
    };

    Ok(Entry {
        unit: number(value, "unitCode")?,
        certificate: Certificate {
            kind: Kind::from_register(&kind_text),
            status: Status::from_register(&status_text),
            valid_from,
            valid_until,
        },
        read_at,
        kind_text,
        status_text,
        issued,
        document_number: text(value, "certificateNumber")?,
        holder: optional(value, "certificateHolderName")?,
        model: text(value, "modelName")?,
        category: text(value, "category")?,
        max_active_power: match member(value, "maxActivePower")? {
            Value::Null => None,
            Value::Number(kilowatts) => kilowatts.to_string().parse().ok(),
            _ => return Err(RegisterError::Changed("maxActivePower")),
        },
        low_voltage_rules: member(value, "is4105")?.as_bool().ok_or(RegisterError::Changed("is4105"))?,
        technical_rules,
    })
}
