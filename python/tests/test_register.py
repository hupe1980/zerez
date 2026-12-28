"""The client and its commands, against a local server that gives recorded answers."""

import csv
import io
import json
import os
import socket
import subprocess
import sys
import threading
import time
from datetime import UTC, date, datetime
from pathlib import Path

import pytest
from conftest import Local, Response

import zerez
from zerez import register
from zerez.__main__ import main
from zerez.register import Register, RegisterError

RECORDED = Path(__file__).parents[2] / "tests" / "register"
UNITS = (RECORDED / "units.json").read_bytes()
EMPTY = b'{"data": {"unitOverview": {"totalCount": 0, "items": []}}}'


def test_units_keep_their_order(local: Local) -> None:
    numbers = ["ZE-N29R-0PVI-0001", "ZE-ZZZZ-ZZZZ-0001", "ze-03xe-6if6-0001", "ZE-N29R-0PVI-0001"]
    before = datetime.now(UTC)
    found = Register().units(numbers)
    assert [entry and str(entry.unit) for entry in found] == [
        numbers[0],
        None,
        numbers[2].upper(),
        numbers[0],
    ]
    assert found[0] and before <= found[0].read_at <= datetime.now(UTC)
    assert len(local.asked) == 1


def test_every_question(local: Local) -> None:
    asked = Register()
    entry = asked.unit("ZE-03XE-6IF6-0001")
    assert entry
    assert (entry.model, entry.kind_text, entry.status_text, entry.category) == (
        "PIKO CI 100",
        "Certificate",
        "Valid / Ongoing",
        "INVERTER",
    )
    assert (entry.holder, entry.document_number, entry.technical_rules) == (
        "KOSTAL Industrie Elektrik GmbH & Co. KG",
        "A3 50605881 0001",
        "VDE-AR-N 4105:2018-11",
    )
    assert repr(entry) == '<Entry ZE-03XE-6IF6-0001: "PIKO CI 100", "Valid / Ongoing">'
    assert len(asked.certificate("ZE-FAHM-M3SD")) == 3
    assert asked.search("sun-30k DEYE").total == 6
    assert str(asked.links("ZE-BSXS-WN2U").replaced_by) == "ZE-BSXS-GFZP"
    assert asked.links(zerez.CertificateNumber("ZE-ZZZZ-ZZZZ")).replaced_by is None


def test_many_numbers_and_none(local: Local) -> None:
    local.answer = lambda _: (200, EMPTY, {})
    assert Register().units([]) == []
    assert Register().search(" ").total == 0
    with pytest.raises(zerez.ZerezError):
        Register().unit("ZE-R018-RV36")
    assert local.asked == []
    assert Register().units(["ZE-R018-RV36-0001"] * 201) == [None] * 201
    assert len(local.asked) == 3


@pytest.mark.parametrize(
    ("response", "reason", "message"),
    [
        ((503, b"<html>busy</html>", {}), "unavailable", "HTTP 503"),
        ((500, UNITS, {}), "unavailable", "HTTP 500"),
        ((307, UNITS, {"Location": "http://127.0.0.1:1/"}), "unavailable", "HTTP 307"),
        ((302, UNITS, {"Location": "file:///etc/hosts"}), "unavailable", "HTTP 302"),
        ((200, b" " * (register.MAX_ANSWER + 1), {}), "unavailable", "too long"),
        ((400, b'{"errors": [{"message": "no\\u001b"}]}', {}), "refused", r"no\u{1b}"),
        ((200, b"<html>", {}), "changed", "JSON"),
        ((200, UNITS.replace(b"modelName", b"model"), {}), "changed", "modelName"),
    ],
)
def test_no_answer_is_an_error(
    local: Local,
    response: Response,
    reason: str,
    message: str,
    capsys: pytest.CaptureFixture[str],
) -> None:
    local.answer = lambda _: response
    with pytest.raises(RegisterError) as error:
        Register().unit("ZE-R018-RV36-0001")
    assert error.value.reason == reason
    assert message in str(error.value)
    assert len(local.asked) == 1

    with pytest.raises(SystemExit) as end:
        main(["lookup", "ZE-R018-RV36-0001"])
    assert end.value.code == 3
    out, err = capsys.readouterr()
    assert out == ""
    assert message in err


