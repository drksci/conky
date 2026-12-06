"""A page is parsed once: the C loader reads what the Python one reads, and a read page is kept."""

import dataclasses
import json
import os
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
    got = golden.read(name)
    got.fields["scribble"] = 1
    got.body = "changed"
    fresh = golden.read(name)
    assert "scribble" not in fresh.fields
    assert fresh.body != "changed"
    kept = golden._load(name)
    assert kept is not None
    assert "scribble" not in kept.fields


def test_after_writes_and_reflexes_every_kept_page_is_its_file_parsed_afresh(
    golden: Vault,
) -> None:
    for stock in (3, 12, 1, 7):
        assert golden.write("stall", {"stock": stock}, actor="baker", at="2026-01-02T00:00:00Z").ok
        golden.read("sign")
    golden._all()
    assert golden._parsed
    for path, kept in golden._parsed.items():
        text = path.read_text(encoding="utf-8")
        assert kept.text == text
        assert kept.page == page.parse(text)


def test_a_page_the_vault_wrote_is_not_parsed_again(
    golden: Vault, monkeypatch: pytest.MonkeyPatch
) -> None:
    golden._all()
    assert golden.write("stall", {"stock": 9}, actor="baker", at="2026-01-02T00:00:00Z").ok
    calls: list[str] = []
    real = vault_module.parse
    monkeypatch.setattr(vault_module, "parse", lambda text: calls.append(text) or real(text))
    assert golden._all()["stall"].fields["stock"] == 9
    assert calls == []


def test_a_file_older_than_its_kept_page_is_not_read_again(
    golden: Vault, monkeypatch: pytest.MonkeyPatch
) -> None:
    golden._all()
    # Kept long after the files were last touched, as a page is in any run past its first moments.
    later = vault_module.RACY_NS + 1
    golden._parsed = {
        path: dataclasses.replace(kept, at=kept.at + later) for path, kept in golden._parsed.items()
    }
    reads: list[Path] = []
    real = Path.read_text
    monkeypatch.setattr(
        Path, "read_text", lambda self, **kw: reads.append(self) or real(self, **kw)
    )
    golden._all()
    assert reads == []


def test_a_same_size_rewrite_within_one_tick_is_seen_by_its_text(
    golden: Vault, monkeypatch: pytest.MonkeyPatch
) -> None:
    # Leave the change time out of the stamp, so the stat alone cannot tell the files apart and
    # only the racy rule can.
    monkeypatch.setattr(
        vault_module,
        "_stamp",
        lambda st: (st.st_mtime_ns, 0, st.st_size, st.st_ino, st.st_dev),
    )
    path = golden.pages_dir / "stall.md"
    before = path.stat().st_mtime_ns
    assert golden._load("stall").fields["stock"] == 4  # type: ignore[union-attr]
    path.write_text(path.read_text(encoding="utf-8").replace("stock: 4", "stock: 5"), "utf-8")
    os.utime(path, ns=(before, before))
    assert golden._load("stall").fields["stock"] == 5  # type: ignore[union-attr]
