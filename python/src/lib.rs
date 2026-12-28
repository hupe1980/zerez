//! Native classes for the typed Python package.
use pyo3::{
    exceptions::{PyException, PyTypeError, PyValueError},
    prelude::*,
    sync::PyOnceLock,
    types::{PyBool, PyDate, PyDateTime, PyDict, PyFloat, PyInt, PyString, PyTuple, PyType},
};
use zerez::register::{self, Query, Timestamp};
use zerez::{
    Dispute, Document, Eaav as EaavKind, Kind, Plant, Power, Reason, Status, Use, ValidUntil, Verdict,
    Voltage, civil::Date,
};

pyo3::create_exception!(zerez, ZerezError, PyValueError, "The input is not valid. The message says why.");

pyo3::create_exception!(
    zerez,
    RegisterError,
    PyException,
    "No answer from the register. `reason` is unavailable, refused, changed or incomplete."
);

fn error(e: impl std::fmt::Display) -> PyErr {
    ZerezError::new_err(e.to_string())
}

/// A Rust enum as the strings Python uses, and back for the enums that are input.
macro_rules! names {
    ($to:ident, $from:ident; $type:ident; $($variant:ident = $name:literal),+) => {
        names!($to; $type; $($variant = $name),+);
        fn $from(name: &str) -> Option<$type> {
            match name {
                $($name => Some($type::$variant),)+
                _ => None,
            }
        }
    };
    ($to:ident; $type:ident; $($variant:ident = $name:literal),+) => {
        fn $to(value: $type) -> &'static str {
            match value {
                $($type::$variant => $name,)+
                #[allow(unreachable_patterns, reason = "some of the enums are non_exhaustive")]
                _ => "unknown",
            }
        }
    };
}
names!(dispute_name; Dispute; TypeBOnly = "type_b_only", LowVoltageRules = "low_voltage_rules",
    HighVoltage = "high_voltage");
names!(eaav_name; EaavKind; Settings = "settings", SettingsAndProtection = "settings_and_protection",
    SettingsProtectionAndMonitoring = "settings_protection_and_monitoring");
names!(voltage_name, voltage; Voltage; Low = "low", Medium = "medium", High = "high");
names!(kind_name, kind; Kind; Certificate = "certificate", Declaration = "declaration",
    Prototype = "prototype", Unknown = "unknown");
names!(status_name, status; Status; Valid = "valid", Extended = "extended", Withdrawn = "withdrawn",
    Replaced = "replaced", Expired = "expired", Invalid = "invalid", Unknown = "unknown");
names!(verdict_name; Verdict; Usable = "usable", NotUsable = "not_usable",
    PersonDecides = "person_decides", Unknown = "unknown");
names!(reason_name; Reason; Valid = "valid", Expired = "expired", MarkedExpired = "marked_expired",
    NotYetValid = "not_yet_valid",
    Invalid = "invalid", Withdrawn = "withdrawn", Replaced = "replaced", MissingDate = "missing_date",
    NotACertificate = "not_a_certificate", UnknownStatus = "unknown_status", UnknownKind = "unknown_kind");
names!(document_name; Document; UnitCertificates = "unit_certificates", ProtectionTest = "protection_test",
    PlantCertificate = "plant_certificate", ConformityDeclaration = "conformity_declaration",
    SimulationModels = "simulation_models");

fn decimal<'py>(py: Python<'py>) -> PyResult<&'py Bound<'py, PyType>> {
    static DECIMAL: PyOnceLock<Py<PyType>> = PyOnceLock::new();
    DECIMAL.import(py, "decimal", "Decimal")
}

