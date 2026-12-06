"""What the package says about itself is checked: the Pythons it claims, its types, one version."""

import importlib
import re
import tomllib
from pathlib import Path
from types import ModuleType

import yaml

import conky

ROOT = Path(__file__).resolve().parent.parent


def test_ci_runs_every_python_the_package_claims() -> None:
    project = tomllib.loads((ROOT / "pyproject.toml").read_text())["project"]
    floor = re.fullmatch(r">=(3\.\d+)", project["requires-python"])
    assert floor, "requires-python is a single lower bound, so CI can test it"
    workflow = yaml.safe_load((ROOT / ".github" / "workflows" / "ci.yml").read_text())
    tested = {str(v) for v in workflow["jobs"]["check"]["strategy"]["matrix"]["python-version"]}
    assert floor.group(1) in tested


def test_the_package_ships_its_types() -> None:
    assert (Path(conky.__file__).parent / "py.typed").is_file()


def _api_page() -> str:
    return (ROOT / "docs" / "reference" / "python.md").read_text()


def _resolve(dotted: str) -> object:
    """Return what a dotted name on the page points at, raising AttributeError if nothing."""
    parts = dotted.split(".")
    found: object = importlib.import_module(parts[0])
    for part in parts[1:]:
        if not hasattr(found, part) and isinstance(found, ModuleType):
            importlib.import_module(f"{found.__name__}.{part}")
        found = getattr(found, part)
    return found


def test_the_api_page_names_only_what_the_code_exports() -> None:
    named = set(re.findall(r"`(conky(?:\.\w+)+)", _api_page()))
    assert named, "the page names the API in backticks"
    for dotted in sorted(named):
        _resolve(dotted)


def test_every_exported_name_is_on_the_api_page() -> None:
    page = _api_page()
    missing = [name for name in conky.__all__ if f"`conky.{name}`" not in page]
    assert missing == []
    methods = [n for n, v in vars(conky.Vault).items() if callable(v) and not n.startswith("_")]
    assert [n for n in methods if f"conky.Vault.{n}" not in page] == []
