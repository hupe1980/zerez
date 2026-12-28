"""What only Python has: types, conversions, protocols, and the examples of the documentation."""

import copy
import json
import pickle
import re
import shlex
from datetime import date, datetime
from decimal import Decimal
from pathlib import Path
from typing import Any

import pytest

import zerez
from zerez.__main__ import main

ROOT = Path(__file__).parents[2]


def point(**change: Any) -> zerez.ConnectionPoint:
    fields: dict[str, Any] = {
        "synchronous": 0,
        "non_synchronous": 270,
        "storage": "130",
        "feed_in": Decimal("269.9"),
        "voltage": "medium",
    }
    return zerez.ConnectionPoint(**(fields | change))


def certificate(**change: Any) -> zerez.Certificate:
    fields: dict[str, Any] = {
        "kind": "certificate",
        "status": "valid",
        "valid_from": date(2024, 1, 1),
        "valid_until": date(2026, 12, 31),
    }
    return zerez.Certificate(**(fields | change))


def test_power_is_exact() -> None:
    got = point(storage=Decimal("1.3E+2"))
    assert got == point()
    assert [got.synchronous, got.non_synchronous, got.storage, got.installed, got.feed_in] == [
        Decimal(kilowatts) for kilowatts in ("0", "270", "130", "400", "269.9")
    ]
    assert got.voltage == "medium"
    assert point(feed_in=Decimal("270.000001")).proof("non_synchronous").kind == "plant_certificate"


@pytest.mark.parametrize("value", [269.9, True, None, b"269"])
def test_other_types_are_refused(value: Any) -> None:
    with pytest.raises(TypeError, match=r"^feed_in: expected kilowatts as int, str or Decimal"):
        point(feed_in=value)


def test_a_float_gets_a_hint() -> None:
    with pytest.raises(TypeError, match=r'write "269\.9" or Decimal\("269\.9"\)'):
        point(feed_in=269.9)


@pytest.mark.parametrize(
    "value",
    [
        -1,
        "269,9",
        "\ud800",
        "0.0000001",
        Decimal("NaN"),
        Decimal("sNaN"),
        Decimal("Infinity"),
        Decimal("1E+999999"),
        Decimal("1E-999999"),
    ],
)
def test_bad_power_names_the_field(value: Any) -> None:
    with pytest.raises(zerez.ZerezError, match=r"^feed_in: "):
        point(feed_in=value)


def test_a_huge_int_is_refused() -> None:
    with pytest.raises(zerez.ZerezError, match=r"^feed_in: too large"):
        point(feed_in=10**5000)


def test_every_field_is_required() -> None:
    with pytest.raises(TypeError, match="voltage"):
        zerez.ConnectionPoint(synchronous=0, non_synchronous=1, storage=0, feed_in=1)  # type: ignore[call-arg]
    with pytest.raises(TypeError, match="valid_until"):
        zerez.Certificate(kind="certificate", status="valid", valid_from=None)  # type: ignore[call-arg]


def test_wrong_names_say_what_is_expected() -> None:
    with pytest.raises(zerez.ZerezError, match="low, medium or high"):
        point(voltage="110 kV")
    with pytest.raises(zerez.ZerezError, match="synchronous, non_synchronous or storage"):
        point().proof("solar")  # type: ignore[arg-type]
    with pytest.raises(zerez.ZerezError, match="status_from_register"):
        certificate(status="gültig")
    with pytest.raises(zerez.ZerezError, match="kind_from_register"):
        certificate(kind="Zertifikat")
    with pytest.raises(zerez.ZerezError, match="first_connection or in_operation"):
        certificate().usable_for("today", date(2026, 1, 1))  # type: ignore[arg-type]


def test_days_are_dates() -> None:
    with pytest.raises(TypeError, match=r"^day: expected datetime\.date, not datetime"):
        certificate().usable_for("first_connection", datetime(2026, 1, 1))
    with pytest.raises(TypeError, match=r"^valid_from: expected datetime\.date, not str"):
        certificate(valid_from="2024-01-01")
    assert certificate().valid_until == date(2026, 12, 31)
    assert certificate(valid_until="no_end").valid_until == "no_end"
    assert certificate(valid_until=None).valid_until is None
    with pytest.raises(zerez.ZerezError, match='a date, "no_end" or None'):
        certificate(valid_until="2026-12-31")
    assert certificate(valid_until=date.max).valid_until == date.max
    assert certificate(valid_from=date.min).valid_from == date.min


def test_values_behave_like_values() -> None:
    unit = zerez.UnitNumber("ze-r018-rv36-0001")
    assert unit.certificate == zerez.parse_number("ZE-R018-RV36")
    assert unit.counter == 1
    assert unit < zerez.UnitNumber("ZE-R018-RV36-0002")
    values = [unit, unit.certificate, point(), certificate(), certificate(valid_until="no_end")]
    for value in values:
        assert pickle.loads(pickle.dumps(value)) == copy.deepcopy(value) == value
        assert hash(copy.copy(value)) == hash(value)
        assert not hasattr(value, "__dict__")
    assert repr(unit) == "UnitNumber('ZE-R018-RV36-0001')"
    assert eval(repr(point()), {"ConnectionPoint": zerez.ConnectionPoint}) == point()
    with pytest.raises(AttributeError):
        point().voltage = "low"  # type: ignore[misc]


