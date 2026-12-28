use core::fmt;

use jiff::civil::Date;

use crate::Number;

/// What kind of document an entry of the register is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A certificate.
    Certificate,
    /// A manufacturer's declaration.
    Declaration,
    /// A confirmation for a prototype.
    Prototype,
    /// Anything else. Never usable.
    Unknown,
}

impl Kind {
    /// Reads the register's German or English text ("Art des Nachweisdokuments"), in any letter
    /// case. Every text but "Zertifikat", "Herstellererklärung", "Prototypenbestätigung" and
    /// their translations is [`Unknown`](Self::Unknown).
    #[must_use]
    pub fn from_register(text: &str) -> Self {
        const KNOWN: [(&str, Kind); 6] = [
            ("zertifikat", Kind::Certificate),
            ("herstellererklärung", Kind::Declaration),
            ("prototypenbestätigung", Kind::Prototype),
            ("certificate", Kind::Certificate),
            ("manufacturer's declaration", Kind::Declaration),
            ("prototype confirmation", Kind::Prototype),
        ];
        let text = text.trim();
        KNOWN
            .into_iter()
            .find(|(known, _)| strip_start(text, known) == Some(""))
            .map_or(Self::Unknown, |(_, kind)| kind)
    }
}

/// The status the register shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Status {
    /// "gültig"
    Valid,
    /// "gültig (erweitert durch …)"
    Extended,
    /// "zurückgezogen (nicht ersetzt)" or "zurückgezogen"
    Withdrawn,
    /// "zurückgezogen (ersetzt durch …)" or "ersetzt"
    Replaced,
    /// "abgelaufen": the period has ended. Not the same as invalid.
    Expired,
    /// "ungültig"
    Invalid,
    /// A text this version does not know. Never usable.
    Unknown,
}

impl Status {
    /// Reads the register's German or English text, in any letter case, with or without the
    /// number after "durch" or "by". Its interface writes "Expired / Invalid" for "abgelaufen"
    /// and "Void" for "ungültig". Every other text is [`Unknown`](Self::Unknown).
    ///
    /// ```
    /// use zerez::Status;
    ///
    /// assert_eq!(Status::from_register("gültig (erweitert durch ZE-R018-RV36)"), Status::Extended);
    /// assert_eq!(Status::from_register("ungültig"), Status::Invalid);
    /// assert_eq!(Status::from_register("vermutlich gültig"), Status::Unknown);
    /// ```
    #[must_use]
    pub fn from_register(text: &str) -> Self {
        const PLAIN: [(&str, Status); 12] = [
            ("gültig", Status::Valid),
            ("ungültig", Status::Invalid),
            ("abgelaufen", Status::Expired),
            ("zurückgezogen", Status::Withdrawn),
            ("zurückgezogen (nicht ersetzt)", Status::Withdrawn),
            ("ersetzt", Status::Replaced),
            ("valid", Status::Valid),
            ("valid / ongoing", Status::Valid),
            ("void", Status::Invalid),
            ("expired", Status::Expired),
            ("expired / invalid", Status::Expired),
            ("withdrawn (not replaced)", Status::Withdrawn),
        ];
        const WITH_NUMBER: [(&str, Status); 4] = [
            ("gültig (erweitert durch", Status::Extended),
            ("zurückgezogen (ersetzt durch", Status::Replaced),
            ("valid (extended by", Status::Extended),
            ("withdrawn (replaced by", Status::Replaced),
        ];
        let text = text.trim();
        for (known, status) in PLAIN {
            if strip_start(text, known) == Some("") {
                return status;
            }
        }
        for (known, status) in WITH_NUMBER {
            if let Some(number) = strip_start(text, known).and_then(|rest| rest.strip_suffix(')')) {
                let number = number.trim();
                if matches!(number, "" | "…" | "...") || number.parse::<Number>().is_ok() {
                    return status;
                }
            }
        }
        Self::Unknown
    }
}