/// Kilowatts from `int`, `Decimal` or text; never through a binary fraction.
fn power(name: &str, value: &Bound<'_, PyAny>) -> PyResult<Power> {
    let text = if value.is_instance_of::<PyString>() {
        value.str()?
    } else if value.is_instance_of::<PyInt>() && !value.is_instance_of::<PyBool>() {
        // Past 64 bits it is no power, and a very long one would not even print.
        value.extract::<i64>().map_err(|_| error(format!("{name}: too large for kilowatts")))?;
        value.str()?
    } else if value.is_instance(decimal(value.py())?)? {
        // `1E+999999999` is short to write and long to print.
        let digits: i64 = value.call_method0("adjusted")?.extract()?;
        if !(-30..=30).contains(&digits) {
            return Err(error(format!("{name}: too large or too fine for kilowatts")));
        }
        value.call_method1("__format__", ("f",))?.cast_into::<PyString>()?
    } else {
        let hint = if value.is_instance_of::<PyFloat>() {
            "; a float is not exact: write \"269.9\" or Decimal(\"269.9\")"
        } else {
            ""
        };
        let found = value.get_type().name()?;
        return Err(PyTypeError::new_err(format!(
            "{name}: expected kilowatts as int, str or Decimal, not {found}{hint}"
        )));
    };
    // Text that is not valid UTF-8 (lone surrogates) is no number either.
    text.to_string_lossy().parse().map_err(|e| error(format!("{name}: {e}")))
}

fn day(name: &str, value: &Bound<'_, PyAny>) -> PyResult<Date> {
    if !value.is_instance_of::<PyDate>() || value.is_instance_of::<PyDateTime>() {
        let found = value.get_type().name()?;
        return Err(PyTypeError::new_err(format!("{name}: expected datetime.date, not {found}")));
    }
    let part = |part| value.getattr(part);
    Date::new(part("year")?.extract()?, part("month")?.extract()?, part("day")?.extract()?).map_err(error)
}

