"""A page is parsed once: the C loader reads what the Python one reads, and a read page is kept."""

import json
from pathlib import Path

import pytest
import yaml

from conky import Vault, page
from conky import vault as vault_module

from .conftest import git

GOLDEN = Path(__file__).parent / "golden"


def _plain_load(text: str) -> object:
    loader = page._bool_is_true_false(yaml.SafeLoader)
    return yaml.load(text, Loader=loader)  # noqa: S506


@pytest.mark.skipif(
    not hasattr(yaml, "CSafeLoader"), reason="PyYAML here has no C loader to compare"
)
def test_the_loader_reads_every_golden_page_as_the_python_loader_does() -> None:
    texts = json.loads((GOLDEN / "v1.pages.json").read_text(encoding="utf-8"))
    assert texts
    for text in texts.values():
        raw, _ = page._split(text)
        assert page.load_value(raw) == _plain_load(raw)


def test_the_boolean_rule_holds_on_the_loader_in_use() -> None:
    assert page.load_value("on: true\noff: false\nyes: no") == {
        "on": True,
        "off": False,
        "yes": "no",
    }


def test_without_the_c_loader_the_python_one_is_used(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.delattr(yaml, "CSafeLoader", raising=False)
    loader = page._choose_loader()
    assert issubclass(loader, yaml.SafeLoader)
    assert yaml.load("on: true\nyes: no", Loader=loader) == {"on": True, "yes": "no"}  # noqa: S506


@pytest.fixture
def golden(tmp_path: Path) -> Vault:
    git(tmp_path, "clone", "-q", str(GOLDEN / "v1.bundle"), "golden")
    return Vault(tmp_path / "golden", tmp_path / "no-such-keys")


def test_an_unchanged_file_is_not_parsed_again_and_a_changed_one_is(
    golden: Vault, monkeypatch: pytest.MonkeyPatch
) -> None:
    calls: list[str] = []
    real = vault_module.parse
    monkeypatch.setattr(vault_module, "parse", lambda text: calls.append(text) or real(text))
    first = golden._all()
    count = len(calls)
    assert count == len(first) > 0
    assert golden._all() == first
    assert len(calls) == count
    name = next(iter(first))
    path = golden.pages_dir / f"{name}.md"
    path.write_text(path.read_text(encoding="utf-8") + "\nmore words\n", encoding="utf-8")
    again = golden._all()
    assert len(calls) == count + 1
    assert again[name].body.endswith("more words\n") or "more words" in again[name].body


def test_a_page_read_is_a_copy_the_caller_may_change(golden: Vault) -> None:
    name = next(iter(golden._all()))
    got = golden._load(name)
    assert got is not None
    got.fields["scribble"] = 1
    got.body = "changed"
    fresh = golden._load(name)
    assert fresh is not None
    assert "scribble" not in fresh.fields
    assert fresh.body != "changed"
