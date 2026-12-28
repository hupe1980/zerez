use core::fmt;

use crate::Power;

/// The text of NELEV that the answers follow.
pub const NELEV_EDITION: &str =
    "NELEV as amended by Article 1 of the regulation of 16 May 2024 (BGBl. 2024 I Nr. 158)";

/// The voltage at the grid connection point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Voltage {
    /// Low voltage: up to 1 kV.
    Low,
    /// Above low voltage and below 110 kV.
    Medium,
    /// 110 kV and above.
    High,
}

/// The type of a generating plant under Article 5(2) of Regulation (EU) 2016/631 (RfG), with
/// the German limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PlantType {
    /// From 0.8 kW.
    A,
    /// From 135 kW.
    B,
    /// From 36 MW.
    C,
    /// From 45 MW, or any power at 110 kV and above.
    D,
}

impl fmt::Display for PlantType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
        })
    }
}

/// One of the plants behind a connection point.
///
/// The technical rules add up each of these on its own, and the sum decides the plant type. So
/// more solar modules with their inverter are not a new plant: they enlarge the one that is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Plant {
    /// Synchronous generators directly on the grid, as in many combined heat and power, biogas and
    /// hydro plants.
    Synchronous,
    /// All other generation: solar, wind, everything behind an inverter.
    NonSynchronous,
    /// Storage.
    Storage,
}

/// Everything behind a grid connection point.
///
/// All power is active power on the AC side, not module power (kWp). Count what is planned **and
/// what is already there**. Every field changes the answer, so none has a default: write
/// [`Power::ZERO`] for what there is not.
///
/// ```
/// use zerez::{ConnectionPoint, Plant, Power, Proof, Voltage};
///
/// let point = ConnectionPoint {
///     synchronous: Power::ZERO,
///     non_synchronous: Power::from_kilowatts(270),
///     storage: Power::from_kilowatts(130),
///     feed_in: Power::from_kilowatts(270),
///     voltage: Voltage::Medium,
/// };
/// let solar = point.proof(Plant::NonSynchronous)?;
/// assert_eq!(solar, Proof::UnitCertificatesAndProtectionTest);
/// assert_eq!(solar.citation(), "NELEV § 2(4) s. 2");
///
/// assert_eq!(point.proof(Plant::Storage)?, Proof::TechnicalRules); // below 135 kW: type A
/// # Ok::<(), zerez::PlantError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConnectionPoint {
    /// All synchronous generators together.
    pub synchronous: Power,
    /// All other generation together: solar, wind, everything behind an inverter.
    pub non_synchronous: Power,
    /// All storage together.
    pub storage: Power,
    /// The maximum feed-in agreed with the grid operator.
    pub feed_in: Power,
    /// The voltage.
    pub voltage: Voltage,
}

const TYPE_B: Power = Power::from_kilowatts(135);
const SIMPLE_LIMIT: Power = Power::from_kilowatts(270);
const PROTECTION_TEST_LIMIT: Power = Power::from_kilowatts(500);

impl ConnectionPoint {
    /// The installed power of one of the plants.
    #[must_use]
    pub const fn capacity(self, plant: Plant) -> Power {
        match plant {
            Plant::Synchronous => self.synchronous,
            Plant::NonSynchronous => self.non_synchronous,
            Plant::Storage => self.storage,
        }
    }

    /// The installed power of all plants.
    #[must_use]
    pub const fn installed(self) -> Power {
        self.synchronous.plus(self.non_synchronous).plus(self.storage)
    }

    /// The type of one of the plants, from its capacity and the voltage.
    ///
    /// # Errors
    ///
    /// If there is no such plant, or it is too small to have a type.
    pub fn plant_type(self, plant: Plant) -> Result<PlantType, PlantError> {
        let capacity = self.capacity(plant);
        if capacity == Power::ZERO {
            Err(PlantError::NotThere { plant })
        } else if self.voltage == Voltage::High || capacity >= Power::from_kilowatts(45_000) {
            Ok(PlantType::D)
        } else if capacity >= Power::from_kilowatts(36_000) {
            Ok(PlantType::C)
        } else if capacity >= TYPE_B {
            Ok(PlantType::B)
        } else if capacity >= Power::from_watts(800) {
            Ok(PlantType::A)
        } else {
            Err(PlantError::TooSmall { plant, capacity })
        }
    }