fn to_decimal(py: Python<'_>, power: Power) -> PyResult<Bound<'_, PyAny>> {
    decimal(py)?.call1((power.to_string(),))
}

macro_rules! number_class {
    ($type:ident, $doc:literal, { $($more:tt)* }) => {
        #[doc = $doc]
        #[pyclass(module = "zerez", frozen, eq, ord, hash)]
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        struct $type(zerez::$type);

        #[pymethods]
        impl $type {
            #[new]
            #[pyo3(signature = (text, /))]
            fn new(text: &str) -> PyResult<Self> {
                text.parse().map(Self).map_err(error)
            }
            fn __str__(&self) -> String {
                self.0.to_string()
            }
            fn __repr__(&self) -> String {
                format!(concat!(stringify!($type), "('{}')"), self.0)
            }
            fn __getnewargs__(&self) -> (String,) {
                (self.0.to_string(),)
            }
            $($more)*
        }
    };
}
number_class!(
    CertificateNumber,
    "The number of a certificate, such as ZE-R018-RV36. Well formed, not looked up.",
    {}
);
number_class!(UnitNumber, "The number of a unit, such as ZE-R018-RV36-0001. Well formed, not looked up.", {
    /// The certificate this unit belongs to.
    #[getter]
    fn certificate(&self) -> CertificateNumber {
        CertificateNumber(self.0.certificate())
    }
    /// The last group: the unit's place in the certificate.
    #[getter]
    fn counter(&self) -> u16 {
        self.0.counter()
    }
});

/// Either number, for input that may be one or the other.
#[pyfunction]
#[pyo3(signature = (text, /))]
fn parse_number(py: Python<'_>, text: &str) -> PyResult<Py<PyAny>> {
    Ok(match text.parse().map_err(error)? {
        zerez::Number::Certificate(number) => Py::new(py, CertificateNumber(number))?.into_any(),
        zerez::Number::Unit(number) => Py::new(py, UnitNumber(number))?.into_any(),
    })
}

/// Everything behind a grid connection point, planned and already there. All power in kW, AC side.
#[pyclass(module = "zerez", frozen, eq, hash)]
#[derive(PartialEq, Eq, Hash)]
struct ConnectionPoint(zerez::ConnectionPoint);

fn plant_named(name: &str) -> PyResult<Plant> {
    match name {
        "synchronous" => Ok(Plant::Synchronous),
        "non_synchronous" => Ok(Plant::NonSynchronous),
        "storage" => Ok(Plant::Storage),
        _ => Err(error("plant: expected synchronous, non_synchronous or storage")),
    }
}

#[pymethods]
impl ConnectionPoint {
    #[new]
    #[pyo3(signature = (*, synchronous, non_synchronous, storage, feed_in, voltage))]
    fn new(
        synchronous: &Bound<'_, PyAny>,
        non_synchronous: &Bound<'_, PyAny>,
        storage: &Bound<'_, PyAny>,
        feed_in: &Bound<'_, PyAny>,
        voltage: &str,
    ) -> PyResult<Self> {
        Ok(Self(zerez::ConnectionPoint {
            synchronous: power("synchronous", synchronous)?,
            non_synchronous: power("non_synchronous", non_synchronous)?,
            storage: power("storage", storage)?,
            feed_in: power("feed_in", feed_in)?,
            voltage: self::voltage(voltage).ok_or_else(|| error("voltage: expected low, medium or high"))?,
        }))
    }
    /// All synchronous generators together.
    #[getter]
    fn synchronous<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_decimal(py, self.0.synchronous)
    }
    /// All other generation together: solar, wind, everything behind an inverter.
    #[getter]
    fn non_synchronous<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_decimal(py, self.0.non_synchronous)
    }
    /// All storage together.
    #[getter]
    fn storage<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_decimal(py, self.0.storage)
    }
    /// The maximum feed-in agreed with the grid operator.
    #[getter]
    fn feed_in<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_decimal(py, self.0.feed_in)
    }
    /// The voltage.
    #[getter]
    fn voltage(&self) -> &'static str {
        voltage_name(self.0.voltage)
    }
    /// The installed power of all plants.
    #[getter]
    fn installed<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_decimal(py, self.0.installed())
    }
    /// The type of one of the plants under RfG Article 5(2).
    #[pyo3(signature = (plant, /))]
    fn plant_type(&self, plant: &str) -> PyResult<String> {
        self.0.plant_type(plant_named(plant)?).map(|t| t.to_string()).map_err(error)
    }
    /// The proof NELEV § 2 asks for one of the plants.
    #[pyo3(signature = (plant, /))]
    fn proof(&self, plant: &str) -> PyResult<Proof> {
        self.0.proof(plant_named(plant)?).map(Proof).map_err(error)
    }
    /// What EAAV § 3 asks of every plant behind the point, also of type A; None if nothing.
    #[getter]
    fn eaav(&self) -> Option<Eaav> {
        self.0.eaav().map(Eaav)
    }
    fn __repr__(&self) -> String {
        let zerez::ConnectionPoint { synchronous, non_synchronous, storage, feed_in, voltage } = self.0;
        format!(
            "ConnectionPoint(synchronous='{synchronous}', non_synchronous='{non_synchronous}', \
             storage='{storage}', feed_in='{feed_in}', voltage='{}')",
            voltage_name(voltage)
        )
    }
    fn __getnewargs_ex__<'py>(&self, py: Python<'py>) -> PyResult<(Bound<'py, PyTuple>, Bound<'py, PyDict>)> {
        let fields = PyDict::new(py);
        fields.set_item("synchronous", self.0.synchronous.to_string())?;
        fields.set_item("non_synchronous", self.0.non_synchronous.to_string())?;
        fields.set_item("storage", self.0.storage.to_string())?;
        fields.set_item("feed_in", self.0.feed_in.to_string())?;
        fields.set_item("voltage", self.voltage())?;
        Ok((PyTuple::empty(py), fields))
    }
}

/// The proof NELEV § 2 asks for. str() is one English sentence.
#[pyclass(module = "zerez", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Proof(zerez::Proof);

