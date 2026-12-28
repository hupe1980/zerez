"""Which proof a German generating plant needs under NELEV, checked ZEREZ numbers, and what
a certificate's status means: cited by paragraph. This module is
offline; `zerez.register` asks the register."""

from ._native import (
    GERMAN,
    NELEV_EDITION,
    Answer,
    Certificate,
    CertificateNumber,
    ConnectionPoint,
    Eaav,
    Entry,
    Excess,
    Links,
    Proof,
    RegisterError,
    UnitNumber,
    Usability,
    ZerezError,
    __version__,
    kind_from_register,
    parse_number,
    status_from_register,
)

__all__ = [
    "GERMAN",
    "NELEV_EDITION",
    "Answer",
    "Certificate",
    "CertificateNumber",
    "ConnectionPoint",
    "Eaav",
    "Entry",
    "Excess",
    "Links",
    "Proof",
    "RegisterError",
    "UnitNumber",
    "Usability",
    "ZerezError",
    "__version__",
    "kind_from_register",
    "parse_number",
    "status_from_register",
]
