import os
from pathlib import Path

import pytest

from conky.cli import main
from conky.vault import Vault

from .conftest import git


def run(tmp_path: Path, *args: str) -> int:
    return main(["--vault", str(tmp_path / "v"), "--keys", str(tmp_path / "k"), *args])


def test_cli_init_write_refuse_read_log_verify_rebuild(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    assert main(["--keys", str(tmp_path / "k"), "init", str(tmp_path / "v")]) == 0
    assert (
        run(
            tmp_path,
            "write",
            "stand",
            'rules=[{"each": "page.stock >= 0"}]',
            "stock=0",
            "--as",
            "alice",
        )
        == 0
    )
    assert run(tmp_path, "write", "cooler", "within=stand", "stock=40", "--as", "alice") == 0
    capsys.readouterr()
    assert run(tmp_path, "read", "cooler") == 0
    assert capsys.readouterr().out == "---\nwithin: stand\nstock: 40\n---\n"
    assert run(tmp_path, "write", "cooler", "stock=-1", "--as", "alice") == 1
    assert "rule: page.stock >= 0" in capsys.readouterr().err
    assert run(tmp_path, "log") == 0
    lines = capsys.readouterr().out.splitlines()
    assert [line.split()[3:5] for line in lines] == [
        ["write", "stand"],
        ["write", "cooler"],
        ["refused", "cooler"],
    ]
    assert run(tmp_path, "verify") == 0
    assert capsys.readouterr().out == "ok: 3 commits verified\n"
    (tmp_path / "v" / "pages" / "cooler.md").unlink()
    assert run(tmp_path, "verify") == 1
    assert "rebuild" in capsys.readouterr().err
    assert run(tmp_path, "rebuild") == 0
    assert run(tmp_path, "verify") == 0
    assert git(tmp_path / "v", "log", "--oneline").count("\n") == 3


def test_cli_hand_edit_fails_verify_and_names_the_fix(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    main(["--keys", str(tmp_path / "k"), "init", str(tmp_path / "v")])
    run(tmp_path, "write", "cooler", "stock=1", "--as", "alice")
    page = tmp_path / "v" / "pages" / "cooler.md"
    page.write_text(page.read_text().replace("1", "2"))
    capsys.readouterr()
    assert run(tmp_path, "write", "cooler", "stock=3", "--as", "alice") == 1
    assert "conky --vault" in capsys.readouterr().err
    assert run(tmp_path, "verify") == 1


def test_cli_outside_a_vault_says_how_to_start(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    assert main(["--vault", str(tmp_path), "log"]) == 1
    assert "conky init" in capsys.readouterr().err


def test_cli_missing_tool_says_what_to_install(
    tmp_path: Path, capsys: pytest.CaptureFixture[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("PATH", str(tmp_path))
    assert main(["init", str(tmp_path / "v")]) == 1
    assert "install" in capsys.readouterr().err
    assert os.environ["PATH"] == str(tmp_path)


def test_a_relative_key_directory_signs_from_any_working_folder(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.chdir(tmp_path)
    assert main(["--keys", "k", "init", "v"]) == 0
    assert main(["--vault", "v", "--keys", "k", "write", "note", "text=hi", "--as", "maya"]) == 0
    assert (tmp_path / "k" / "maya").exists()
    assert main(["--vault", "v", "--keys", "k", "verify"]) == 0


def _plant(tmp_path: Path) -> Path:
    assert main(["--keys", str(tmp_path / "k"), "init", str(tmp_path / "v")]) == 0
    assert run(tmp_path, "write", "good", "n=1", "--as", "alice") == 0
    bad = tmp_path / "v" / "pages" / "bad.md"
    bad.write_text("---\nx: [\n---\n", encoding="utf-8")
    (tmp_path / "v" / "pages" / "bare.md").write_text("no frontmatter\n", encoding="utf-8")
    return bad


def test_a_malformed_page_leaves_the_others_readable_and_names_itself(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _plant(tmp_path)
    capsys.readouterr()
    assert run(tmp_path, "read", "good") == 0
    assert capsys.readouterr().out == "---\nn: 1\n---\n"
    for name in ("bad", "bare"):
        assert run(tmp_path, "read", name) == 1
        err = capsys.readouterr().err
        assert f"pages/{name}.md" in err and "rebuild" in err and "Traceback" not in err
    assert run(tmp_path, "verify") == 1
    assert "pages/bad.md" in capsys.readouterr().err
    assert run(tmp_path, "write", "good", "n=2", "--as", "alice") == 1
    assert "pages/bad.md" in capsys.readouterr().err
    assert run(tmp_path, "rebuild") == 0
    assert run(tmp_path, "verify") == 0


def _commit_stray(tmp_path: Path) -> Vault:
    _plant(tmp_path)
    git(tmp_path / "v", "add", "-A")
    git(tmp_path / "v", "-c", "commit.gpgsign=false", "commit", "-qm", "stray")
    return Vault(tmp_path / "v", tmp_path / "k")


def test_a_write_is_refused_and_recorded_while_a_page_file_is_unreadable(tmp_path: Path) -> None:
    vault = _commit_stray(tmp_path)
    assert vault.read("good").fields == {"n": 1}
    before = len(vault.log())
    for name in ("bad", "other"):
        result = vault.write(name, {"n": 1}, actor="alice", at="2026-12-06T00:00:00Z")
        assert not result.ok and result.reason is not None
        assert result.reason.startswith("shape:") and "pages/bad.md" in result.reason
    assert len(vault.log()) == before + 2


def test_an_unreadable_space_cannot_be_skipped_to_dodge_its_rule(tmp_path: Path) -> None:
    assert main(["--keys", str(tmp_path / "k"), "init", str(tmp_path / "v")]) == 0
    assert run(tmp_path, "write", "stand", 'rules=[{"each": "page.stock >= 0"}]', "--as", "a") == 0
    (tmp_path / "v" / "pages" / "stand.md").write_text("---\nx: [\n---\n", encoding="utf-8")
    git(tmp_path / "v", "add", "-A")
    git(tmp_path / "v", "-c", "commit.gpgsign=false", "commit", "-qm", "stray")
    vault = Vault(tmp_path / "v", tmp_path / "k")
    result = vault.write(
        "cooler", {"within": "stand", "stock": -1}, actor="a", at="2026-12-06T00:00:00Z"
    )
    assert not result.ok and "pages/stand.md" in (result.reason or "")
    answer = vault.ask("cooler", "note", prompt="hi", actor="a", at="2026-12-06T00:00:01Z")
    assert not answer.ok and (answer.reason or "").startswith("shape:")


def test_version_is_the_one_in_pyproject_and_bare_conky_prints_help(
    capsys: pytest.CaptureFixture[str],
) -> None:
    import tomllib
    from importlib.metadata import version

    declared = tomllib.loads(Path("pyproject.toml").read_text())["project"]["version"]
    assert version("conky") == declared
    with pytest.raises(SystemExit) as stop:
        main(["--version"])
    assert stop.value.code == 0
    assert capsys.readouterr().out.strip() == f"conky {declared}"
    assert main([]) == 0
    assert "usage: conky" in capsys.readouterr().out


def test_errors_that_stopped_a_newcomer_say_what_to_do_next(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    assert main(["--keys", str(tmp_path / "k"), "init", str(tmp_path / "v")]) == 0
    assert main(["--keys", str(tmp_path / "k"), "init", str(tmp_path / "v")]) == 1
    assert "init a different folder" in capsys.readouterr().err
    assert run(tmp_path, "read", "nothere") == 1
    assert "conky write nothere" in capsys.readouterr().err
    (tmp_path / "v" / ".git" / "HEAD").write_text("garbage\n")
    assert run(tmp_path, "log") == 1
    err = capsys.readouterr().err
    assert str(tmp_path / "v") in err
    assert "conky verify" in err


def test_a_page_without_closed_frontmatter_says_how_to_write_one() -> None:
    from conky.errors import BadInput
    from conky.page import parse

    with pytest.raises(BadInput, match="begin it with a line of three dashes"):
        parse("no fields here\n")
    with pytest.raises(BadInput, match="end the fields with a line of three dashes"):
        parse("---\na: 1\n")