#[pymethods]
impl Proof {
    /// Which of the rules applies.
    #[getter]
    fn kind(&self) -> &'static str {
        match self.0 {
            zerez::Proof::TechnicalRules => "technical_rules",
            zerez::Proof::UnitCertificates => "unit_certificates",
            zerez::Proof::UnitCertificatesAndProtectionTest => "unit_certificates_and_protection_test",
            zerez::Proof::PlantCertificate { .. } => "plant_certificate",
            zerez::Proof::PlantCertificateAndModels => "plant_certificate_and_models",
            zerez::Proof::ModelsAndTechnicalRules { .. } => "models_and_technical_rules",
            _ => "unknown",
        }
    }
    /// Paragraph and sentence of NELEV.
    #[getter]
    fn citation(&self) -> &'static str {
        self.0.citation()
    }
    /// The documents the regulation names; empty for type A.
    #[getter]
    fn documents<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(py, self.0.documents().iter().map(|d| document_name(*d)))
    }
    /// By how much a type B plant is over the limits of the simpler proof.
    #[getter]
    fn excess(&self) -> Option<Excess> {
        match self.0 {
            zerez::Proof::PlantCertificate { excess, .. } => Some(Excess(excess)),
            _ => None,
        }
    }
    /// The text that asks for less, or None: "type_b_only" (the guides of VDE FNN and BDEW),
    /// "low_voltage_rules" (VDE-AR-N 4105:2026-03) or "high_voltage" (the reasoning of the
    /// regulation). Then ask the grid operator; str(proof) says why.
    #[getter]
    fn disputed(&self) -> Option<&'static str> {
        self.0.disputed().map(dispute_name)
    }
    fn __str__(&self) -> String {
        self.0.to_string()
    }
    fn __repr__(&self) -> String {
        format!("<Proof {}: {}>", self.kind(), self.citation())
    }
}

/// What EAAV § 3 asks beyond the low-voltage rules. str() is one English sentence.
#[pyclass(module = "zerez", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Eaav(zerez::Eaav);

#[pymethods]
impl Eaav {
    /// "settings"; above 270 kW installed "settings_and_protection", or
    /// "settings_protection_and_monitoring" if the feed-in is below 54 % of the installed power.
    #[getter]
    fn kind(&self) -> &'static str {
        eaav_name(self.0)
    }
    /// The paragraphs of EAAV.
    #[getter]
    fn citation(&self) -> &'static str {
        self.0.citation()
    }
    fn __str__(&self) -> String {
        self.0.to_string()
    }
    fn __repr__(&self) -> String {
        format!("<Eaav {}: {}>", self.kind(), self.citation())
    }
}

/// By how much a type B plant is over the limits of the simpler proof, in kW.
#[pyclass(module = "zerez", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Excess(zerez::Excess);

#[pymethods]
impl Excess {
    /// Over 270 kW of feed-in.
    #[getter]
    fn feed_in<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_decimal(py, self.0.feed_in)
    }
    /// Over 270 kW installed at low voltage, 500 kW otherwise.
    #[getter]
    fn installed<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_decimal(py, self.0.installed)
    }
    fn __str__(&self) -> String {
        self.0.to_string()
    }
    fn __repr__(&self) -> String {
        format!("<Excess feed_in={} installed={}>", self.0.feed_in, self.0.installed)
    }
}

/// Reads the register's text, German or English, for the kind of document; every other text is "unknown".
#[pyfunction]
#[pyo3(signature = (text, /))]
fn kind_from_register(text: &str) -> &'static str {
    kind_name(Kind::from_register(text))
}

/// Reads the register's status text, German or English; every text it does not know is "unknown".
#[pyfunction]
#[pyo3(signature = (text, /))]
fn status_from_register(text: &str) -> &'static str {
    status_name(Status::from_register(text))
}

/// What the register shows about a certificate, as you read it.
#[pyclass(module = "zerez", frozen, eq, hash)]
#[derive(PartialEq, Eq, Hash)]
struct Certificate(zerez::Certificate);