    /// The proof NELEV § 2 asks for one of the plants.
    ///
    /// # Errors
    ///
    /// As for [`plant_type`](Self::plant_type).
    pub fn proof(self, plant: Plant) -> Result<Proof, PlantError> {
        Ok(match self.plant_type(plant)? {
            PlantType::A => Proof::TechnicalRules,
            PlantType::B => self.type_b(),
            PlantType::C => Proof::PlantCertificateAndModels,
            PlantType::D => Proof::ModelsAndTechnicalRules {
                disputed: (self.capacity(plant) >= TYPE_B && self.is_small()).then_some(Dispute::HighVoltage),
            },
        })
    }

    /// What EAAV § 3 asks of **every** plant behind the point, also of one of type A: NELEV § 2(1)
    /// wants it proven. `None` where § 3 asks for nothing: at low voltage, below 135 kW or above
    /// 500 kW installed, or above 270 kW of feed-in.
    ///
    /// ```
    /// use zerez::{ConnectionPoint, Eaav, Power, Voltage};
    ///
    /// let point = ConnectionPoint {
    ///     synchronous: Power::ZERO,
    ///     non_synchronous: Power::from_kilowatts(270),
    ///     storage: Power::from_kilowatts(130),
    ///     feed_in: Power::from_kilowatts(270),
    ///     voltage: Voltage::Medium,
    /// };
    /// assert_eq!(point.eaav(), Some(Eaav::SettingsAndProtection));
    /// ```
    #[must_use]
    pub fn eaav(self) -> Option<Eaav> {
        let installed = self.installed();
        if self.voltage == Voltage::Low || installed < TYPE_B || !self.is_small() {
            None
        } else if installed <= SIMPLE_LIMIT {
            Some(Eaav::Settings)
        } else if self.feed_in.milliwatts() * 100 < installed.milliwatts() * 54 {
            // Both are small here, so neither product overflows.
            Some(Eaav::SettingsProtectionAndMonitoring)
        } else {
            Some(Eaav::SettingsAndProtection)
        }
    }

    /// Within 270 kW of feed-in and 500 kW installed.
    fn is_small(self) -> bool {
        self.feed_in <= SIMPLE_LIMIT && self.installed() <= PROTECTION_TEST_LIMIT
    }

    fn type_b(self) -> Proof {
        let limit = if self.voltage == Voltage::Low { SIMPLE_LIMIT } else { PROTECTION_TEST_LIMIT };
        let installed = self.installed();
        if self.feed_in > SIMPLE_LIMIT || installed > limit {
            let from_type_b = |power: Power| if power >= TYPE_B { power } else { Power::ZERO };
            let by_guides = from_type_b(self.synchronous)
                .plus(from_type_b(self.non_synchronous))
                .plus(from_type_b(self.storage));
            Proof::PlantCertificate {
                excess: Excess { feed_in: self.feed_in.over(SIMPLE_LIMIT), installed: installed.over(limit) },
                disputed: if self.voltage == Voltage::Low && self.is_small() {
                    Some(Dispute::LowVoltageRules)
                } else if self.feed_in <= SIMPLE_LIMIT && by_guides <= limit {
                    Some(Dispute::TypeBOnly)
                } else {
                    None
                },
            }
        } else if installed > SIMPLE_LIMIT {
            Proof::UnitCertificatesAndProtectionTest
        } else {
            Proof::UnitCertificates
        }
    }
}

/// The proof NELEV § 2 asks for. [`Display`](fmt::Display) is one English sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Proof {
    /// Type A: § 2(2) to (2b) do not apply. The technical rules say what to hand in, and
    /// [`ConnectionPoint::eaav`] what applies beside them.
    TechnicalRules,
    /// Type B, § 2(4) sentence 1: certificates for units and components are enough, if they were
    /// issued under the low-voltage rules. Without them it is the plant certificate.
    UnitCertificates,
    /// Type B, § 2(4) sentence 2: the same, and a test record of the decoupling protection.
    UnitCertificatesAndProtectionTest,
    /// Type B above the limits of § 2(4).
    PlantCertificate {
        /// By how much the connection point is over them.
        excess: Excess,
        /// The text that asks for no plant certificate here, if there is one.
        disputed: Option<Dispute>,
    },
    /// Type C: a plant certificate and checked simulation models.
    PlantCertificateAndModels,
    /// Type D: checked simulation models. § 2(2) to (2b) do not name its other documents; the
    /// technical rules do.
    ModelsAndTechnicalRules {
        /// The text that allows the simpler proof here, if there is one.
        disputed: Option<Dispute>,
    },
}