def test_text_and_documents() -> None:
    proof = point().proof("non_synchronous")
    assert proof.documents == ("unit_certificates", "protection_test")
    assert [zerez.GERMAN[document] for document in proof.documents] == [
        "Einheiten- und Komponentenzertifikate",
        "Prüfprotokoll für den Entkupplungsschutz",
    ]
    assert str(proof).endswith("(NELEV § 2(4) s. 2)")
    assert str(certificate().usable_for("first_connection", date(2026, 1, 1))) == (
        "usable: the certificate is valid"
    )
    assert "16 May 2024" in zerez.NELEV_EDITION


def test_command(capsys: pytest.CaptureFixture[str]) -> None:
    def run(*arguments: str) -> str:
        main(arguments)
        return capsys.readouterr().out

    five = ["--synchronous=0", "--non-synchronous=270", "--storage=130", "--feed-in=270"]
    text = run("proof", *five, "--voltage=medium")
    assert "400 kW" in text and "Prüfprotokoll" in text and "storage, type A" in text
    answer = json.loads(run("proof", *five, "--voltage=low", "--json"))
    assert answer["installed"] == "400"
    assert answer["plants"]["non_synchronous"]["proof"] == "plant_certificate"
    assert answer["plants"]["non_synchronous"]["disputed"] == "low_voltage_rules"
    assert answer["eaav"] is None
    assert "synchronous" not in answer["plants"]

    tiny = ["--synchronous=0.5", "--non-synchronous=400", "--storage=0", "--feed-in=270"]
    text = run("proof", *tiny, "--voltage=medium")
    assert "below 0.8 kW" in text and "non_synchronous, type B" in text
    plants = json.loads(run("proof", *tiny, "--voltage=medium", "--json"))["plants"]
    assert plants["synchronous"]["type"] is None
    assert plants["non_synchronous"]["type"] == "B"

    assert run("number", "ze-r018-rv36-0001").startswith("ZE-R018-RV36-0001: well formed")
    assert json.loads(run("number", "ze-r018-rv36", "--json")) == {
        "number": "ZE-R018-RV36",
        "certificate": "ZE-R018-RV36",
        "counter": None,
    }

    entry = ["use", "--kind=Zertifikat", "--status=abgelaufen", "--valid-from=2021-03-01"]
    text = run(*entry, "--valid-until=no_end", "--day=2026-12-28")
    assert text.splitlines() == [
        "first connection: not usable: the register marks the certificate expired; "
        "look for a newer one of the same unit",
        "in operation: usable: the register marks the certificate expired; "
        "look for a newer one of the same unit",
    ]
    answer = json.loads(run(*entry, "--valid-until=unknown", "--day=2026-12-28", "--json"))
    assert answer["in_operation"]["verdict"] == "usable"


NOTHING = ("--synchronous=0", "--non-synchronous=0", "--feed-in=0", "--voltage=low")


@pytest.mark.parametrize(
    ("arguments", "message"),
    [
        (["number", "ZE-R018"], "too short"),
        (["proof", "--storage=1"], "--synchronous"),
        (["use", "--day=28.12.2026"], "2026-12-28"),
        (
            ["proof", *(f"--{n}=0" for n in ("synchronous", "non-synchronous", "storage"))],
            "--feed-in",
        ),
        (["proof", *NOTHING, "--storage=0"], "no plant"),
        (["proof", *NOTHING, "--storage=0.5"], "below 0.8 kW"),
    ],
)
def test_command_explains_bad_input(
    arguments: list[str], message: str, capsys: pytest.CaptureFixture[str]
) -> None:
    with pytest.raises(SystemExit) as error:
        main(arguments)
    assert error.value.code == 2
    assert message in capsys.readouterr().err


@pytest.mark.parametrize(
    "path",
    [
        "README.md",
        "python/README.md",
        *sorted(str(p.relative_to(ROOT)) for p in ROOT.glob("site/**/*.md")),
    ],
)
@pytest.mark.usefixtures("local")
def test_documentation(path: str, capsys: pytest.CaptureFixture[str]) -> None:
    """Every Python example runs, and prints what the comment after each `print` says."""
    text = (ROOT / path).read_text(encoding="utf-8")
    for block in re.findall(r"```python\n(.*?)```", text, re.DOTALL):
        exec(compile(block, path, "exec"), {})
        expected = re.findall(r"^print\(.*\)(?:  |\n)# (.*)$", block, re.MULTILINE)
        assert len(expected) == len(re.findall(r"^print\(", block, re.MULTILINE)), path
        assert capsys.readouterr().out.splitlines() == expected


@pytest.mark.parametrize(
    "path",
    [
        "README.md",
        "python/README.md",
        "site/includes/snippet-console.md",
        "site/content/docs/getting-started.md",
        "site/content/docs/command.md",
        "site/content/docs/register.md",
    ],
)
@pytest.mark.usefixtures("local")
def test_console_examples(path: str, capsys: pytest.CaptureFixture[str]) -> None:
    """Every command in the documentation runs, and prints what the lines below it say."""
    text = (ROOT / path).read_text(encoding="utf-8")
    blocks = re.findall(r"```console\n(.*?)```", text, re.DOTALL)
    assert blocks
    for block in blocks:
        for example in block.split("$ uvx zerez ")[1:]:
            command, _, expected = example.partition("\n")
            main(shlex.split(command))
            printed = capsys.readouterr().out
            assert not expected.strip() or printed.strip() == expected.strip()
