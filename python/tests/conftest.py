"""A register on this computer that gives recorded answers. No test but `live` uses the network."""

import json
import threading
from collections.abc import Callable, Iterator
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from typing import Any

import pytest

from zerez.register import Register

RECORDED = Path(__file__).parents[2] / "tests" / "register"

Response = tuple[int, bytes, dict[str, str]]


class Local:
    """A server on this computer; `answer` turns a question into a response."""

    def __init__(self) -> None:
        self.asked: list[Any] = []
        self.answer: Callable[[Any], Response] = recorded
        local = self

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self) -> None:
                question = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                assert self.headers["Content-Type"] == "application/json"
                local.asked.append(question)
                status, body, headers = local.answer(question)
                self.send_response(status)
                for name, value in headers.items():
                    self.send_header(name, value)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                try:
                    self.wfile.write(body)
                except OSError:
                    pass  # the client may stop reading

            def log_message(self, format: str, *args: Any) -> None:
                pass

        self.server = HTTPServer(("127.0.0.1", 0), Handler)
        self.address = f"http://127.0.0.1:{self.server.server_port}/graphql/"


def recorded(question: Any) -> Response:
    where = json.dumps(question["variables"]["where"])
    if "certificates(" in question["query"]:
        name = "links" if "ZE-BSXS-WN2U" in where else "none"
    elif "startsWith" in where:
        name = "certificate"
    elif "contains" in where:
        name = "search"
    else:
        name = "units"
    return 200, (RECORDED / f"{name}.json").read_bytes(), {}


@pytest.fixture
def local(monkeypatch: pytest.MonkeyPatch) -> Iterator[Local]:
    local = Local()
    monkeypatch.setenv("no_proxy", "127.0.0.1")
    defaults = Register.__init__.__kwdefaults__
    assert defaults
    monkeypatch.setitem(defaults, "endpoint", local.address)
    thread = threading.Thread(target=local.server.serve_forever, args=(0.01,))
    thread.start()
    yield local
    local.server.shutdown()
    thread.join()
    local.server.server_close()
