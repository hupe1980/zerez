"""The command `zerez`: the same answers without writing code."""

from __future__ import annotations

import argparse
import csv
import json
import sys
from collections.abc import Iterable, Sequence
from datetime import date
from io import TextIOWrapper
from typing import IO, TYPE_CHECKING, Any, Final, Literal

from . import (
    GERMAN,
    NELEV_EDITION,
    Certificate,
    CertificateNumber,
    ConnectionPoint,
    Entry,
    RegisterError,
    UnitNumber,
    ZerezError,
    __version__,
    kind_from_register,
    parse_number,
    status_from_register,
)

if TYPE_CHECKING:
    from .register import Register

_PLANTS: Final = ("synchronous", "non_synchronous", "storage")
_USES: Final = ("first_connection", "in_operation")
_COLUMNS: Final = (
    "asked",
    "number",
    "registered",
    "model",
    "holder",
    "category",
    "max_active_power",
    "kind",
    "status",
    "valid_from",
    "valid_until",
    "low_voltage_rules",
    "technical_rules",
    "first_connection",
    "first_connection_reason",
    "in_operation",
    "in_operation_reason",
    "replaced_by",
    "document_number",
    "read_at",
    "error",
)


def _day(text: str) -> date:
    if text == "today":
        return date.today()
    try:
        return date.fromisoformat(text)
    except ValueError:
        raise argparse.ArgumentTypeError("expected a date such as 2026-12-28, or today") from None


def _from(text: str) -> date | None:
    return None if text == "unknown" else _day(text)


def _until(text: str) -> date | Literal["no_end"] | None:
    return "no_end" if text == "no_end" else _from(text)


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="zerez",
        description="NELEV proofs, ZEREZ numbers, certificate statuses. Not legal advice. "
        "Only lookup and search use the network.",
    )
    parser.add_argument("--version", action="version", version=f"zerez {__version__}")
    commands = parser.add_subparsers(dest="command", required=True)

    proof = commands.add_parser(
        "proof",
        help="which proof each plant behind a connection point needs",
        description="All power in kW, AC side, planned and already there. 0 for what there is not.",
    )
    proof.add_argument("--synchronous", required=True, metavar="KW", help="synchronous generators")
    proof.add_argument(
        "--non-synchronous", required=True, metavar="KW", help="solar, wind, all other generation"
    )
    proof.add_argument("--storage", required=True, metavar="KW", help="storage")
    proof.add_argument("--feed-in", required=True, metavar="KW", help="agreed maximum feed-in")
    proof.add_argument(
        "--voltage",
        required=True,
        choices=("low", "medium", "high"),
        help="high is 110 kV and above",
    )

    number = commands.add_parser("number", help="check the form of a ZEREZ number")
    number.add_argument("number")

    use = commands.add_parser(
        "use", help="what a certificate can be used for, from its register entry"
    )
    use.add_argument("--kind", required=True, help="as the register says it, such as Zertifikat")
    use.add_argument("--status", required=True, help="as the register says it, such as abgelaufen")
    use.add_argument("--valid-from", required=True, type=_from, metavar="DAY|unknown")
    use.add_argument("--valid-until", required=True, type=_until, metavar="DAY|no_end|unknown")
    use.add_argument("--day", required=True, type=_day, help="the day to judge for")

    lookup = commands.add_parser(
        "lookup",
        help="ask the register for numbers (network)",
        description="Exit code 1: a number is not registered; 2: one is not well formed; "
        "3: no answer from the register.",
    )
    lookup.add_argument("numbers", nargs="+", metavar="NUMBER", help="or - for one on each line")
    lookup.add_argument(
        "--day", type=_day, help="say what each can be used for on this day, or today"
    )

    search = commands.add_parser("search", help="search the register by words (network)")
    search.add_argument("words", nargs="+", metavar="WORD", help="in the model, holder or a number")
    search.add_argument(
        "--day", type=_day, help="say what each can be used for on this day, or today"
    )

    for command in (proof, number, use, lookup, search):
        command.add_argument("--json", action="store_true", help="print JSON")
    for command in (lookup, search):
        command.add_argument(
            "--csv", metavar="FILE", help="also write a CSV file that a German Excel opens"
        )
    return parser