impl Proof {
    /// Paragraph and sentence, in the edition [`NELEV_EDITION`].
    #[must_use]
    pub const fn citation(self) -> &'static str {
        match self {
            Self::TechnicalRules => "NELEV § 2(1)",
            Self::UnitCertificates => "NELEV § 2(4) s. 1",
            Self::UnitCertificatesAndProtectionTest => "NELEV § 2(4) s. 2",
            Self::PlantCertificate { .. } => "NELEV § 2(2), (2a)",
            Self::PlantCertificateAndModels => "NELEV § 2(2), (2a), (3)",
            Self::ModelsAndTechnicalRules { .. } => "NELEV § 2(1), (3)",
        }
    }

    /// The text that asks for less than this answer, if there is one. Then ask the grid operator.
    #[must_use]
    pub const fn disputed(self) -> Option<Dispute> {
        match self {
            Self::PlantCertificate { disputed, .. } | Self::ModelsAndTechnicalRules { disputed } => disputed,
            _ => None,
        }
    }

    /// The documents the regulation names. Empty for type A, where it names none.
    #[must_use]
    pub const fn documents(self) -> &'static [Document] {
        use Document::{
            ConformityDeclaration, PlantCertificate, ProtectionTest, SimulationModels, UnitCertificates,
        };
        match self {
            Self::TechnicalRules => &[],
            Self::UnitCertificates => &[UnitCertificates],
            Self::UnitCertificatesAndProtectionTest => &[UnitCertificates, ProtectionTest],
            Self::PlantCertificate { .. } => &[PlantCertificate, ConformityDeclaration],
            Self::PlantCertificateAndModels => &[PlantCertificate, ConformityDeclaration, SimulationModels],
            Self::ModelsAndTechnicalRules { .. } => &[SimulationModels],
        }
    }
}

impl fmt::Display for Proof {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const CONDITION: &str = "all issued under the low-voltage rules; without them, a plant certificate and a declaration of conformity";
        match self {
            Self::TechnicalRules => f.write_str("what the technical rules ask for")?,
            Self::UnitCertificates => {
                write!(f, "valid unit and component certificates, {CONDITION}")?;
            }
            Self::UnitCertificatesAndProtectionTest => write!(
                f,
                "a test record of the decoupling protection and valid unit and component certificates, {CONDITION}"
            )?,
            Self::PlantCertificate { excess, .. } => {
                write!(f, "a plant certificate and a declaration of conformity, because {excess}")?;
            }
            Self::PlantCertificateAndModels => {
                f.write_str(
                    "a plant certificate, a declaration of conformity and checked simulation models",
                )?;
            }
            Self::ModelsAndTechnicalRules { .. } => {
                f.write_str("checked simulation models and what the technical rules ask for")?;
            }
        }
        if let Some(dispute) = self.disputed() {
            write!(f, "; ask the grid operator, because {dispute}")?;
        }
        write!(f, " ({})", self.citation())
    }
}

/// A text that asks for less than the regulation does, as this crate reads it.
/// [`Display`](fmt::Display) says which and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Dispute {
    /// The guides of VDE FNN and BDEW add up only plants of type B for the limit of installed
    /// power. The reasoning of the regulation (BR-Drs. 456/23, p. 8 and 10) means all of it.
    TypeBOnly,
    /// At low voltage, NELEV § 2(4) ends at 270 kW installed. VDE-AR-N 4105:2026-03 asks for a
    /// plant certificate only above 500 kW.
    LowVoltageRules,
    /// From 110 kV every plant is type D, and § 2(4) is for type B. The reasoning (p. 8) and the
    /// guides speak of every voltage level.
    HighVoltage,
}

impl fmt::Display for Dispute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Self::TypeBOnly => {
                "the guides of VDE FNN and BDEW count only plants from 135 kW and require none"
            }
            Self::LowVoltageRules => "VDE-AR-N 4105:2026-03 requires one at low voltage only above 500 kW",
            Self::HighVoltage => {
                "the reasoning of the regulation allows the simpler proof up to 500 kW at every voltage"
            }
        })
    }
}

/// What the regulation on technical requirements, EAAV of 16 May 2024 (BGBl. 2024 I Nr. 159),
/// asks beyond the low-voltage rules. [`Display`](fmt::Display) is one English sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Eaav {
    /// From 135 kW installed: the frequency settings of the medium-voltage rules, and no detection
    /// of an island grid.
    Settings,
    /// Above 270 kW installed: the same, and a decoupling protection for the whole point.
    SettingsAndProtection,
    /// The same, and the agreed feed-in is below 54 % of the installed power: its monitoring
    /// follows the medium-voltage rules (§ 3(2) s. 1 no. 2).
    SettingsProtectionAndMonitoring,
}