/// The rest of `text` after `start`, which is lower case; `text` may be in any case.
fn strip_start<'a>(text: &'a str, start: &str) -> Option<&'a str> {
    let mut chars = text.chars();
    for expected in start.chars() {
        if !chars.next()?.to_lowercase().eq([expected]) {
            return None;
        }
    }
    Some(chars.as_str())
}

/// What a certificate is to prove. The answer depends on it: an expired certificate still
/// covers a plant in operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Use {
    /// The plant is connected for the first time.
    FirstConnection,
    /// The plant is in operation, and its properties are still those the certificate describes.
    ///
    /// This also holds when it is put back into service at the same connection point, or at a new
    /// one the grid operator assigned (NELEV § 5(5) s. 3).
    InOperation,
}

/// The end of a certificate's validity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValidUntil {
    /// The last day.
    Day(Date),
    /// The certificate has none. So it is under VDE-AR-N 4105, the low-voltage rules, which know
    /// only the day of issue.
    NoEnd,
    /// Not known: never usable for a first connection.
    Unknown,
}

/// What the register shows about a certificate, as the caller read it.
///
/// ```
/// use zerez::{Certificate, Kind, Reason, Status, Use, ValidUntil, Verdict, civil::date};
///
/// let certificate = Certificate {
///     kind: Kind::Certificate,
///     status: Status::from_register("abgelaufen"),
///     valid_from: Some(date(2021, 3, 1)),
///     valid_until: ValidUntil::Day(date(2026, 2, 28)),
/// };
/// let today = date(2026, 12, 28);
///
/// let new_plant = certificate.usable_for(Use::FirstConnection, today);
/// assert_eq!((new_plant.verdict, new_plant.reason), (Verdict::NotUsable, Reason::Expired));
/// assert_eq!(new_plant.citation(), Some("NELEV § 5(5) s. 2"));
///
/// let running_plant = certificate.usable_for(Use::InOperation, today);
/// assert_eq!(running_plant.verdict, Verdict::Usable);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Certificate {
    /// The kind of document.
    pub kind: Kind,
    /// The status.
    pub status: Status,
    /// The first day of validity, or the day of issue.
    pub valid_from: Option<Date>,
    /// The last day of validity.
    pub valid_until: ValidUntil,
}

impl Certificate {
    /// Whether the certificate can be used for this on that day. The first and the last day of
    /// validity count as valid.
    ///
    /// The verdict is about the entry alone. Whether the certificate describes the unit that is
    /// installed, and the rules it was issued under, stay with the caller.
    #[must_use]
    pub fn usable_for(self, purpose: Use, day: Date) -> Usability {
        use Verdict::{NotUsable, PersonDecides, Unknown, Usable};

        let first = purpose == Use::FirstConnection;
        let past_end = matches!(self.valid_until, ValidUntil::Day(end) if day > end);
        let answer = |verdict, reason, citation| Usability { verdict, reason, citation };

        // In this order: what stops a certificate comes first, "usable" needs everything known.
        match (self.status, self.kind) {
            (Status::Invalid, kind) => {
                // NELEV speaks of certificates only.
                let citation = if first { "NELEV § 5(4)" } else { "NELEV § 6(2) s. 1 no. 2" };
                let citation = (kind == Kind::Certificate).then_some(citation);
                return answer(NotUsable, Reason::Invalid, citation);
            }
            (Status::Unknown, _) => return answer(Unknown, Reason::UnknownStatus, None),
            (_, Kind::Unknown) => return answer(Unknown, Reason::UnknownKind, None),
            (_, Kind::Declaration | Kind::Prototype) => {
                return answer(PersonDecides, Reason::NotACertificate, None);
            }
            (Status::Withdrawn | Status::Replaced, Kind::Certificate) => {
                let reason =
                    if self.status == Status::Replaced { Reason::Replaced } else { Reason::Withdrawn };
                return answer(if first { NotUsable } else { PersonDecides }, reason, None);
            }
            (Status::Valid | Status::Extended | Status::Expired, Kind::Certificate) => {}
        }

        let not_begun = self.valid_from.is_some_and(|start| day < start);
        if !first && not_begun {
            // Something else must have covered the plant until then.
            return answer(PersonDecides, Reason::NotYetValid, None);
        }
        if self.status == Status::Expired && self.valid_until == ValidUntil::NoEnd {
            // § 5(5) speaks of a period that has ended; this certificate has none.
            return answer(if first { NotUsable } else { Usable }, Reason::MarkedExpired, None);
        }
        let expired = self.status == Status::Expired || past_end;
        if !first {
            return if expired {
                answer(Usable, Reason::Expired, Some("NELEV § 5(5) s. 1"))
            } else {
                answer(Usable, Reason::Valid, None)
            };
        }
        if expired {
            return answer(NotUsable, Reason::Expired, Some("NELEV § 5(5) s. 2"));
        }
        if not_begun {
            return answer(NotUsable, Reason::NotYetValid, None);
        }
        if self.valid_from.is_none() || self.valid_until == ValidUntil::Unknown {
            return answer(PersonDecides, Reason::MissingDate, None);
        }
        answer(Usable, Reason::Valid, None)
    }
}

