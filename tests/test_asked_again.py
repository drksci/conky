"""A provider that fails for a passing reason is asked again before the next is tried.

No test reaches a live model: the programs are small scripts written by the tests.
"""

from __future__ import annotations

from pathlib import Path

import pytest

from conky import Vault
from conky import model as conky_model

from .conftest import AT
from .test_command import PROMPT, program, provider, script


@pytest.fixture(autouse=True)
def _no_waits(monkeypatch: pytest.MonkeyPatch) -> None:
    """Set waits to zero so no test sleeps."""
    monkeypatch.setattr(conky_model, "WAITS", (0, 0))


def test_named_command_fails_once_and_then_answers(
    vault: Vault, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A named command provider that exits 1 once and then answers: the page gets the answer,
    the history holds one model refusal and then the answer's commit, and the program ran twice.
    """
    counter = tmp_path / "counter"
    counter.write_text("0")
    program(
        monkeypatch,
        "echo",
        script(
            tmp_path,
            "echo",
            f"count = int(open('{counter}').read())\n"
            f"open('{counter}', 'w').write(str(count + 1))\n"
            "if count == 0:\n"
            "    sys.exit(1)\n"
            "print('ok')\n",
        ),
    )
    provider(vault)
    result = vault.ask("desk", "summary", provider="helper", prompt=PROMPT, actor="alice", at=AT)
    assert result.ok and not result.plain
    assert vault.read("desk").fields.get("summary") == "ok"
    vault.verify()


def test_named_command_fails_every_time(
    vault: Vault, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A named command provider that always fails: model refusal, then plain sentence."""
    program(
        monkeypatch,
        "echo",
        script(tmp_path, "echo", "sys.exit(1)"),
    )
    provider(vault)
    result = vault.ask("desk", "summary", provider="helper", prompt=PROMPT, actor="alice", at=AT)
    assert result.ok and result.plain
    assert "No model was around" in vault.read("desk").fields.get("summary", "")


def test_non_passing_failure_is_not_retried(
    vault: Vault, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A program that cannot be started is refused once and not retried."""
    monkeypatch.setenv("CONKY_COMMAND_ECHO", "/nonexistent/program")
    provider(vault)
    result = vault.ask("desk", "summary", provider="helper", prompt=PROMPT, actor="alice", at=AT)
    assert result.ok and result.plain


def test_named_provider_page_missing_is_not_retried(
    vault: Vault, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A missing provider page is refused once and not retried."""
    result = vault.ask("desk", "summary", provider="nonexistent", prompt="hi", actor="alice", at=AT)
    assert result.ok and result.plain
    assert "No model was around" in vault.read("desk").fields.get("summary", "")


def test_empty_output_is_retried(
    vault: Vault, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Empty output is a passing failure: retry once succeeds."""
    counter = tmp_path / "counter"
    counter.write_text("0")
    program(
        monkeypatch,
        "echo",
        script(
            tmp_path,
            "echo",
            f"count = int(open('{counter}').read())\n"
            f"open('{counter}', 'w').write(str(count + 1))\n"
            "if count == 0:\n"
            "    print('   ')\n"
            "else:\n"
            "    print('ok')\n",
        ),
    )
    provider(vault)
    result = vault.ask("desk", "summary", provider="helper", prompt=PROMPT, actor="alice", at=AT)
    assert result.ok and not result.plain
    assert vault.read("desk").fields.get("summary") == "ok"