#[pymethods]
impl Certificate {
    #[new]
    #[pyo3(signature = (*, kind, status, valid_from, valid_until))]
    fn new(
        kind: &str,
        status: &str,
        valid_from: Option<&Bound<'_, PyAny>>,
        valid_until: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        Ok(Self(zerez::Certificate {
            kind: self::kind(kind).ok_or_else(|| {
                error(
                    "kind: expected certificate, declaration, prototype or unknown; \
                     kind_from_register() reads the register's text",
                )
            })?,
            status: self::status(status).ok_or_else(|| {
                error(
                    "status: expected valid, extended, withdrawn, replaced, expired, invalid or unknown; \
                     status_from_register() reads the register's text",
                )
            })?,
            valid_from: valid_from.map(|d| day("valid_from", d)).transpose()?,
            valid_until: match valid_until {
                None => ValidUntil::Unknown,
                Some(value) if value.is_instance_of::<PyString>() => {
                    if value.extract::<&str>().ok() != Some("no_end") {
                        return Err(error("valid_until: expected a date, \"no_end\" or None"));
                    }
                    ValidUntil::NoEnd
                }
                Some(value) => ValidUntil::Day(day("valid_until", value)?),
            },
        }))
    }
    /// The kind of document.
    #[getter]
    fn kind(&self) -> &'static str {
        kind_name(self.0.kind)
    }
    /// The status.
    #[getter]
    fn status(&self) -> &'static str {
        status_name(self.0.status)
    }
    /// The first day of validity.
    #[getter]
    fn valid_from<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyDate>>> {
        self.0.valid_from.map(|d| to_date(py, d)).transpose()
    }
    /// The last day of validity, "no_end", or None if it is not known.
    #[getter]
    fn valid_until<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        Ok(match self.0.valid_until {
            ValidUntil::Day(day) => Some(to_date(py, day)?.into_any()),
            ValidUntil::NoEnd => Some(PyString::new(py, "no_end").into_any()),
            ValidUntil::Unknown => None,
        })
    }
    /// Whether the certificate can be used for this on that day.
    #[pyo3(signature = (use_, day, /))]
    fn usable_for(&self, use_: &str, day: &Bound<'_, PyAny>) -> PyResult<Usability> {
        let purpose = match use_ {
            "first_connection" => Use::FirstConnection,
            "in_operation" => Use::InOperation,
            _ => return Err(error("use: expected first_connection or in_operation")),
        };
        Ok(Usability(self.0.usable_for(purpose, self::day("day", day)?)))
    }
    fn __repr__(&self) -> String {
        let date = |d: Option<Date>| d.map_or("None".into(), |d| d.to_string());
        format!(
            "<Certificate kind={} status={} valid_from={} valid_until={}>",
            self.kind(),
            self.status(),
            date(self.0.valid_from),
            match self.0.valid_until {
                ValidUntil::Day(day) => day.to_string(),
                ValidUntil::NoEnd => "no_end".into(),
                ValidUntil::Unknown => "None".into(),
            }
        )
    }
    fn __getnewargs_ex__<'py>(&self, py: Python<'py>) -> PyResult<(Bound<'py, PyTuple>, Bound<'py, PyDict>)> {
        let fields = PyDict::new(py);
        fields.set_item("kind", self.kind())?;
        fields.set_item("status", self.status())?;
        fields.set_item("valid_from", self.valid_from(py)?)?;
        fields.set_item("valid_until", self.valid_until(py)?)?;
        Ok((PyTuple::empty(py), fields))
    }
}

fn to_date(py: Python<'_>, day: Date) -> PyResult<Bound<'_, PyDate>> {
    let part = |n: i8| u8::try_from(n).map_err(error);
    PyDate::new(py, day.year().into(), part(day.month())?, part(day.day())?)
}

/// Whether a certificate can be used, and why. str() is one English sentence.
#[pyclass(module = "zerez", frozen, eq, hash)]
#[derive(PartialEq, Eq, Hash)]
struct Usability(zerez::Usability);

#[pymethods]
impl Usability {
    /// The answer.
    #[getter]
    fn verdict(&self) -> &'static str {
        verdict_name(self.0.verdict)
    }
    /// Why.
    #[getter]
    fn reason(&self) -> &'static str {
        reason_name(self.0.reason)
    }
    /// The rule of NELEV behind the answer, if there is one.
    #[getter]
    fn citation(&self) -> Option<&'static str> {
        self.0.citation()
    }
    fn __str__(&self) -> String {
        self.0.to_string()
    }
    fn __repr__(&self) -> String {
        format!("<Usability {}: {}>", self.verdict(), self.reason())
    }
}

fn register_error(py: Python<'_>, e: &register::RegisterError) -> PyErr {
    let reason = match e {
        register::RegisterError::Refused(_) => "refused",
        register::RegisterError::Changed(_) => "changed",
        register::RegisterError::Incomplete { .. } => "incomplete",
        _ => "unavailable",
    };
    let error = RegisterError::new_err(e.to_string());
    match error.value(py).setattr("reason", reason) {
        Ok(()) => error,
        Err(other) => other,
    }
}

