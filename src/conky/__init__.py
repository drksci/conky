"""conky: a runtime where every actor is a living Markdown page."""

from importlib.metadata import PackageNotFoundError, version

from conky.errors import BadInput, VerifyFailed
from conky.page import Page
from conky.vault import Result, Vault



def _version() -> str:
    """Return the installed version, which pyproject.toml alone declares."""
    try:
        return version("conky")
    except PackageNotFoundError:
        return "0+unknown"


__version__ = _version()

__all__ = ["BadInput", "Page", "Result", "Vault", "VerifyFailed", "__version__"]
