"""The site says the same in English and German."""

import re
import tomllib
from pathlib import Path
from typing import Any

import pytest

CONTENT = Path(__file__).parents[2] / "site" / "content"
PAGES = sorted(path for path in CONTENT.rglob("*.md") if not path.name.endswith(".de.md"))


def parts(path: Path) -> tuple[dict[str, Any], str]:
    _, head, text = path.read_text(encoding="utf-8").split("+++\n", 2)
    return tomllib.loads(head), text


def shape(value: Any) -> Any:
    """What must be the same in both languages: names, and how many of each."""
    if isinstance(value, dict):
        return {key: shape(inner) for key, inner in value.items()}
    return [shape(inner) for inner in value] if isinstance(value, list) else type(value)


def test_no_german_page_is_alone() -> None:
    german = {
        path.with_name(path.name.replace(".de.md", ".md")) for path in CONTENT.rglob("*.de.md")
    }
    assert german == set(PAGES)


@pytest.mark.parametrize("path", PAGES, ids=lambda path: str(path.relative_to(CONTENT)))
def test_twins(path: Path) -> None:
    head, text = parts(path)
    german_head, german = parts(path.with_suffix(".de.md"))
    german_head.pop("slug", None)
    assert shape(head) == shape(german_head)
    assert head.get("weight") == german_head.get("weight")

    # The same code, so that the tests of the examples cover both.
    code = re.compile(r"^```.*?^```$", re.DOTALL | re.MULTILINE)
    assert code.findall(text) == code.findall(german)
    text, german = code.sub("", text), code.sub("", german)
    for pattern in (r"^#+ ", r"^\|", r"^(?:- |\d\. )"):
        found = [len(re.findall(pattern, one, re.MULTILINE)) for one in (text, german)]
        assert found[0] == found[1], pattern

    # The same links, each to the page in its own language.
    link = re.compile(r"\]\(([^)#]+)")
    assert sorted(link.findall(text)) == sorted(link.findall(german.replace(".de.md", ".md")))


@pytest.mark.parametrize("path", sorted(CONTENT.rglob("*.md")), ids=lambda path: path.name)
def test_search_results_show_it_whole(path: Path) -> None:
    head, _ = parts(path)
    if path.parent != CONTENT:  # the landing page has them in config.toml
        assert len(head["extra"]["seo"]) <= 60
        assert 50 <= len(head["description"]) <= 165
