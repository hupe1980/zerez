"""Ask the public register, one request at a time.

This is the interface behind the search page of zerez.net. It needs no account, is not documented,
and can change at any time. Whether and how you may use it is yours to settle.

For another HTTP client, or async: send the text of a `..._query` function as a POST request to
`ENDPOINT` with `Content-Type: application/json`, and give the bytes to `read_answer` or
`read_links`. The server renegotiates TLS 1.2: a client built on rustls is reset.
"""

import time
import urllib.error
import urllib.request
from collections.abc import Iterable
from datetime import UTC, datetime
from http.client import HTTPException, HTTPMessage
from typing import IO

from ._native import (
    ENDPOINT,
    MAX_ANSWER,
    Answer,
    CertificateNumber,
    Entry,
    Links,
    RegisterError,
    UnitNumber,
    ZerezError,
    certificate_query,
    links_query,
    read_answer,
    read_links,
    search_query,
    units_queries,
)

__all__ = [
    "ENDPOINT",
    "MAX_ANSWER",
    "Answer",
    "Entry",
    "Links",
    "Register",
    "RegisterError",
    "certificate_query",
    "links_query",
    "read_answer",
    "read_links",
    "search_query",
    "units_queries",
]


_NOTHING = b'{"data": {"unitOverview": {"totalCount": 0, "items": []}}}'


class _NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(
        self,
        req: urllib.request.Request,
        fp: IO[bytes],
        code: int,
        msg: str,
        headers: HTTPMessage,
        newurl: str,
    ) -> None:
        """An answer from elsewhere is no answer from the register."""


def _unavailable(why: object) -> RegisterError:
    text = ascii(str(why)[:200])[1:-1]
    error = RegisterError(f"the register is not available: {text}")
    error.reason = "unavailable"
    return error


def _unit(number: str | UnitNumber) -> UnitNumber:
    return UnitNumber(number) if isinstance(number, str) else number


def _certificate(number: str | CertificateNumber) -> CertificateNumber:
    return CertificateNumber(number) if isinstance(number, str) else number


class Register:
    """The public register. Without a readable answer, every method raises RegisterError.

    `timeout`, in seconds, limits each wait for the server and the time to read an answer.
    """

    def __init__(self, *, endpoint: str = ENDPOINT, timeout: float = 30) -> None:
        if not endpoint.startswith(("https://", "http://")):
            raise ZerezError("endpoint: expected an address with https://")
        self._endpoint = endpoint
        self._timeout = timeout
        self._opener = urllib.request.build_opener(_NoRedirect)

    def _send(self, query: str) -> bytes:
        request = urllib.request.Request(
            self._endpoint, query.encode(), {"Content-Type": "application/json"}
        )
        end = time.monotonic() + self._timeout
        try:
            try:
                with self._opener.open(request, timeout=self._timeout) as response:
                    return self._read(response, end)
            except urllib.error.HTTPError as error:
                with error:
                    refusal = self._read(error, end)
                try:
                    read_links(refusal)
                except RegisterError as refused:
                    if refused.reason == "refused":
                        raise refused from None
                raise _unavailable(f"HTTP {error.code}") from None
        except urllib.error.URLError as error:
            raise _unavailable(error.reason) from error
        except (OSError, HTTPException) as error:
            raise _unavailable(error or type(error).__name__) from error

    def _read(self, response: IO[bytes], end: float) -> bytes:
        body = bytearray()
        read = getattr(response, "read1", response.read)
        while part := read(65536):
            body += part
            if len(body) > MAX_ANSWER:
                raise _unavailable("the answer is too long")
            if time.monotonic() > end:
                raise _unavailable("timed out")
        return bytes(body)

    def _ask(self, query: str) -> Answer:
        return read_answer(self._send(query), datetime.now(UTC))

    def unit(self, number: str | UnitNumber) -> Entry | None:
        """The entry of one unit, or None if the register does not have it."""
        return self.units([number])[0]

    def units(self, numbers: Iterable[str | UnitNumber]) -> list[Entry | None]:
        """The entries of many units, in the order of `numbers`; None for a unit the register does
        not have. One request for each 100 numbers."""
        wanted = [_unit(number) for number in numbers]
        found = {
            entry.unit: entry for query in units_queries(wanted) for entry in self._ask(query).all()
        }
        return [found.get(number) for number in wanted]

    def certificate(self, number: str | CertificateNumber) -> list[Entry]:
        """The entries of all units of a certificate; empty if the register does not have it."""
        return self._ask(certificate_query(_certificate(number))).all()

    def search(self, words: str) -> Answer:
        """The first 50 entries that have every word in the model, the holder or a number; none
        without a word."""
        query = search_query(words)
        return self._ask(query) if query else read_answer(_NOTHING, datetime.now(UTC))

    def links(self, number: str | CertificateNumber) -> Links:
        """Which certificate replaces or extends this one."""
        return read_links(self._send(links_query(_certificate(number))))
