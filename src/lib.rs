//! Which proof a German generating plant needs under NELEV, checked ZEREZ numbers, and what a
//! certificate's status means: cited by paragraph. Offline, with an optional client for the register.
//!
//! ZEREZ is the German register of unit and component certificates (Zentrales Register für
//! Einheiten- und Komponentenzertifikate). NELEV is the regulation that says which of them a
//! plant needs before it is connected to the grid.
//!
//! | Question | Start at |
//! |---|---|
//! | Which documents does this plant need? | [`ConnectionPoint::proof`] |
//! | Is this a well-formed ZEREZ number? | [`CertificateNumber`], [`UnitNumber`], [`Number`] |
//! | May this certificate be used today? | [`Certificate::usable_for`] |
//! | What does the register say about it? | `Client`, feature `client` |
//!
//! ```
//! use zerez::{ConnectionPoint, Plant, Power, Voltage};
//!
//! let point = ConnectionPoint {
//!     synchronous: Power::ZERO,
//!     non_synchronous: Power::from_kilowatts(300),
//!     storage: Power::from_kilowatts(100),
//!     feed_in: Power::from_kilowatts(300),
//!     voltage: Voltage::Medium,
//! };
//! assert_eq!(
//!     point.proof(Plant::NonSynchronous)?.to_string(),
//!     "a plant certificate and a declaration of conformity, because feed-in is 30 kW over \
//!      the limit of the simpler proof (NELEV § 2(2), (2a))"
//! );
//! # Ok::<(), zerez::PlantError>(())
//! ```
//!
//! Without features the crate uses no network, clock or file, does not allocate, and works
//! without `std`. A well-formed number may still not exist: only the register knows.
//!
//! Features, all off by default:
//!
//! - `client`: a blocking client that asks the register. Needs `std`.
//! - `register`: the questions and answers alone, for your own HTTP client. Needs an allocator.
//! - `serde`: numbers and power as text.
//!
//! This is not legal advice. The regulation, the register and the grid operator decide.
#![no_std]

#[cfg(feature = "register")]
extern crate alloc;
#[cfg(feature = "client")]
extern crate std;

mod certificate;
#[cfg(feature = "client")]
mod client;
mod nelev;
mod number;
mod power;
#[cfg(feature = "register")]
pub mod register;
#[cfg(feature = "serde")]
mod text;

pub use certificate::{Certificate, Kind, Reason, Status, Usability, Use, ValidUntil, Verdict};
#[cfg(feature = "client")]
pub use client::Client;
/// Calendar dates, from [`jiff`].
pub use jiff::civil;
pub use nelev::{
    ConnectionPoint, Dispute, Document, Eaav, Excess, NELEV_EDITION, Plant, PlantError, PlantType, Proof,
    Voltage,
};
pub use number::{CertificateNumber, Expected, Number, NumberError, UnitNumber};
pub use power::{Power, PowerError};

/// The Rust examples of the README and the site, as tests.
#[cfg(doctest)]
mod documentation {
    #[doc = include_str!("../README.md")]
    struct Readme;
    #[doc = include_str!("../site/includes/snippet-rust.md")]
    struct Landing;
    #[doc = include_str!("../site/content/docs/getting-started.md")]
    struct GettingStarted;
    #[doc = include_str!("../site/content/docs/zerez-numbers.md")]
    struct ZerezNumbers;
    #[cfg(feature = "client")]
    #[doc = include_str!("../site/content/docs/register.md")]
    struct Register;
}
