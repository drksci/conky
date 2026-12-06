"""Git and ssh-keygen, driven as subprocesses with the machine's configuration shut out."""

from __future__ import annotations

import os
import re
import shutil
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from conky import arch
from conky.errors import BadInput

SIGNERS = "keys/allowed_signers"
MIN_GIT = (2, 34)
JOBS_VARIABLE = "CONKY_VERIFY_JOBS"
# Fewer commits than this to a range and the extra git processes cost more than they save.
MIN_RANGE = 64
_ISOLATION = {
    "GIT_CONFIG_GLOBAL": "/dev/null",
    "GIT_CONFIG_NOSYSTEM": "1",
    "GIT_TERMINAL_PROMPT": "0",
}


def _run(
    command: list[str], cwd: Path, env: dict[str, str] | None = None, stdin: str | None = None
) -> str:
    proc = subprocess.run(
        command,
        cwd=cwd,
        env={**os.environ, **_ISOLATION, **(env or {})},
        input=stdin,
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        detail = (proc.stderr.strip() or proc.stdout.strip() or "no output").splitlines()[-1]
        raise BadInput(
            f"{' '.join(command[:2])} failed in {cwd}: {detail}: "
            "run conky verify there to see whether the vault was changed outside conky"
        )
    return proc.stdout


def is_repository(path: Path) -> bool:
    """Return whether path holds a Git repository, which is how a vault is recognised."""
    return (path / ".git").exists()


@arch.step(
    "flow.vault.clone",
    1,
    "lane.person",
    "lane.history",
    "the vault moves by plain Git: clone, push or bundle",
)
@arch.step(
    "flow.vault.clone",
    2,
    "lane.history",
    "lane.outside",
    "pages, history and public keys travel, and private keys and secrets stay behind",
)
def run(
    args: list[str], cwd: Path, env: dict[str, str] | None = None, stdin: str | None = None
) -> str:
    """Run git in cwd with SSH signing configured and return its output."""
    signers = (cwd / SIGNERS).resolve()
    config = ["-c", "gpg.format=ssh", "-c", f"gpg.ssh.allowedSignersFile={signers}"]
    return _run(["git", *config, *args], cwd, env, stdin)


def jobs() -> int:
    """Return how many git processes may read history at once: CONKY_VERIFY_JOBS, else the cores."""
    text = os.environ.get(JOBS_VARIABLE, "").strip()
    if not text:
        return os.cpu_count() or 1
    if not text.isdigit() or int(text) < 1:
        raise BadInput(f"{JOBS_VARIABLE} is {text!r}: set it to a whole number of 1 or more")
    return int(text)


def log_in_ranges(fmt: str, revision: str, cwd: Path) -> str:
    """Return `git log --reverse --format=fmt revision`, made over several ranges at once.

    The commits are listed once, split into contiguous ranges in history order, and each range is
    formatted by its own git process (`--no-walk=unsorted` keeps the order given). The outputs are
    joined in order, so the text is the same as one process would give. A signature placeholder
    in fmt runs one ssh-keygen per commit, which is what makes the ranges worth having.
    """
    workers = jobs()
    commits = run(["rev-list", "--reverse", revision], cwd).split()
    size = max(MIN_RANGE, -(-len(commits) // workers))
    ranges = [commits[start : start + size] for start in range(0, len(commits), size)]
    if len(ranges) <= 1:
        return run(["log", "--reverse", f"--format={fmt}", revision], cwd)

    def one(chunk: list[str]) -> str:
        args = ["log", "--no-walk=unsorted", "--stdin", f"--format={fmt}"]
        return run(args, cwd, stdin="\n".join(chunk) + "\n")

    with ThreadPoolExecutor(max_workers=len(ranges)) as pool:
        return "".join(pool.map(one, ranges))


def require_tools() -> None:
    """Raise BadInput unless Git 2.34 or newer and ssh-keygen are on PATH."""
    if shutil.which("git") is None:
        raise BadInput("git is not installed: install Git 2.34 or newer")
    if shutil.which("ssh-keygen") is None:
        raise BadInput("ssh-keygen is not installed: install OpenSSH 8.2 or newer (openssh-client)")
    found = re.search(r"(\d+)\.(\d+)", _run(["git", "--version"], Path.cwd()))
    if found is None or (int(found[1]), int(found[2])) < MIN_GIT:
        raise BadInput("git is older than 2.34: upgrade Git to 2.34 or newer")


@arch.law(
    "law.vault.travel",
    "A vault travels alone, verifies anywhere and holds no private key.",
    doc="vault.md#reading-with-plain-git",
)
def init(path: Path) -> None:
    """Create a Git repository on main, set up for SSH signing."""
    path.mkdir(parents=True, exist_ok=True)
    run(["init", "-q", "-b", "main"], path)
    for key, value in (
        ("gpg.format", "ssh"),
        ("gpg.ssh.allowedSignersFile", SIGNERS),
        ("commit.gpgsign", "true"),
    ):
        run(["config", key, value], path)


@arch.part(
    "part.key",
    "layer.git",
    "A signing key of one actor, kept outside the vault.",
    doc="vault.md#identity-and-signing",
)
@arch.change(
    "place.beside.key",
    "Private signing keys, in the key directory.",
    doc="vault.md#identity-and-signing",
)
@arch.step(
    "flow.write.accept",
    6,
    "lane.runtime",
    "lane.outside",
    "a first write by an actor makes its key in the key directory",
)
def register(keys_dir: Path, signers: Path, actor: str) -> tuple[Path, str | None]:
    """Return the actor's private key path, creating the key on first use.

    The second value is the allowed_signers line to add when the file does not list the actor.
    A name already listed is refused a key other than the one listed: a name is claimed by first
    use and cannot be taken over.
    """
    private = keys_dir / actor
    listing = (
        [line for line in signers.read_text().splitlines() if line.startswith(f"{actor}@conky ")]
        if signers.exists()
        else []
    )
    if not private.exists():
        if listing:
            raise BadInput(f"no private key for {actor!r} in {keys_dir}: pass --keys <directory>")
        keys_dir.mkdir(parents=True, exist_ok=True)
        _run(
            ["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", actor, "-f", str(private)],
            keys_dir,
        )
    kind, blob = private.with_name(f"{actor}.pub").read_text().split()[:2]
    if listing:
        if blob not in listing[0].split():
            raise BadInput(
                f"the key for {actor!r} in {keys_dir} is not the one {SIGNERS} lists for that "
                "name, and a name cannot be taken over: pass --keys <directory> with its key"
            )
        return private, None
    return private, f'{actor}@conky namespaces="git" {kind} {blob}\n'


@arch.part(
    "part.seal",
    "layer.git",
    "The signature on an event, made with Git's SSH signing.",
    doc="vault.md#identity-and-signing",
)
def commit(
    cwd: Path,
    *,
    actor: str,
    at: str,
    key: Path,
    subject: str,
    trailers: list[tuple[str, str]],
    paths: list[str],
    body: str = "",
) -> str:
    """Stage paths and make one signed commit by actor at the instant at; return its id.

    The body, when given, sits between the subject and the trailers exactly as supplied.
    """
    who = {"NAME": actor, "EMAIL": f"{actor}@conky", "DATE": at}
    env = {f"GIT_{role}_{k}": v for role in ("AUTHOR", "COMMITTER") for k, v in who.items()}
    if paths:
        run(["add", "--", *paths], cwd)
    message = subject + "\n\n" + (body + "\n\n" if body else "")
    message += "".join(f"{k}: {v}\n" for k, v in trailers)
    run(
        ["-c", f"user.signingkey={key}", "commit", "-q", "-S", "--allow-empty"]
        + ["--cleanup=verbatim", "-F", "-"],
        cwd,
        env,
        message,
    )
    return run(["rev-parse", "HEAD"], cwd).strip()


def trailers(message: str) -> dict[str, str]:
    """Return the trailer block at the end of a commit message as a mapping.

    A key that appears on several lines, such as `Read`, holds its values joined by `, `.
    """
    paragraphs = message.strip().split("\n\n")
    found: dict[str, str] = {}
    for line in paragraphs[-1].splitlines() if len(paragraphs) > 1 else []:
        key, sep, value = line.partition(": ")
        if sep:
            found[key] = f"{found[key]}, {value}" if key in found else value
    return found