/// The answer of [`Certificate::usable_for`]. [`Display`](fmt::Display) is one English sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Usability {
    /// The answer.
    pub verdict: Verdict,
    /// Why.
    pub reason: Reason,
    citation: Option<&'static str>,
}

impl Usability {
    /// The rule of NELEV behind the answer. `None` when the answer rests on the register's own
    /// explanation of its statuses, or on missing data.
    #[must_use]
    pub const fn citation(self) -> Option<&'static str> {
        self.citation
    }
}

impl fmt::Display for Usability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.verdict, self.reason)?;
        self.citation.map_or(Ok(()), |citation| write!(f, " ({citation})"))
    }
}

/// Whether a certificate can be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Verdict {
    /// It can.
    Usable,
    /// It cannot.
    NotUsable,
    /// The register's entry does not settle it.
    PersonDecides,
    /// The entry holds something this version does not know.
    Unknown,
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Self::Usable => "usable",
            Self::NotUsable => "not usable",
            Self::PersonDecides => "a person decides",
            Self::Unknown => "unknown",
        })
    }
}

/// Why a certificate can or cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Reason {
    /// Status and dates allow it.
    Valid,
    /// Its period has ended.
    Expired,
    /// It has no last day, but the register marks it expired: usually there is a newer
    /// certificate for the same unit.
    MarkedExpired,
    /// Its period has not begun. For a plant in operation, look for the certificate it was connected
    /// with.
    NotYetValid,
    /// The register marks it invalid.
    Invalid,
    /// It was withdrawn and not replaced.
    Withdrawn,
    /// It was withdrawn and replaced.
    Replaced,
    /// The first or the last day of validity is missing.
    MissingDate,
    /// A declaration or a prototype confirmation.
    NotACertificate,
    /// The status text is not one of the register's.
    UnknownStatus,
    /// The kind of document is not known.
    UnknownKind,
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Self::Valid => "the certificate is valid",
            Self::Expired => "the certificate has expired",
            Self::MarkedExpired => {
                "the register marks the certificate expired; look for a newer one of the same unit"
            }
            Self::NotYetValid => "the certificate is not valid yet",
            Self::Invalid => "the register marks the certificate invalid",
            Self::Withdrawn => "the certificate was withdrawn",
            Self::Replaced => "the certificate was withdrawn and replaced",
            Self::MissingDate => "the first or last day of validity is missing",
            Self::NotACertificate => "the document is not a certificate",
            Self::UnknownStatus => "the status is not known",
            Self::UnknownKind => "the kind of document is not known",
        })
    }
}
