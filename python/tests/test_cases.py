"""The case files of the Rust tests, run through the Python package."""

import csv
from datetime import UTC, date, datetime
from pathlib import Path
from typing import Any

import pytest

import zerez
from zerez.register import read_answer

CASES = Path(__file__).parents[2] / "tests" / "cases"


def rows(name: str) -> list[Any]:
    with (CASES / f"{name}.tsv").open(encoding="utf-8", newline="") as file:
        table = list(csv.DictReader(file, delimiter="\t", quoting=csv.QUOTE_NONE))
    assert len(table) > 8
    return table


@pytest.mark.parametrize("row", rows("numbers"))
def test_numbers(row: dict[str, str]) -> None:
    parse = {
        "certificate": zerez.CertificateNumber,
        "unit": zerez.UnitNumber,
        "either": zerez.parse_number,
    }[row["type"]]
    try:
        got = ("ok", str(parse(row["input"][1:-1])))
    except zerez.ZerezError as error:
        got = ("error", str(error))
    assert got == (row["result"], row["text"])


@pytest.mark.parametrize("row", rows("proofs"))
def test_proofs(row: Any) -> None:
    names = ("synchronous", "non_synchronous", "storage", "feed_in", "voltage")
    point = zerez.ConnectionPoint(**{name: row[name] for name in names})
    if row["type"] == "error":
        with pytest.raises(zerez.ZerezError) as error:
            point.proof(row["plant"])
        assert str(error.value) == row["proof"]
        return
    proof = point.proof(row["plant"])
    assert (point.plant_type(row["plant"]), proof.kind, proof.citation) == (
        row["type"],
        row["proof"],
        row["citation"],
    )
    excess = proof.excess
    assert (f"{excess.feed_in:f}" if excess else "-") == row["excess_feed_in"]
    assert (f"{excess.installed:f}" if excess else "-") == row["excess_installed"]
    assert (proof.disputed or "-") == row["disputed"]


@pytest.mark.parametrize("row", rows("eaav"))
def test_eaav(row: Any) -> None:
    names = ("synchronous", "non_synchronous", "storage", "feed_in", "voltage")
    got = zerez.ConnectionPoint(**{name: row[name] for name in names}).eaav
    assert (got.kind if got else "-", got.citation if got else "-") == (
        row["eaav"],
        row["citation"],
    )


@pytest.mark.parametrize("row", rows("kinds"))
def test_kinds(row: dict[str, str]) -> None:
    assert zerez.kind_from_register(row["text"][1:-1]) == row["kind"]


@pytest.mark.parametrize("row", rows("uses"))
def test_uses(row: Any) -> None:
    def day(text: str) -> date | None:
        return None if text == "-" else date.fromisoformat(text)

    certificate = zerez.Certificate(
        kind=row["kind"],
        status=zerez.status_from_register(row["status"][1:-1]),
        valid_from=day(row["valid_from"]),
        valid_until="no_end" if row["valid_until"] == "no_end" else day(row["valid_until"]),
    )
    got = certificate.usable_for(row["use"], date.fromisoformat(row["day"]))
    assert (got.verdict, got.reason, got.citation or "-") == (
        row["verdict"],
        row["reason"],
        row["citation"],
    )


def test_register() -> None:
    body = (CASES.parent / "register" / "units.json").read_bytes()
    read_at = datetime(2026, 12, 28, 10, 30, tzinfo=UTC)
    answer = read_answer(body, read_at)
    table = rows("register")
    assert answer.total == len(answer.entries) == len(table)
    for entry, row in zip(answer.entries, table, strict=True):
        certificate = entry.certificate
        got = {
            "unit": entry.unit,
            "kind": certificate.kind,
            "status": certificate.status,
            "valid_from": certificate.valid_from or "-",
            "valid_until": certificate.valid_until or "-",
            "issued": entry.issued or "-",
            "kilowatts": "-" if entry.max_active_power is None else entry.max_active_power,
            "low_voltage": str(entry.low_voltage_rules).lower(),
            "first_connection": certificate.usable_for("first_connection", read_at.date()).verdict,
            "in_operation": certificate.usable_for("in_operation", read_at.date()).verdict,
        }
        assert {name: str(value) for name, value in got.items()} == row
        assert entry.read_at == read_at