impl Eaav {
    /// The paragraphs.
    #[must_use]
    pub const fn citation(self) -> &'static str {
        match self {
            Self::Settings => "EAAV § 3(1)",
            Self::SettingsAndProtection | Self::SettingsProtectionAndMonitoring => "EAAV § 3(1), (2)",
        }
    }
}

impl fmt::Display for Eaav {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the low-voltage rules with the frequency settings of the medium-voltage rules, island detection off")?;
        f.write_str(match self {
            Self::Settings => "",
            Self::SettingsAndProtection => ", and a decoupling protection for the whole connection point",
            Self::SettingsProtectionAndMonitoring => {
                ", a decoupling protection for the whole connection point, and monitoring of the feed-in under \
                 the medium-voltage rules, because it is below 54 % of the installed power"
            }
        })?;
        write!(f, " ({})", self.citation())
    }
}

/// By how much a connection point is over the limits of the simpler proof of § 2(4). Zero where it
/// is inside.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Excess {
    /// Over 270 kW of feed-in.
    pub feed_in: Power,
    /// Over 270 kW installed at low voltage, 500 kW otherwise.
    pub installed: Power,
}

impl fmt::Display for Excess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (feed_in, installed) = (self.feed_in, self.installed);
        match (feed_in > Power::ZERO, installed > Power::ZERO) {
            (true, true) => write!(
                f,
                "feed-in is {feed_in} kW and installed power {installed} kW over the limit of the simpler proof"
            ),
            (true, false) => write!(f, "feed-in is {feed_in} kW over the limit of the simpler proof"),
            (false, true) => {
                write!(f, "installed power is {installed} kW over the limit of the simpler proof")
            }
            (false, false) => f.write_str("nothing is over the limit of the simpler proof"),
        }
    }
}

/// A document NELEV § 2 names. [`Display`](fmt::Display) is the English name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Document {
    /// Certificates of the units and components (Einheiten- und Komponentenzertifikate).
    UnitCertificates,
    /// Test record of the decoupling protection (Prüfprotokoll für den Entkupplungsschutz).
    ProtectionTest,
    /// Plant certificate (Anlagenzertifikat).
    PlantCertificate,
    /// Declaration of conformity (Konformitätserklärung).
    ConformityDeclaration,
    /// Checked simulation models (überprüfte Simulationsmodelle).
    SimulationModels,
}

impl Document {
    /// The German name.
    #[must_use]
    pub const fn german(self) -> &'static str {
        match self {
            Self::UnitCertificates => "Einheiten- und Komponentenzertifikate",
            Self::ProtectionTest => "Prüfprotokoll für den Entkupplungsschutz",
            Self::PlantCertificate => "Anlagenzertifikat",
            Self::ConformityDeclaration => "Konformitätserklärung",
            Self::SimulationModels => "Überprüfte Simulationsmodelle",
        }
    }
}

impl fmt::Display for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Self::UnitCertificates => "unit and component certificates",
            Self::ProtectionTest => "test record of the decoupling protection",
            Self::PlantCertificate => "plant certificate",
            Self::ConformityDeclaration => "declaration of conformity",
            Self::SimulationModels => "checked simulation models",
        })
    }
}

/// Why a plant cannot be judged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PlantError {
    /// The power given for this plant is zero.
    NotThere {
        /// The plant asked for.
        plant: Plant,
    },
    /// Below 0.8 kW and below 110 kV: Regulation (EU) 2016/631 gives it no type.
    TooSmall {
        /// The plant asked for.
        plant: Plant,
        /// The capacity given.
        capacity: Power,
    },
}

impl fmt::Display for PlantError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Self::NotThere { plant } | Self::TooSmall { plant, .. }) = self;
        f.write_str(match plant {
            Plant::Synchronous => "synchronous",
            Plant::NonSynchronous => "non_synchronous",
            Plant::Storage => "storage",
        })?;
        match self {
            Self::NotThere { .. } => {
                f.write_str(" is 0 kW: there is no such plant behind the connection point")
            }
            Self::TooSmall { capacity, .. } => {
                write!(f, " is {capacity} kW: a plant below 0.8 kW has no type under RfG Article 5(2)")
            }
        }
    }
}

impl core::error::Error for PlantError {}