/// A unit in the register, with its certificate, as the register stated it at `read_at`.
#[pyclass(module = "zerez", frozen, eq)]
#[derive(Clone, PartialEq)]
struct Entry(register::Entry);

#[pymethods]
impl Entry {
    /// The number of the unit.
    #[getter]
    fn unit(&self) -> UnitNumber {
        UnitNumber(self.0.unit)
    }
    /// Kind, status and dates, ready for `usable_for`.
    #[getter]
    fn certificate(&self) -> Certificate {
        Certificate(self.0.certificate)
    }
    /// When the register was read, in UTC.
    #[getter]
    fn read_at<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        py.get_type::<PyDateTime>().call_method1("fromisoformat", (self.0.read_at.to_string(),))
    }
    /// The kind of document in the register's own words.
    #[getter]
    fn kind_text(&self) -> &str {
        &self.0.kind_text
    }
    /// The status in the register's own words.
    #[getter]
    fn status_text(&self) -> &str {
        &self.0.status_text
    }
    /// The day of issue.
    #[getter]
    fn issued<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyDate>>> {
        self.0.issued.map(|d| to_date(py, d)).transpose()
    }
    /// The number the certifier gave the document. Not a ZEREZ number.
    #[getter]
    fn document_number(&self) -> &str {
        &self.0.document_number
    }
    /// The holder of the certificate, usually the manufacturer.
    #[getter]
    fn holder(&self) -> Option<&str> {
        self.0.holder.as_deref()
    }
    /// The model.
    #[getter]
    fn model(&self) -> &str {
        &self.0.model
    }
    /// What the unit is, in the register's own words, such as INVERTER.
    #[getter]
    fn category(&self) -> &str {
        &self.0.category
    }
    /// The maximum active power in kW, if the register states one exactly.
    #[getter]
    fn max_active_power<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        self.0.max_active_power.map(|p| to_decimal(py, p)).transpose()
    }
    /// Whether the certificate is under the low-voltage rules (VDE-AR-N 4105).
    #[getter]
    fn low_voltage_rules(&self) -> bool {
        self.0.low_voltage_rules
    }
    /// The technical rules with their editions, in the register's own words.
    #[getter]
    fn technical_rules(&self) -> Option<&str> {
        self.0.technical_rules.as_deref()
    }
    fn __repr__(&self) -> String {
        format!("<Entry {}: {:?}, {:?}>", self.0.unit, self.0.model, self.0.status_text)
    }
}

/// The entries that match, and how many match in all.
#[pyclass(module = "zerez", frozen, eq)]
#[derive(PartialEq)]
struct Answer(register::Answer);

#[pymethods]
impl Answer {
    /// The entries, in the order of their numbers.
    #[getter]
    fn entries(&self) -> Vec<Entry> {
        self.0.entries.iter().cloned().map(Entry).collect()
    }
    /// How many match: more than `entries` holds if the query has a limit.
    #[getter]
    fn total(&self) -> u64 {
        self.0.total
    }
    /// The entries, if none is missing; RegisterError if the register gave fewer than match.
    fn all(&self, py: Python<'_>) -> PyResult<Vec<Entry>> {
        let entries = self.0.clone().all().map_err(|e| register_error(py, &e))?;
        Ok(entries.into_iter().map(Entry).collect())
    }
    fn __repr__(&self) -> String {
        format!("<Answer {} of {}>", self.0.entries.len(), self.0.total)
    }
}

/// The certificates that follow another one.
#[pyclass(module = "zerez", frozen, eq)]
#[derive(PartialEq)]
struct Links(register::Links);

#[pymethods]
impl Links {
    /// The certificate that replaces it. That one may be replaced again.
    #[getter]
    fn replaced_by(&self) -> Option<CertificateNumber> {
        self.0.replaced_by.map(CertificateNumber)
    }
    /// The certificate that extends it.
    #[getter]
    fn extended_by(&self) -> Option<CertificateNumber> {
        self.0.extended_by.map(CertificateNumber)
    }
    fn __repr__(&self) -> String {
        let or_none = |n: Option<zerez::CertificateNumber>| n.map_or("None".into(), |n| n.to_string());
        format!(
            "<Links replaced_by={} extended_by={}>",
            or_none(self.0.replaced_by),
            or_none(self.0.extended_by)
        )
    }
}

