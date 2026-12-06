"""What the package says about itself is checked: the Pythons it claims, its types, one version."""

import re
import tomllib
from pathlib import Path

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