def _proof(arguments: argparse.Namespace) -> tuple[dict[str, Any], list[str]]:
    point = ConnectionPoint(
        synchronous=arguments.synchronous,
        non_synchronous=arguments.non_synchronous,
        storage=arguments.storage,
        feed_in=arguments.feed_in,
        voltage=arguments.voltage,
    )
    if not point.installed:
        raise ZerezError("no plant: at least one power must be above 0")
    untyped: ZerezError | None = None
    plants: dict[str, Any] = {}
    lines = [f"{point.installed:f} kW installed behind the connection point"]
    eaav = point.eaav
    if eaav:
        lines.append(f"for every plant: {eaav}")
    for plant in _PLANTS:
        if not getattr(point, plant):
            continue
        try:
            plant_type, proof = point.plant_type(plant), point.proof(plant)
        except ZerezError as error:
            untyped = error
            plants[plant] = {"type": None, "error": str(error)}
            lines += ["", str(error)]
            continue
        excess = proof.excess
        plants[plant] = {
            "type": plant_type,
            "proof": proof.kind,
            "documents": proof.documents,
            "citation": proof.citation,
            "excess": excess
            and {"feed_in": f"{excess.feed_in:f}", "installed": f"{excess.installed:f}"},
            "disputed": proof.disputed,
        }
        lines += ["", f"{plant}, type {plant_type}: {proof}"]
        lines += [f"  - {GERMAN[document]}" for document in proof.documents]
    if untyped and all(plant["type"] is None for plant in plants.values()):
        raise untyped
    answer = {
        "installed": f"{point.installed:f}",
        "eaav": eaav and {"kind": eaav.kind, "citation": eaav.citation},
        "plants": plants,
        "edition": NELEV_EDITION,
    }
    return answer, lines


def _number(arguments: argparse.Namespace) -> tuple[dict[str, Any], list[str]]:
    number = parse_number(arguments.number)
    unit = number if isinstance(number, UnitNumber) else None
    answer = {
        "number": str(number),
        "certificate": str(unit.certificate if unit else number),
        "counter": unit and unit.counter,
    }
    return answer, [f"{number}: well formed; only the register knows whether it exists"]


def _judge(certificate: Certificate, day: date) -> tuple[dict[str, Any], list[str]]:
    answer = {}
    lines = []
    for use in _USES:
        got = certificate.usable_for(use, day)
        answer[use] = {"verdict": got.verdict, "reason": got.reason, "citation": got.citation}
        lines.append(f"{use.replace('_', ' ')}: {got}")
    return answer, lines


def _use(arguments: argparse.Namespace) -> tuple[dict[str, Any], list[str]]:
    certificate = Certificate(
        kind=kind_from_register(arguments.kind),
        status=status_from_register(arguments.status),
        valid_from=arguments.valid_from,
        valid_until=arguments.valid_until,
    )
    return _judge(certificate, arguments.day)


def _entry(entry: Entry, day: date | None) -> tuple[dict[str, Any], list[str]]:
    certificate, power = entry.certificate, entry.max_active_power
    first, last = certificate.valid_from, certificate.valid_until
    answer: dict[str, Any] = {
        "number": str(entry.unit),
        "registered": True,
        "model": entry.model,
        "holder": entry.holder,
        "category": entry.category,
        "max_active_power": None if power is None else f"{power:f}",
        "kind": certificate.kind,
        "kind_text": entry.kind_text,
        "status": certificate.status,
        "status_text": entry.status_text,
        "issued": entry.issued and str(entry.issued),
        "valid_from": first and str(first),
        "valid_until": last and str(last),
        "document_number": entry.document_number,
        "low_voltage_rules": entry.low_voltage_rules,
        "technical_rules": entry.technical_rules,
        "read_at": entry.read_at.isoformat(),
    }
    about = [entry.model, entry.holder, None if power is None else f"{power:f} kW"]
    until = "no last day" if last == "no_end" else f"until {last or 'unknown'}"
    lines = [
        f"{entry.unit}: {', '.join(filter(None, about))}",
        f"  {entry.kind_text}, {entry.status_text}, from {first or 'unknown'}, {until}",
        f"  {entry.technical_rules or 'no technical rules named'}",
    ]
    if day:
        judged, said = _judge(certificate, day)
        answer.update(judged)
        lines += [f"  {line}" for line in said]
    return answer, lines