fn body(query: &Query) -> String {
    query.body().to_owned()
}

/// The questions for these units, 100 in each.
#[pyfunction]
#[pyo3(signature = (numbers, /))]
fn units_queries(numbers: Vec<PyRef<'_, UnitNumber>>) -> Vec<String> {
    let numbers: Vec<_> = numbers.iter().map(|number| number.0).collect();
    Query::units(&numbers).map(|query| body(&query)).collect()
}

/// The question for all units of a certificate, at most 1000.
#[pyfunction]
#[pyo3(signature = (number, /))]
fn certificate_query(number: &CertificateNumber) -> String {
    body(&Query::certificate(number.0))
}

/// The question for the first 50 entries with every word; None without a word.
#[pyfunction]
#[pyo3(signature = (words, /))]
fn search_query(words: &str) -> Option<String> {
    Query::search(words).map(|query| body(&query))
}

/// The question which certificate replaces or extends this one.
#[pyfunction]
#[pyo3(signature = (number, /))]
fn links_query(number: &CertificateNumber) -> String {
    body(&Query::links(number.0))
}

/// Reads the answer to a question for entries, received at `read_at`, an aware datetime.
#[pyfunction]
#[pyo3(signature = (body, read_at, /))]
fn read_answer(py: Python<'_>, body: &[u8], read_at: &Bound<'_, PyDateTime>) -> PyResult<Answer> {
    let read_at: String = read_at.call_method0("isoformat")?.extract()?;
    let read_at: Timestamp =
        read_at.parse().map_err(|_| error("read_at: expected a datetime with a time zone"))?;
    register::Answer::read(body, read_at).map(Answer).map_err(|e| register_error(py, &e))
}

/// Reads the answer to `links_query`.
#[pyfunction]
#[pyo3(signature = (body, /))]
fn read_links(py: Python<'_>, body: &[u8]) -> PyResult<Links> {
    register::Links::read(body).map(Links).map_err(|e| register_error(py, &e))
}

#[pymodule(gil_used = false)]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let german = PyDict::new(m.py());
    for document in [
        Document::UnitCertificates,
        Document::ProtectionTest,
        Document::PlantCertificate,
        Document::ConformityDeclaration,
        Document::SimulationModels,
    ] {
        german.set_item(document_name(document), document.german())?;
    }
    m.add("GERMAN", german)?;
    m.add("NELEV_EDITION", zerez::NELEV_EDITION)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add("ZerezError", m.py().get_type::<ZerezError>())?;
    m.add("RegisterError", m.py().get_type::<RegisterError>())?;
    m.add("ENDPOINT", register::ENDPOINT)?;
    m.add("MAX_ANSWER", register::MAX_ANSWER)?;
    m.add_class::<Entry>()?;
    m.add_class::<Answer>()?;
    m.add_class::<Links>()?;
    m.add_function(wrap_pyfunction!(units_queries, m)?)?;
    m.add_function(wrap_pyfunction!(certificate_query, m)?)?;
    m.add_function(wrap_pyfunction!(search_query, m)?)?;
    m.add_function(wrap_pyfunction!(links_query, m)?)?;
    m.add_function(wrap_pyfunction!(read_answer, m)?)?;
    m.add_function(wrap_pyfunction!(read_links, m)?)?;
    m.add_class::<CertificateNumber>()?;
    m.add_class::<UnitNumber>()?;
    m.add_class::<ConnectionPoint>()?;
    m.add_class::<Proof>()?;
    m.add_class::<Eaav>()?;
    m.add_class::<Excess>()?;
    m.add_class::<Certificate>()?;
    m.add_class::<Usability>()?;
    m.add_function(wrap_pyfunction!(parse_number, m)?)?;
    m.add_function(wrap_pyfunction!(kind_from_register, m)?)?;
    m.add_function(wrap_pyfunction!(status_from_register, m)?)
}