def test_nobody_there_and_silence() -> None:
    with socket.socket() as silent:
        silent.bind(("127.0.0.1", 0))
        address = f"http://127.0.0.1:{silent.getsockname()[1]}/"
        with pytest.raises(RegisterError, match="not available"):
            Register(endpoint=address).unit("ZE-R018-RV36-0001")
        silent.listen()
        with pytest.raises(RegisterError, match="timed out"):
            Register(endpoint=address, timeout=0.2).unit("ZE-R018-RV36-0001")


def test_an_answer_that_trickles_in() -> None:
    def trickle() -> None:
        connection, _ = server.accept()
        with connection:
            connection.recv(65536)
            connection.sendall(b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n")
            try:
                for _ in range(100):
                    connection.sendall(b" ")
                    time.sleep(0.05)
            except OSError:
                pass  # the client has gone

    with socket.create_server(("127.0.0.1", 0)) as server:
        thread = threading.Thread(target=trickle)
        thread.start()
        address = f"http://127.0.0.1:{server.getsockname()[1]}/"
        start = time.monotonic()
        with pytest.raises(RegisterError, match="timed out"):
            Register(endpoint=address, timeout=0.3).unit("ZE-R018-RV36-0001")
        assert time.monotonic() - start < 2
        thread.join()


def test_bad_arguments() -> None:
    with pytest.raises(zerez.ZerezError, match="https://"):
        Register(endpoint="file:///etc/hosts")
    with pytest.raises(zerez.ZerezError, match="time zone"):
        register.read_answer(UNITS, datetime(2026, 12, 28))


def test_the_offline_package_loads_no_network() -> None:
    code = (
        "import sys, zerez, zerez.__main__\n"
        "assert not {'urllib.request', 'socket'} & set(sys.modules)"
    )
    subprocess.run([sys.executable, "-c", code], check=True)


def run(arguments: list[str], capsys: pytest.CaptureFixture[str]) -> tuple[int, str]:
    try:
        main(arguments)
        code = 0
    except SystemExit as end:
        code = int(str(end.code))
    return code, capsys.readouterr().out


def test_lookup_command(local: Local, capsys: pytest.CaptureFixture[str]) -> None:
    code, out = run(["lookup", "ZE-BSXS-WN2U-0001", "--day", "2026-12-28"], capsys)
    assert code == 0
    assert out == (
        "ZE-BSXS-WN2U-0001: SPI350K-B-H, Xiamen Kehua Digital Energy Tech Co.,Ltd., 355 kW\n"
        "  Certificate, Withdrawn (replaced by), from 2024-03-22, until 2029-03-21\n"
        "  VDE-AR-N 4110:2023-09, VDE-AR-N 4120:2018-11\n"
        "  first connection: not usable: the certificate was withdrawn and replaced\n"
        "  in operation: a person decides: the certificate was withdrawn and replaced\n"
        "  replaced by ZE-BSXS-GFZP\n"
    )
    code, out = run(["lookup", "ZE-ZZZZ-ZZZZ-0001", "ZE-03XE-6IF6-0001", "--json"], capsys)
    missing, found = json.loads(out)
    assert code == 1
    assert missing == {
        "asked": "ZE-ZZZZ-ZZZZ-0001",
        "number": "ZE-ZZZZ-ZZZZ-0001",
        "registered": False,
    }
    assert (found["valid_from"], found["valid_until"]) == ("2023-11-06", "no_end")
    assert "first_connection" not in found


def test_lookup_reads_lines(
    local: Local, capsys: pytest.CaptureFixture[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr("sys.stdin", io.StringIO("\ufeffZE-03XE-6IF6-0001\n\n ze-n29r-0pvi-0001\n"))
    code, out = run(["lookup", "-", "--day", "today"], capsys)
    assert (code, out.count("first connection: usable")) == (0, 2)
    assert len(local.asked) == 1
    code, out = run(["lookup", "ZE-FAHM-M3SD"], capsys)
    assert (code, out.count("ZE-FAHM-M3SD-000")) == (0, 3)


def test_one_bad_number_does_not_hide_the_others(
    local: Local, capsys: pytest.CaptureFixture[str]
) -> None:
    code, out = run(["lookup", "ZE-O3XE", "ZE-03XE-6IF6-0001"], capsys)
    assert code == 2
    assert out.startswith("ZE-O3XE: too short: ")
    assert "ZE-03XE-6IF6-0001: PIKO CI 100" in out
    code, out = run(["lookup", "x", "--json"], capsys)
    assert (code, json.loads(out)[0]["registered"]) == (2, None)
    assert len(local.asked) == 1


def test_csv_for_a_spreadsheet(
    local: Local, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    text = UNITS.replace(b"PIKO CI 100", b"=1+1;\\n\\u00fc").replace(
        b'"maxActivePower": 100', b'"maxActivePower": 12.5'
    )
    assert text.count(b"12.5") == 1
    local.answer = lambda _: (200, text, {})
    file = tmp_path / "result.csv"
    asked = ["=x", "ze-03xe-6if6-0001", "ZE-ZZZZ-ZZZZ-0001"]
    code, out = run(["lookup", *asked, "--day", "2026-12-28", "--csv", str(file)], capsys)
    assert code == 2 and "not registered" in out
    written = file.read_bytes()
    assert written.startswith(b"\xef\xbb\xbfasked;number;")
    rows = io.StringIO(written.decode("utf-8-sig"), newline="")
    bad, good, missing = csv.DictReader(rows, delimiter=";")
    assert (bad["asked"], bad["registered"]) == ("'=x", "")
    assert bad["error"].startswith("character 1")
    assert (good["asked"], good["number"]) == (asked[1], asked[1].upper())
    assert (good["model"], good["max_active_power"]) == (r"'=1+1;\nü", "12,5")
    assert (good["valid_until"], good["low_voltage_rules"]) == ("no_end", "yes")
    assert (good["first_connection"], good["first_connection_reason"]) == ("usable", "valid")
    assert (missing["registered"], missing["model"]) == ("no", "")
    local.answer = lambda _: (200, UNITS.replace(b'"totalCount": 9', b'"totalCount": 99'), {})
    main(["search", "x", "--csv", str(file)])
    assert "only the first 9 of 99" in capsys.readouterr().err
    assert len(file.read_text(encoding="utf-8").splitlines()) == 10
    assert run(["search", "x", "--csv", str(tmp_path)], capsys)[0] == 2


def test_a_file_is_utf_8_everywhere(tmp_path: Path) -> None:
    powers = ("--synchronous=0", "--non-synchronous=270", "--storage=130", "--feed-in=270")
    out = tmp_path / "out"
    with out.open("wb") as file:
        subprocess.run(
            [sys.executable, "-m", "zerez", "proof", *powers, "--voltage=medium"],
            stdout=file,
            check=True,
            env={**os.environ, "PYTHONIOENCODING": "ascii"},
        )
    assert "Prüfprotokoll" in out.read_text(encoding="utf-8")


def test_search_command(local: Local, capsys: pytest.CaptureFixture[str]) -> None:
    code, out = run(["search", "sun-30k", "DEYE"], capsys)
    assert (code, out.splitlines()[-1]) == (0, "6 of 6")
    local.answer = lambda _: (200, EMPTY, {})
    assert run(["search", "nothing"], capsys) == (1, "0 of 0\n")


def test_foreign_text_is_escaped(local: Local, capsys: pytest.CaptureFixture[str]) -> None:
    text = UNITS.replace(b"PIKO CI 100", b"\\u001b[31m\\u202ePIKO")
    local.answer = lambda _: (200, text, {})
    _, out = run(["lookup", "ZE-03XE-6IF6-0001"], capsys)
    assert out.startswith(r"ZE-03XE-6IF6-0001: \x1b[31m\u202ePIKO, ")


def test_a_cut_off_answer_is_not_a_short_one(
    local: Local, capsys: pytest.CaptureFixture[str]
) -> None:
    local.answer = lambda _: (200, UNITS.replace(b'"totalCount": 9', b'"totalCount": 5000'), {})
    register = Register()
    for ask in (
        lambda: register.units(["ZE-ZZZZ-ZZZZ-0001"]),
        lambda: register.certificate("ZE-FAHM-M3SD"),
    ):
        with pytest.raises(RegisterError, match="only 9 of 5000") as error:
            ask()
        assert error.value.reason == "incomplete"
    assert register.search("x").total == 5000
    assert run(["lookup", "ZE-ZZZZ-ZZZZ-0001"], capsys) == (3, "")


@pytest.mark.live
def test_live() -> None:
    entry = Register().unit("ZE-03XE-6IF6-0001")
    assert entry
    assert entry.certificate.usable_for("first_connection", date.today()).verdict != "unknown"
    assert Register().unit("ZE-ZZZZ-ZZZZ-0001") is None