def _lookup(arguments: argparse.Namespace, register: Register) -> tuple[list[Any], list[str]]:
    texts: list[str] = []
    for text in arguments.numbers:
        texts += sys.stdin if text == "-" else [text]
    # Windows tools put U+FEFF before the first line.
    texts = [text for text in (text.strip("\ufeff \t\r\n") for text in texts) if text]
    asked: list[tuple[str, CertificateNumber | UnitNumber | ZerezError]] = []
    for text in texts:
        try:
            asked.append((text, parse_number(text)))
        except ZerezError as error:
            asked.append((text, error))
    units = [number for _, number in asked if isinstance(number, UnitNumber)]
    found = dict(zip(units, register.units(units), strict=True))
    links: dict[CertificateNumber, str | None] = {}
    answers: list[dict[str, Any]] = []
    lines = []
    for text, number in asked:
        if isinstance(number, ZerezError):
            answers.append({"asked": text, "registered": None, "error": str(number)})
            lines.append(f"{text[:40]}: {number}")
            continue
        if isinstance(number, UnitNumber):
            entry = found[number]
            entries = [entry] if entry else []
        else:
            entries = register.certificate(number)
        if not entries:
            answers.append({"asked": text, "number": str(number), "registered": False})
            lines.append(f"{number}: not registered")
        for entry in entries:
            answer, said = _entry(entry, arguments.day)
            if answer["status"] == "replaced":
                certificate = entry.unit.certificate
                if certificate not in links:
                    next_one = register.links(certificate).replaced_by
                    links[certificate] = next_one and str(next_one)
                answer["replaced_by"] = links[certificate]
                said.append(
                    f"  replaced by {links[certificate] or 'a certificate it does not name'}"
                )
            answers.append({"asked": text, **answer})
            lines += said
    return answers, lines


def _search(arguments: argparse.Namespace, register: Register) -> tuple[list[Any], list[str]]:
    found = register.search(" ".join(arguments.words))
    answers: list[dict[str, Any]] = []
    lines = []
    for entry in found.entries:
        answer, said = _entry(entry, arguments.day)
        answers.append(answer)
        lines += said
    lines.append(f"{len(answers)} of {found.total}")
    if len(answers) < found.total and (arguments.json or arguments.csv):
        print(f"zerez: only the first {len(answers)} of {found.total}", file=sys.stderr)
    return answers, lines


def _plain(line: str) -> str:
    """Others wrote the texts in the register: no control character reaches the terminal."""
    return "".join(c if c.isprintable() else c.encode("unicode_escape").decode() for c in line)


def _cell(name: str, value: object) -> str:
    """One cell for a German Excel, which reads 12.5 as a day and runs =1+1."""
    if value is None:
        return ""
    if isinstance(value, bool):
        return "yes" if value else "no"
    text = _plain(str(value))
    if name == "max_active_power":
        return text.replace(".", ",")
    return f"'{text}" if text.startswith(("=", "+", "-", "@")) else text


def _csv(answers: Iterable[dict[str, Any]], out: IO[str]) -> None:
    rows = csv.writer(out, delimiter=";", lineterminator="\n")
    rows.writerow(_COLUMNS)
    for answer in answers:
        flat = dict(answer)
        for use in _USES:
            if use in answer:
                flat[use] = answer[use]["verdict"]
                flat[f"{use}_reason"] = answer[use]["reason"]
        rows.writerow(_cell(name, flat.get(name)) for name in _COLUMNS)


def _online(arguments: argparse.Namespace) -> tuple[list[Any], list[str]]:
    from .register import Register

    ask = _lookup if arguments.command == "lookup" else _search
    return ask(arguments, Register())


def main(arguments: Sequence[str] | None = None) -> None:
    """Runs the command; bad input ends with exit code 2 and a message."""
    parser = _parser()
    options = parser.parse_args(arguments)
    commands = {"proof": _proof, "number": _number, "use": _use}
    answer: dict[str, Any] | list[Any]
    try:
        answer, lines = commands.get(options.command, _online)(options)
    except RegisterError as error:
        print(f"zerez: {error}", file=sys.stderr)
        sys.exit(3)
    except ZerezError as error:
        parser.error(str(error))
    if isinstance(sys.stdout, TextIOWrapper) and not sys.stdout.isatty():
        sys.stdout.reconfigure(encoding="utf-8")  # Windows writes files in another encoding
    if options.json:
        print(json.dumps(answer, ensure_ascii=False, indent=2))
    else:
        print("\n".join(map(_plain, lines)))
    if isinstance(answer, list):
        if options.csv:
            try:
                # Excel takes a file without the mark of utf-8-sig for another encoding.
                with open(options.csv, "w", encoding="utf-8-sig", newline="") as file:
                    _csv(answer, file)
            except OSError as error:
                parser.error(f"--csv: {error}")
        if any("error" in entry for entry in answer):
            sys.exit(2)
        if not (answer and all(entry["registered"] for entry in answer)):
            sys.exit(1)


if __name__ == "__main__":
    main()
