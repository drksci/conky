"""The vault: a Git repository whose commits are the events and whose files are the pages."""

from __future__ import annotations

import bisect
import copy
import hashlib
import json
import time
from collections.abc import Callable
from dataclasses import dataclass, field
from datetime import UTC, datetime
from enum import StrEnum
from functools import cache
from pathlib import Path
from typing import Any

import yaml

from conky import answer, arch, git, model, theatre, voice
from conky.cache import Cache
from conky.errors import BadInput, VerifyFailed
from conky.page import (
    BUDGET,
    EMBED,
    MEMBERS,
    NAME,
    RELATIONS,
    SHOWS,
    Page,
    ShapeError,
    Terms,
    above,
    apply,
    check_name,
    check_theatre,
    embedded,
    given,
    links,
    parse,
    resolve,
    resolve_text,
    serialize,
    spaces,
    unshown,
)
from conky.rules import RuleError, concerns, evaluate, holds, missing, says

MAX_DEPTH = 12
KINDS = arch.constant(
    ("write", "refused"),
    "event kind",
    "conky.vault.KINDS",
    "slot.event",
    "What an event is: a write or a refusal.",
    doc="vault.md#commits",
)
CACHE_HIT = "hit"
UNLIMITED = 1_000_000


@arch.slot("slot.trailer", "trailer", "A key of a commit's trailer block.", doc="vault.md#commits")
class Trailer(StrEnum):
    """The keys of a commit's trailer block."""

    KIND = "Kind"
    PAGE = "Page"
    CAUSE = "Cause"
    REASON = "Reason"
    ATTEMPT = "Attempt"
    BODY_BYTES = "Body-Bytes"
    FROM = "From"
    MODEL = "Model"
    MODEL_NAME = "Model-Name"
    EFFORT = "Effort"
    TOKENS_IN = "Tokens-In"
    TOKENS_OUT = "Tokens-Out"
    CACHE_READ = "Cache-Read-Tokens"
    CACHE_CREATED = "Cache-Created-Tokens"
    READ = "Read"
    CACHE = "Cache"
    BUDGET = "Budget"


@arch.slot(
    "slot.refusal",
    "refusal",
    "The word a refusal's reason starts with.",
    doc="rules.md#refusals",
)
class Refusal(StrEnum):
    """The word a refusal's reason starts with, saying which law refused."""

    CYCLE = "cycle"
    SHAPE = "shape"
    RULE = "rule"
    WATCH = "watch"
    MODEL = "model"
    LIMIT = "limit"


_CYCLE = f"{Refusal.CYCLE}: reactions nested deeper than {MAX_DEPTH}"


def _mark(prompt: str, answer: str | None) -> str:
    """Return the digest that settles a question: its resolved prompt and the answer it got."""
    return hashlib.sha256(f"{prompt}\0{answer or ''}".encode()).hexdigest()


_TURNED_AWAY = (f"{Refusal.RULE}:", f"{Refusal.SHAPE}:")


def _turned_away(result: Result) -> Result | None:
    """Return the first write of an answer refused for a rule or for its shape, or None."""
    for found in (result, *(each for _, each in result.pages)):
        if not found.ok and (found.reason or "").startswith(_TURNED_AWAY):
            return found
    return None


def _joined(kept: list[Any], added: list[Any]) -> list[Any]:
    """Return the rules kept, then each added entry that is not already among them."""
    rules = list(kept)
    for entry in added:
        if entry not in rules:
            rules.append(entry)
    return rules


def _size(page: Page) -> int:
    """Return the byte length of the page as serialised."""
    return len(serialize(page).encode("utf-8"))


def _compact(value: Any) -> str:
    """Return value as compact JSON on one line."""
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


# How recent a file's time may be, against the moment its page was kept, before its stat is not
# trusted and its text is compared. A file system may store times truncated to two seconds (FAT)
# and the kernel stamps a file from a clock a tick behind the one Python reads, so a file written
# after a page was kept can carry a time up to this much before that moment. Git's index has the
# same problem and the same answer, "racy Git" (Documentation/technical/racy-git.txt).
RACY_NS = 2_000_000_000


def _stamp(stat: Any) -> tuple[int, int, int, int, int]:
    """Return what a file's stat says of its content, as Git's index keeps it."""
    return (stat.st_mtime_ns, stat.st_ctime_ns, stat.st_size, stat.st_ino, stat.st_dev)


@dataclass(frozen=True)
class _Kept:
    """A page file as last seen: its stat, its text, the page parsed from it, and when."""

    stamp: tuple[int, int, int, int, int]
    text: str
    page: Page
    at: int

    def racy(self) -> bool:
        """Whether the file's times are too close to `at` for its stat to be trusted."""
        return max(self.stamp[0], self.stamp[1]) + RACY_NS > self.at


# Commits read back at first when the tally has fallen behind, and the most before it is read anew.
CATCH_UP = 8
CATCH_UP_MOST = 512


@dataclass
class _Tally:
    """The asks and budget writes of the history, read up to the commit `tip`, by page.

    Each commit read takes the next number. `asks` holds, for each page, the numbers of the
    commits that spent one of its asks; `refills` the number of the last commit that wrote a
    budget and names the page on a line of its message. Derived data, never the truth.
    """

    tip: str = ""
    read: int = 0
    asks: dict[str, list[int]] = field(default_factory=dict)
    refills: dict[str, int] = field(default_factory=dict)

    def add(self, message: str) -> None:
        """Count one commit, the next after `tip`, from its message."""
        number = self.read
        self.read += 1
        found = git.trailers(message)
        if Trailer.BUDGET in found:
            prefix = f"{Trailer.PAGE}: "
            for line in message.split("\n"):
                if line.startswith(prefix):
                    self.refills[line[len(prefix) :]] = number
        elif Trailer.CACHE not in found and found.get(Trailer.MODEL, "none") != "none":
            page = found.get(Trailer.PAGE)
            if page is not None:
                self.asks.setdefault(page, []).append(number)

    def count(self, name: str, holder: str) -> int:
        """Return the asks `name` has spent since a budget write of `name` or `holder`."""
        since = max(self.refills.get(name, -1), self.refills.get(holder, -1))
        spent = self.asks.get(name, [])
        return len(spent) - bisect.bisect_right(spent, since)


@dataclass(frozen=True)
class Result:
    """The outcome of a write: whether it held, the commit id, and why not."""

    ok: bool
    id: str
    reason: str | None = None
    plain: bool = False
    pages: tuple[tuple[str, Result], ...] = ()


@dataclass(frozen=True)
class Ask:
    """One question to a model, as a watch entry or the command line puts it."""

    prompt: str
    into: str | None = None
    writes: str | None = None
    provider: str | None = None
    otherwise: str | None = None

    @property
    def marker(self) -> str:
        """The field that records which prompt got an answer."""
        return f"{self.into or 'writes'}_asked"


@arch.part(
    "part.vault",
    "layer.history",
    "A Git repository whose commits are the history.",
    doc="vault.md#layout",
)
class Vault:
    """A Git repository of pages, with public keys tracked and private keys kept elsewhere."""

    def __init__(
        self, path: str | Path, keys_dir: str | Path | None = None, cache: Cache | None = None
    ) -> None:
        git.require_tools()
        self.path = Path(path)
        if not git.is_repository(self.path):
            raise BadInput(f"{self.path} is not a vault: create one with `conky init {self.path}`")
        self.pages_dir = self.path / "pages"
        self.signers = self.path / git.SIGNERS
        keys = Path(keys_dir) if keys_dir is not None else Path.home() / ".conky" / "keys"
        # Absolute once, here: ssh-keygen runs inside the key folder, so a relative path breaks.
        self.keys_dir = keys.absolute()
        self.cache = cache if cache is not None else Cache.open()
        # Derived data, never the truth: each page file's stat, text and parsed page as last seen.
        self._parsed: dict[Path, _Kept] = {}
        # Derived data, never the truth: the history's asks by page, read up to a commit.
        self._tally = _Tally()

    @classmethod
    def init(
        cls, path: str | Path, keys_dir: str | Path | None = None, cache: Cache | None = None
    ) -> Vault:
        """Create an empty vault at path and return it."""
        git.require_tools()
        if git.is_repository(Path(path)):
            raise BadInput(
                f"{path} is already a vault: use it as it is, or init a different folder"
            )
        git.init(Path(path))
        theatre.exclude(Path(path))
        return cls(path, keys_dir, cache)

    @arch.part(
        "part.read",
        "layer.history",
        "Return a page with its embeds resolved.",
        doc="cli.md#read",
    )
    def read(self, page: str) -> Page:
        """Return the page with its embeds resolved."""
        found = self._load(check_name(page))
        if found is None:
            raise BadInput(
                f"no page named {page!r}: write it with conky write {page} field=value "
                "--as <actor>, or see what exists with conky log"
            )
        # The kept pages are shared inside the vault; the caller gets its own copy to change.
        return copy.deepcopy(resolve(found, self._all()))

    @arch.law(
        "law.write.only",
        "State changes only through a write committed to the history.",
        doc="../decisions/0002-git-is-the-store.md",
    )
    @arch.part(
        "part.write",
        "layer.history",
        "Commit a change to a page, or commit its refusal.",
        doc="cli.md#write",
    )
    def write(
        self,
        page: str,
        set: dict[str, Any],
        body: str | None = None,
        *,
        actor: str,
        at: str,
        cause: str | None = None,
        bound: str | None = None,
    ) -> Result:
        """Write fields and body to a page, or record why the write was refused.

        A bound write may only make or change pages within the space `bound`: it cannot touch a
        page outside it, the space page itself, or give a page a secret or a command.
        """
        check_name(page)
        check_name(actor)
        try:
            _compact({"set": set, "body": body})
        except (TypeError, ValueError) as exc:
            raise BadInput(f"values must be plain JSON data: {exc}") from exc
        if self._dirty():
            raise BadInput(self._dirty_message())
        if bound is not None and page == bound:
            reason = f"{Refusal.LIMIT}: page {page} is the space this write is bound to, so it "
            reason += "cannot change it: use another page name"
            return self._refuse(page, dict(set), body, actor, at, cause, reason, 0)
        return self._write(page, dict(set), body, actor, at, cause, 0, bound=bound)

    def ask(
        self,
        page: str,
        into: str | None = None,
        *,
        writes: str | None = None,
        provider: str | None = None,
        prompt: str,
        actor: str,
        at: str,
        cause: str | None = None,
    ) -> Result:
        """Ask a model once and write the answer to a field of the page, or record why not.

        With `writes` the answer may also hold pages, which are written by the actor into that
        space and listed in the result. With no provider page the model is detected from the
        environment and the PATH.
        """
        check_name(page)
        check_name(actor)
        if provider is not None:
            check_name(provider)
        if writes is not None:
            check_name(writes)
        if not into and writes is None:
            raise BadInput(
                "give a field to write the answer to, a space to write pages into, or both"
            )
        if self._dirty():
            raise BadInput(self._dirty_message())
        ask = Ask(prompt, into or None, writes, provider)
        return self._ask(page, ask, actor, at, cause, 0, skip_settled=False)

    @arch.data(
        "data.stream",
        "The Git history, the one stream every vault already has, read oldest first.",
        doc="vault.md#commits",
    )
    def log(self) -> list[str]:
        """Return the history oldest first, one line per commit."""
        if not self._has_commits():
            return []
        out = git.run(
            ["log", "--reverse", "--format=%x1e%h%x1f%at%x1f%an%x1f%B", "main"], self.path
        )
        lines = []
        for record in out.split("\x1e")[1:]:
            short, stamp, actor, message = record.split("\x1f", 3)
            at = datetime.fromtimestamp(int(stamp), UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
            found = git.trailers(message)
            detail = found.get(Trailer.REASON) or (
                f"cause {found[Trailer.CAUSE][:7]}" if Trailer.CAUSE in found else ""
            )
            if Trailer.MODEL in found:
                detail = f"{detail} model {found[Trailer.MODEL]}".strip()
            if Trailer.READ in found:
                detail = f"{detail} read {found[Trailer.READ]}".strip()
            if Trailer.FROM in found:
                detail = f"{detail} from {found[Trailer.FROM]}".strip()
            fields = [
                short,
                at,
                actor,
                found.get(Trailer.KIND, "-"),
                found.get(Trailer.PAGE, "-"),
                detail,
            ]
            lines.append(" ".join(fields).rstrip())
        return lines

    @arch.law(
        "law.page.commit",
        "Pages are the committed files, and a stray edit is refused or discarded.",
        doc="vault.md#what-verify-checks",
    )
    @arch.change(
        "place.runtime.verify",
        "Checking the history, never changing it.",
        doc="vault.md#what-verify-checks",
    )
    def verify(self) -> None:
        """Raise VerifyFailed naming the first problem in the tree, the objects or the history."""
        self._check_theatre_file()
        if self._dirty():
            raise VerifyFailed(self._dirty_message())
        if bad := self._unreadable():
            raise VerifyFailed(bad[0])
        try:
            git.run(["fsck", "--strict"], self.path)
        except BadInput as exc:
            raise VerifyFailed(f"{exc}: restore the vault from another clone") from exc
        if not self._has_commits():
            return
        files = self._changed_files()
        fmt = "%x1e%H%x1f%G?%x1f%GS%x1f%an%x1f%B"
        out = git.log_in_ranges(fmt, "main", self.path)
        for record in out.split("\x1e")[1:]:
            commit, signature, signer, author, message = record.split("\x1f", 4)
            self._check_commit(commit[:7], signature, git.trailers(message), files[commit])
            if signer != f"{author}@conky":
                raise VerifyFailed(
                    f"commit {commit[:7]} names {author!r} but was signed as {signer!r}: a name "
                    "cannot be borrowed, so restore the vault from another clone"
                )
            if git.SIGNERS in files[commit]:
                self._check_signers(commit)

    @arch.change(
        "place.runtime.rebuild",
        "Restoring the working tree from the history.",
        doc="vault.md#rebuild",
    )
    def rebuild(self) -> None:
        """Restore the working tree to the committed state, discarding stray changes."""
        if self._has_commits():
            git.run(["reset", "-q", "--hard", "main"], self.path)
        git.run(["clean", "-fdq", "--", "pages", "keys"], self.path)

    def _check_commit(
        self, short: str, signature: str, found: dict[str, str], files: list[str]
    ) -> None:
        if signature != "G":
            raise VerifyFailed(
                f"commit {short} has no good signature from a key in {git.SIGNERS} "
                f"(status {signature}): restore the vault from another clone"
            )
        kind = found.get(Trailer.KIND)
        if kind not in KINDS:
            raise VerifyFailed(
                f"commit {short} has no valid Kind trailer: it was not made by conky"
            )
        allowed = [
            f for f in files if f == git.SIGNERS or (kind == "write" and f.startswith("pages/"))
        ]
        if allowed != files:
            stray = next(f for f in files if f not in allowed)
            raise VerifyFailed(f"commit {short} ({kind}) changes {stray}, which a {kind} must not")

    @arch.law(
        "law.name.claimed",
        "A name is claimed by first use and signs only as itself: a commit is signed by the key "
        "of the name it carries, and the signers only grow.",
        doc="vault.md#what-verify-checks",
    )
    def _check_signers(self, commit: str) -> None:
        """Raise VerifyFailed unless a commit only appends lines for names not yet listed.

        A name is claimed by first use. Changing a key is a later step, not a quiet edit.
        """

        def lines(revision: str) -> list[str]:
            try:
                shown = git.run(["show", f"{revision}:{git.SIGNERS}"], self.path)
            except BadInput:
                return []
            return [line for line in shown.splitlines() if line.strip()]

        old, new = lines(f"{commit}^"), lines(commit)
        names = [line.split()[0] for line in old]
        added = [line.split()[0] for line in new[len(old) :]]
        if new[: len(old)] != old or len(set(added)) != len(added) or set(added) & set(names):
            raise VerifyFailed(
                f"commit {commit[:7]} changes or removes a line of {git.SIGNERS}, or lists a name "
                "twice: a name is claimed by first use and its key cannot change, so restore the "
                "vault from another clone (changing a key is not built yet)"
            )

    def _changed_files(self) -> dict[str, list[str]]:
        out = git.run(["log", "--name-only", "--format=%x1e%H", "main"], self.path)
        changed = {}
        for record in out.split("\x1e")[1:]:
            commit, *names = record.split("\n")
            changed[commit] = [n for n in names if n]
        return changed

    def _check_theatre_file(self) -> None:
        """Refuse a vault whose history holds the settings file that belongs to one machine."""
        held = git.run(["ls-files", "--", theatre.FILE], self.path).strip()
        if not held and self._has_commits():
            held = git.run(["log", "-1", "--format=%h", "main", "--", theatre.FILE], self.path)
        if held.strip():
            raise VerifyFailed(
                f"{theatre.FILE} is in the history, and it holds settings for one machine: "
                f"remove it with `git rm --cached {theatre.FILE}` and rewrite the history "
                "without it, then keep it out with the local exclude list"
            )

    def _head(self) -> str:
        """Return the id of the latest event, or nothing in a vault with none."""
        return git.run(["rev-parse", "HEAD"], self.path).strip() if self._has_commits() else ""

    def _has_commits(self) -> bool:
        return bool(git.run(["branch", "--list", "main"], self.path).strip())

    def _dirty(self) -> bool:
        return bool(git.run(["status", "--porcelain"], self.path).strip())

    def _dirty_message(self) -> str:
        return (
            "the working tree has changes that were not made through conky: "
            f"run `conky --vault {self.path} rebuild` to discard them"
            + "".join(f"; {line}" for line in self._unreadable())
        )

    def _parse_file(self, path: Path) -> Page:
        """Return the page in a file, read again only when its stat changed or is too recent.

        The page returned is the kept one, shared with every other caller: it is a value and is
        never changed in place (`apply` builds a new page). A file whose stat matches the kept
        one is not read; one whose time is too close to when it was kept is compared by its
        text, Git's rule for a racily clean index entry.
        """
        stat = path.stat()
        kept = self._parsed.get(path)
        stamp = _stamp(stat)
        if kept is not None and kept.stamp == stamp and not kept.racy():
            return kept.page
        now = time.time_ns()
        text = path.read_text(encoding="utf-8")
        try:
            found = kept.page if kept is not None and kept.text == text else parse(text)
        except (BadInput, yaml.YAMLError) as exc:
            reason = str(exc).splitlines()[0] if str(exc) else "it cannot be read"
            raise BadInput(
                f"pages/{path.name} is not a page ({reason}): run `conky --vault {self.path} "
                f"rebuild` to discard a stray edit, or restore the file from the history"
            ) from exc
        self._parsed[path] = _Kept(stamp, text, found, now)
        return found

    def _keep(self, path: Path, text: str, content: Page) -> None:
        """Keep the page the vault has just written, so its own write is not parsed again."""
        now = time.time_ns()
        self._parsed[path] = _Kept(_stamp(path.stat()), text, content, now)

    def _load(self, name: str) -> Page | None:
        """Return a page, None if it has no file, or raise BadInput naming a bad file."""
        path = self.pages_dir / f"{name}.md"
        return self._parse_file(path) if path.exists() else None

    def _peek(self, name: str) -> Page | None:
        """Return a page, or None if it has no file or its file cannot be read."""
        try:
            return self._load(name)
        except BadInput:
            return None

    def _names(self) -> list[str]:
        """Return the names of the pages whose files can be read, in order."""
        return sorted(p.stem for p in self.pages_dir.glob("*.md") if self._peek(p.stem))

    def _all(self) -> dict[str, Page]:
        return {n: page for n in self._names() if (page := self._peek(n)) is not None}

    def _unreadable(self) -> list[str]:
        """Return a line for each page file that cannot be read, naming the file and why."""
        found = []
        for path in sorted(self.pages_dir.glob("*.md")):
            try:
                self._parse_file(path)
            except BadInput as exc:
                found.append(str(exc))
        return found

    @arch.law(
        "law.event.seal",
        "Every change is signed and says what caused it.",
        doc="vault.md#a-write",
    )
    @arch.part(
        "part.event",
        "layer.history",
        "A commit: one write or one refusal.",
        doc="vault.md#commits",
    )
    @arch.stage(
        "record",
        "stage.record.event",
        "Every stimulus and every action is an event, or a refusal.",
        doc="vault.md#commits",
    )
    @arch.change(
        "place.runtime.record",
        "Signing every event and recording every refusal.",
        doc="vault.md#commits",
    )
    def _record(
        self,
        kind: str,
        page: str,
        actor: str,
        at: str,
        cause: str | None,
        extra: list[tuple[str, str]],
        content: Page | None,
        note: str = "",
    ) -> str:
        """Make one signed commit; store content as the page file when it is given."""
        key, line = git.register(self.keys_dir, self.signers, actor)
        paths = []
        if line is not None:
            self.signers.parent.mkdir(exist_ok=True)
            with self.signers.open("a", encoding="utf-8") as handle:
                handle.write(line)
            paths.append(git.SIGNERS)
        if content is not None:
            self.pages_dir.mkdir(exist_ok=True)
            text = serialize(content)
            target = self.pages_dir / f"{page}.md"
            target.write_bytes(text.encode("utf-8"))
            self._keep(target, text, content)
            paths.append(f"pages/{page}.md")
        trailers = [(Trailer.KIND, kind), (Trailer.PAGE, page), *extra]
        if cause is not None:
            trailers.append((Trailer.CAUSE, cause))
        return git.commit(
            self.path,
            actor=actor,
            at=at,
            key=key,
            subject=f"{kind} {page}",
            trailers=trailers,
            paths=paths,
            body=note,
        )

    @arch.law(
        "law.refusal.record",
        "A refused write is recorded as an empty commit, never dropped.",
        doc="vault.md#a-refusal",
    )
    def _refuse(
        self,
        page: str,
        changes: dict[str, Any],
        body: str | None,
        actor: str,
        at: str,
        cause: str | None,
        reason: str,
        depth: int,
        asked: tuple[list[tuple[str, str]], str] = ([], ""),
    ) -> Result:
        extra: list[tuple[str, str]] = [
            (Trailer.REASON, " ".join(reason.split())),
            (Trailer.ATTEMPT, _compact(changes)),
        ]
        if body is not None:
            extra.append((Trailer.BODY_BYTES, str(len(body.encode("utf-8")))))
        extra += asked[0]
        refusal = Result(
            False, self._record("refused", page, actor, at, cause, extra, None, asked[1]), reason
        )
        self._tell(page, changes, actor, at, refusal, depth)
        return refusal

    @arch.change(
        "place.runtime.judge",
        "Judging rules, shape and limits before a write is kept.",
        doc="rules.md#refusals",
    )
    def _write(
        self,
        page: str,
        changes: dict[str, Any],
        body: str | None,
        actor: str,
        at: str,
        cause: str | None,
        depth: int,
        asked: tuple[list[tuple[str, str]], str] = ([], ""),
        bound: str | None = None,
    ) -> Result:
        def refuse(reason: str) -> Result:
            return self._refuse(page, changes, body, actor, at, cause, reason, depth, asked)

        if depth > MAX_DEPTH:
            return refuse(_CYCLE)
        if page in RELATIONS:
            return refuse(f"{Refusal.SHAPE}: {page} names a watch relation: use another page name")
        if unreadable := self._unreadable():
            return refuse(f"{Refusal.SHAPE}: {unreadable[0]}")
        before = self._load(page)
        applied = changes
        if bound is not None and BUDGET in changes:
            barred = voice.line("budget-bound", name=page, space=bound)
            return refuse(f"{Refusal.LIMIT}: {barred}")
        if bound is not None and page == bound:
            problem = self._bind(page, before, changes, body)
            if problem:
                return refuse(f"{Refusal.LIMIT}: {problem}")
            assert before is not None
            kept: dict[str, list[Any]] = {"rules": before.rules, "watch": before.watch}
            applied = {key: _joined(kept[key], changes[key]) for key in changes}
        try:
            result = apply(before or Page(), applied, body)
            check_theatre(page, result)
        except ShapeError as exc:
            return refuse(f"{Refusal.SHAPE}: {exc}")
        wrong = model.check_provider(result.fields)
        if wrong is not None:
            return refuse(f"{Refusal.SHAPE}: {wrong}")
        if SHOWS in changes:
            unscored = unshown(page, {**self._all(), page: result})
            if unscored:
                return refuse(f"{Refusal.SHAPE}: {unscored}")
        if (
            any("ask" in entry.get("each", {}) for entry in result.watch)
            and self._budget(page, result) is None
        ):
            asked_down = voice.line("each-watch-ask", space=page)
            return refuse(f"{Refusal.LIMIT}: {asked_down}")
        if bound is not None and page != bound:
            breach = self._breach(page, before, result, bound)
            if breach:
                return refuse(f"{Refusal.LIMIT}: {breach}")
        refused = self._rule_reason(page, result, before, actor) or self._each_reason(
            page, result, before, actor
        )
        if refused:
            reason, space = refused
            if space != page:
                asked = ([*asked[0], (Trailer.FROM, space)], asked[1])
            return self._refuse(page, changes, body, actor, at, cause, reason, depth, asked)
        if BUDGET in changes:
            asks = result.fields.get(BUDGET, {}).get("asks", "none")
            asked = ([*asked[0], (Trailer.BUDGET, str(asks))], asked[1])
        commit = self._record("write", page, actor, at, cause, asked[0], result, asked[1])
        self._react(page, result, commit, actor, at, depth)
        return Result(True, commit)

    def _above(
        self, name: str, within: Any, theatre: bool = True
    ) -> list[tuple[str, Page | None, int]]:
        """Return the spaces above a page, nearest first, as `page.above` orders them."""
        return above(name, within, self._load, theatre)

    def _inside(self, within: Any, space: str, who: str = "", theatre: bool = True) -> bool:
        """Return whether a `within` of the page `who` is space or lies within it.

        The page named `theatre`, when there is one, is a space every page but itself lies in;
        `theatre=False` leaves that out, so only the spaces a page names count.
        """
        return any(owner == space for owner, _, _ in self._above(who, within, theatre))

    @arch.law(
        "law.rule.who",
        "A rule sees who is acting, `event.by`, and can ask whether a page lies within a space.",
        doc="rules.md#who-may-write",
    )
    def _scope(self, name: str, page: Page, actor: str) -> dict[str, Any]:
        """Return what a rule reads for a page: its fields, its space, its size and its text.

        `event` is the write being judged: its commit does not exist yet, so `id` is empty.
        """
        return {
            "page": page.fields,
            "space": self._context(name, page.within),
            "size": _size(page),
            "text": page.body,
            "event": {"id": "", "kind": "write", "by": actor, "reason": ""},
            "asks": self._asks(name, page),
        }

    @arch.law(
        "law.rule.proven",
        "An `each` rule is tried on the pages already within when it is written, so it lands only "
        "if it can be evaluated and holds for them.",
        doc="rules.md#rules-and-spaces",
    )
    def _each_reason(
        self, name: str, page: Page, before: Page | None, actor: str
    ) -> tuple[str, str] | None:
        """Return the reason an `each` rule just added fails for a page already within it."""
        old = before.rules if before else []
        rules = [r["each"] for r in page.rules if isinstance(r, dict) and r not in old]
        if not rules:
            return None
        terms = Terms(self._all)
        for member in self._names():
            held = self._peek(member)
            if member == name or held is None or not self._inside(held.within, name, member):
                continue
            scope = self._scope(member, held, actor)
            for rule in rules:
                if not concerns(rule, scope):
                    continue
                try:
                    ok = holds(rule, scope, terms)
                    why = ""
                except RuleError:
                    ok, why = False, f"failed to evaluate: {missing([rule], scope)}"
                if not ok:
                    said = f"{rule} (from {name}) {why}" if why else _false(rule, name)
                    return f"{Refusal.RULE}: {said} for {member}, within it", name
        return None

    @arch.law(
        "law.reach.down",
        "A character writes only inside the space it was given, and creates nothing wider.",
        doc="../decisions/0029-autonomy-inside-limits-that-hold.md",
        roadmap="R29",
    )
    @arch.law(
        "law.runtime.fixed",
        "The runtime is not a page, so no character can change it.",
        doc="../decisions/0029-autonomy-inside-limits-that-hold.md",
    )
    @arch.change(
        "place.runtime.limit",
        "Enforcing the limits of an answer that is pages.",
        doc="rules.md#an-answer-that-is-pages",
        roadmap="R29",
    )
    def _breach(self, name: str, before: Page | None, page: Page, space: str) -> str | None:
        """Return the limit a page written within a space breaks, if any.

        The page must lie within the space before the write, when it exists, and after it.
        The space page itself is judged by `_bind`.

        When the page is in several spaces, it must lie within the target space through
        at least one of them.
        """
        if isinstance(page.within, list) and not any(
            self._inside(one, space, name, False) for one in page.within
        ):
            return voice.line("breach-several", name=name, space=space, within=repr(page.within))
        if not self._inside(page.within, space, name, False):
            return f"page {name} is not within space {space}: set within to it or a space inside it"
        if before is not None and not self._all_inside(before.within, space):
            return f"page {name} lies outside space {space}, so this write cannot change it"
        if "secret" in page.fields or "command" in page.fields:
            return (
                f"page {name} names a secret or a command, which a write bound to a space "
                "may not: leave that to the person who sets up the provider"
            )
        for entry in page.watch:
            target = entry.get("ask", {}).get("writes")
            if target is not None and not self._inside(target, space, theatre=False):
                return (
                    f"a watch entry of {name} writes into {target}, outside space {space}: "
                    f"name {space} or a space inside it"
                )
        return None

    def _all_inside(self, within: Any, space: str) -> bool:
        """Return whether a page has spaces and every one of them is space or lies within it."""
        return bool(spaces(within)) and all(
            self._inside(one, space, theatre=False) for one in spaces(within)
        )

    @arch.change(
        "place.runtime.bind",
        "Letting an answer give the space it writes into rules and reflexes, never asks.",
        doc="rules.md#an-answer-that-is-pages",
        roadmap="R39",
    )
    def _bind(
        self, name: str, before: Page | None, changes: dict[str, Any], body: str | None
    ) -> str | None:
        """Return why an answer may not write the space it writes into, or None when it may.

        What is allowed is `rules`, `watch` or both and nothing else: the entries are added to
        what the space has, never replacing it, and the write is judged like any other. An added
        watch entry is a reflex, a `set`: nothing meters an `ask` yet.
        """
        if before is None:
            return f"space {name} does not exist, so an answer cannot make it"
        if not set(changes) or not set(changes) <= {"rules", "watch"} or body is not None:
            return (
                f"page {name} is the space this answer writes into: an answer may add rules "
                "and watch entries to it and nothing else, so send only rules or watch lists "
                "and no body"
            )
        for key, value in changes.items():
            if not isinstance(value, list):
                return f"{key} for {name} must be a list of entries to add"
        for entry in changes.get("watch", []):
            if (
                isinstance(entry, dict)
                and "ask" in entry
                and self._budget(name, self._peek(name) or Page()) is None
            ):
                return (
                    f"a space can be given reflexes that ask only when the space has a "
                    f"budget to hand down: give {name} a budget, or use set instead of ask"
                )
        return None

    @arch.law(
        "law.context.down",
        "A space hands its fields down: the nearest space wins, the first listed wins a tie, "
        "and a rule reads them as `space`.",
        doc="rules.md#context-from-spaces",
        roadmap="R22",
    )
    def _context(self, name: str, within: Any) -> dict[str, Any]:
        """Return the fields of the spaces above a page, the nearest overriding the rest.

        At one distance the space reached first, which is the one listed first, overrides the
        later. A missing space is passed over; `_walk` is what refuses it.
        """
        context: dict[str, Any] = {}
        for owner, found, _ in reversed(self._above(name, within)):
            if found is not None and owner != name:
                context.update(found.fields)
        return context

    @arch.law(
        "law.rule.tighten",
        "A member adds a rule and cannot remove one or leave one behind.",
        doc="../decisions/0022-leaving-a-space-is-a-write-the-space-can-refuse.md",
        roadmap="R29",
    )
    def _rule_reason(
        self, name: str, page: Page, before: Page | None, actor: str
    ) -> tuple[str, str] | None:
        """Return the reason a rule refuses the page and the page the rule came from.

        The plain rules of the page and the `each` rules of every space above it are judged. A
        write that changes `within` is also judged by the `each` rules of the spaces the page
        was in before it.
        """
        scope = self._scope(name, page, actor)
        found = self._own(name, page, scope) or self._walk(name, page.within, scope)
        if found or before is None or before.within == page.within:
            return found
        stays = frozenset(owner for owner, _, _ in self._above(name, page.within))
        return self._walk(name, before.within, scope, stays)

    def _own(self, name: str, page: Page, scope: dict[str, Any]) -> tuple[str, str] | None:
        """Judge the plain rules of the page itself against scope."""
        terms = Terms(self._all)
        for rule in page.rules:
            if isinstance(rule, dict):
                continue
            try:
                held = holds(rule, scope, terms)
            except RuleError:
                why = missing([rule], scope)
                return f"{Refusal.RULE}: {rule} (from {name}) failed to evaluate: {why}", name
            if not held:
                return f"{Refusal.RULE}: {_false(rule, name)}", name
        return None

    @arch.part(
        "part.space",
        "layer.space",
        "A page that others lie within, handing down its rules, with leaving judged.",
        doc="rules.md#rules-and-spaces",
        roadmap="R29",
    )
    @arch.archetype(
        "kind.space",
        "a person or a character",
        "A page others name in `within`, with `rules`.",
        doc="rules.md#rules-and-spaces",
        roadmap="R29",
    )
    def _walk(
        self,
        name: str,
        within: Any,
        scope: dict[str, Any],
        skip: frozenset[str] = frozenset(),
    ) -> tuple[str, str] | None:
        """Judge the `each` rules of every space above a page that is within `within`.

        Each space is judged once, nearest first, whatever paths lead to it, and the spaces in
        skip are passed over. A space that does not exist, or a loop back to the page, is refused.
        """
        terms = Terms(self._all)
        for owner, space, _ in self._above(name, within):
            if owner == name:
                return f"{Refusal.RULE}: within chain loops back to {owner}", name
            if space is None:
                return f"{Refusal.RULE}: space {owner} does not exist", name
            if owner in skip:
                continue
            for entry in space.rules:
                if not isinstance(entry, dict):
                    continue
                rule = entry["each"]
                if not concerns(rule, scope):
                    continue
                try:
                    held = holds(rule, scope, terms)
                except RuleError:
                    why = missing([rule], scope)
                    return f"{Refusal.RULE}: {rule} (from {owner}) failed to evaluate: {why}", owner
                if not held:
                    return f"{Refusal.RULE}: {_false(rule, owner)}", owner
        return None

    def _notices(
        self, on: str, watcher: str, source: str, written: Page, linked: Callable[[], set[str]]
    ) -> bool:
        """Return whether a watch entry's `on` matches the page just written.

        `linked` gives the names the page just written links to, worked out once per reaction pass.
        """
        if on == "within":
            return source != watcher and self._inside(written.within, watcher, source)
        if on == "link":
            return source != watcher and watcher in linked()
        return on == source

    @arch.law(
        "law.pressure.notice",
        "Anything to be noticed is a pressure that triggers a reaction, not a wall.",
        doc="rules.md#measures",
        roadmap="R2",
    )
    @arch.law(
        "law.measure.watch",
        "A measure is a page watching itself, and its value is a recorded event.",
        doc="../decisions/0008-measures-are-self-watches.md",
        roadmap="R2",
    )
    @arch.law(
        "law.reflex.free",
        "Whatever follows from state is a reflex with no model call.",
        doc="../decisions/0007-inference-for-real-thinking.md",
    )
    @arch.part(
        "part.watch",
        "layer.reflex",
        "Name a page whose writes make this page react.",
        doc="rules.md#reactions",
    )
    @arch.archetype(
        "kind.character",
        "a person or a character",
        "Any page with `watch` entries or an `ask`.",
        doc="../decisions/0020-everything-is-somebody.md",
        roadmap="R4",
    )
    @arch.archetype(
        "kind.measure",
        "a person or a character",
        "A diary, a counter or any page with a self-watch.",
        doc="rules.md#measures",
        roadmap="R2",
    )
    @arch.stage(
        "stimulus",
        "stage.stimulus.page",
        "Every write, a reaction included, is the stimulus for the pages that watch it.",
        doc="rules.md#reactions",
    )
    @arch.stage(
        "notice",
        "stage.notice.watch",
        "`on` names the page and `when` must be the boolean true.",
        doc="rules.md#reactions",
    )
    @arch.stage(
        "notice",
        "stage.notice.relation",
        "`on: within` and `on: link` notice a write by its place or its links, not its name.",
        doc="rules.md#reactions",
    )
    @arch.stage(
        "notice",
        "stage.notice.pressure",
        "A second self-watch entry whose `when` reads the number crossing a threshold.",
        doc="rules.md#measures",
        roadmap="R2",
    )
    @arch.stage(
        "notice",
        "stage.notice.unchanged",
        "A reaction that leaves the page unchanged is not written.",
        doc="rules.md#reactions",
    )
    @arch.stage(
        "notice",
        "stage.notice.text",
        "`text` and `other_text` are the bodies of the watching page and of the page just "
        "written, so a watch can read what a page says.",
        doc="rules.md#variables-in-scope",
    )
    @arch.change(
        "place.runtime.react",
        "Running reactions after a write, depth first, bounded at 12.",
        doc="rules.md#reactions",
    )
    def _react(
        self, source: str, written: Page, commit: str, actor: str, at: str, depth: int
    ) -> None:
        terms = Terms(self._all)
        linked = cache(lambda: links(written, terms, source))
        for watcher in self._names():
            for entry, owner in self._reflexes(watcher):
                if self._notices(entry["on"], watcher, source, written, linked):
                    other = (written.fields, source, _size(written), written.body)
                    event = {"id": commit, "kind": "write", "by": actor, "reason": ""}
                    self._reaction(watcher, entry, other, event, at, depth, owner)

    @arch.part(
        "part.space.context",
        "layer.space",
        "A space handing down its fields, its words and its reflexes, and a page within several.",
        doc="rules.md#reactions-handed-down",
        roadmap="R22",
    )
    @arch.law(
        "law.reflex.down",
        "A space hands down reflexes: an `each` watch entry of a space is carried by every page "
        "within it, after the page's own, from the nearest space outward.",
        doc="../decisions/0056-a-space-hands-down-reactions.md",
        roadmap="R22",
    )
    def _reflexes(self, watcher: str) -> list[tuple[dict[str, Any], str | None]]:
        """Return the watch entries a page has, each with the space it came from, if any.

        The page's own entries come first, in the order written. The entries its spaces hand
        down follow, nearest space first, as `page.above` orders them, each space once however
        many paths lead to it. A space is not given its own entries, even through a loop.

        An `ask` entry from a space is handed down only to a page that has a budget, its own
        or the nearest space's above it, because nothing on the page would stop an unbudgeted
        ask from running.
        """
        current = self._peek(watcher) or Page()
        has_budget = self._budget(watcher, current) is not None
        found: list[tuple[dict[str, Any], str | None]] = [
            (entry, None) for entry in current.watch if "each" not in entry
        ]
        for owner, space, _ in self._above(watcher, current.within):
            if space is not None and owner != watcher:
                found += [
                    (e["each"], owner)
                    for e in space.watch
                    if "each" in e and ("ask" not in e["each"] or has_budget)
                ]
        return found

    @arch.law(
        "law.event.notice",
        "Every recorded event can be noticed by the pages in relation to it, and the entry "
        "says what picks it up: a reflex, a faculty or the character.",
        doc="../decisions/0039-an-event-can-be-noticed.md",
        roadmap="R38",
    )
    @arch.stage(
        "notice",
        "stage.notice.refusal",
        "`on: refusal` notices a refused write: the page refused, the page that tried it and "
        "the spaces the page lies within are told, and the entry reads `event.reason`.",
        doc="rules.md#noticing-a-refusal",
    )
    def _tell(
        self, page: str, changes: dict[str, Any], actor: str, at: str, refusal: Result, depth: int
    ) -> None:
        """Run the `on: refusal` entries of the pages that a refused write concerns.

        A page is told when the refused write was to it and it exists, when it was the actor,
        or when the page written lies within it, by its kept `within` or else the one the write
        attempted. A refusal recorded past the depth limit tells nobody, so a loop of refusals
        ends.
        """
        if depth > MAX_DEPTH:
            return
        kept = self._peek(page)
        place = kept.within if kept is not None else changes.get("within")
        other = (changes, page, 0, "")
        event = {
            "id": refusal.id,
            "kind": "refused",
            "by": actor,
            "reason": " ".join((refusal.reason or "").split()),
        }
        for watcher in self._names():
            told = (
                (watcher == page and kept is not None)
                or watcher == actor
                or self._inside(place, watcher, page)
            )
            for entry, owner in self._reflexes(watcher) if told else []:
                if entry["on"] == "refusal":
                    self._reaction(watcher, entry, other, event, at, depth, owner)

    def _reaction(
        self,
        watcher: str,
        entry: dict[str, Any],
        other: tuple[dict[str, Any], str, int, str],
        event: dict[str, Any],
        at: str,
        depth: int,
        owner: str | None = None,
    ) -> None:
        """Run one watch entry for what happened: judge `when`, then write `set` or ask.

        `owner` is the space that handed the entry down. Such an entry speaks only of pages that
        have the fields it reads off `page`, as an `each` rule does, and does nothing for the rest.
        """
        fields, name, size, text = other
        current = self._peek(watcher) or Page()
        scope = {
            "other": fields,
            "other_name": name,
            "page": current.fields,
            "space": self._context(watcher, current.within),
            "other_size": size,
            "size": _size(current),
            "other_text": text,
            "text": current.body,
            "event": event,
            "asks": self._asks(watcher, current),
        }
        if owner is not None and not all(
            concerns(e, scope) for e in (entry["when"], *entry.get("set", {}).values())
        ):
            return
        try:
            terms = Terms(self._all)
            if not holds(entry["when"], scope, terms):
                return
            changes = {k: evaluate(v, scope, terms) for k, v in entry.get("set", {}).items()}
            unchanged = serialize(apply(current, changes, None)) == serialize(current)
        except (RuleError, ShapeError) as exc:
            why = (
                str(exc)
                if isinstance(exc, ShapeError)
                else missing([entry["when"], *entry.get("set", {}).values()], scope)
            )
            home = f" from {owner}" if owner else ""
            failed = f"{Refusal.WATCH}: {entry['when']} (on {watcher}{home}) failed: {why}"
            self._refuse(watcher, {}, None, watcher, at, event["id"], failed, depth + 1)
            return
        if "ask" in entry:
            ask = Ask(**entry["ask"])
            self._ask(watcher, ask, watcher, at, event["id"], depth + 1, skip_settled=True)
        elif "codec" in entry:
            codec = entry["codec"]
            self._apply_codec(
                codec["from"],
                codec.get("to", watcher),
                codec.get("by"),
                watcher,
                at,
                depth + 1,
                cause=event["id"],
            )
        elif not unchanged:
            self._write(watcher, changes, None, watcher, at, event["id"], depth + 1)

    @arch.archetype(
        "kind.codec",
        "a person or a character writes it, a watch's codec reflex applies it",
        "`kind: codec` and `bindings`: which field of one page becomes which field of another.",
        doc="../decisions/0071-a-codec-turns-one-tree-into-another-by-reflex.md",
    )
    @arch.stage(
        "act",
        "stage.act.codec",
        "A codec reflex reads fields from a source page and writes them to a target page.",
        doc="../decisions/0071-a-codec-turns-one-tree-into-another-by-reflex.md",
    )
    def _apply_codec(
        self,
        source: str,
        target: str,
        codec_page: str | None,
        actor: str,
        at: str,
        depth: int,
        cause: str | None = None,
    ) -> None:
        """Read bindings from the codec page and source, write fields to target.

        The codec page is either named by `codec_page` or by the `kind: codec` page
        that is closest to the source in the spaces above it. Each binding's `from`
        pointer is read from the source page, and the value is written to the target
        page under the field named by `to`. Only bindings whose `from` value differs
        from what the target already has are written.

        The target write is caused by `cause`, the commit that triggered the codec
        reflex, so the history shows which source change drove each codec write.
        """
        source_page = self._peek(source)
        target_page = self._peek(target) or Page()
        if source_page is None:
            return
        lookup: dict[str, Page] = {source: source_page, target: target_page}
        # Find the codec page: either named directly, or look for kind: codec above source
        codec_name = codec_page
        if codec_name is None:
            for owner, space, _ in self._above(source, source_page.within):
                if space is not None and space.fields.get("kind") == "codec":
                    codec_name = owner
                    break
        if codec_name is None:
            return
        codec_page_ = lookup.get(codec_name) or self._peek(codec_name)
        if codec_page_ is None:
            return
        bindings = codec_page_.fields.get("bindings", [])
        if not isinstance(bindings, list):
            return
        changes: dict[str, object] = {}
        for binding in bindings:
            if not isinstance(binding, dict):
                continue
            from_ptr = binding.get("from", "")
            to_field = binding.get("to", "")
            if not isinstance(from_ptr, str) or not isinstance(to_field, str):
                continue
            # Walk the JSON Pointer into the source page's fields
            # A JSON Pointer like /a/b/c walks fields['a']['b']['c']
            source_val: object = source_page.fields
            try:
                for segment in from_ptr.split("/")[1:]:
                    if isinstance(source_val, dict):
                        source_val = source_val[segment]
                    elif isinstance(source_val, list):
                        source_val = source_val[int(segment)]
                    else:
                        source_val = None
                        break
            except (KeyError, IndexError, ValueError, TypeError):
                continue
            # Only write when the value differs
            if target_page.fields.get(to_field) != source_val:
                changes[to_field] = source_val
        if not changes:
            return
        trailers_: list[tuple[str, str]] = []
        if source != target:
            trailers_.append((Trailer.READ, source))
        if codec_name is not None:
            trailers_.append((Trailer.FROM, codec_name))
        self._write(target, changes, None, actor, at, cause, depth + 1, (trailers_, ""))

    @arch.stage(
        "notice",
        "stage.notice.event",
        "A watch entry reads `event`, the id of the change it is reacting to, so a case "
        "can mark what it met.",
        doc="rules.md#variables-in-scope",
    )
    @arch.stage(
        "notice",
        "stage.notice.settled",
        "A question is settled only while its recorded answer is still in place; "
        "an overwritten answer is asked again.",
        doc="rules.md#asking-a-model",
    )
    @arch.stage(
        "think",
        "stage.think.retry",
        "An answer refused for a rule or its shape is asked again once, with the reason; a "
        "second refusal writes the entry's `otherwise` text or stops.",
        doc="rules.md#when-an-answer-is-refused",
    )
    @arch.stage(
        "think",
        "stage.think.ask",
        "A prompt whose embeds are resolved and recorded as `Read`.",
        doc="rules.md#asking-a-model",
        roadmap="R4",
    )
    @arch.stage(
        "think",
        "stage.think.provider",
        "A named page first, then detection, then a plain sentence.",
        doc="providers.md#when-no-model-answers",
        roadmap="R26",
    )
    def _ask(
        self,
        page: str,
        ask: Ask,
        actor: str,
        at: str,
        cause: str | None,
        depth: int,
        *,
        skip_settled: bool,
    ) -> Result | None:
        """Ask a model and write the answer to a field of page, always leaving a sentence there.

        The provider page, when one is named, is tried first and its failure is recorded as a
        refusal whose reason starts with `model:`. Then each detected model is tried in order,
        and when none answers a plain sentence is written. Returns None when the question is
        skipped because its answer is already recorded.

        When a rule or the shape of the answer, or of a page of it, is refused, the same prompt
        is sent once more with the reason after it, caused by the refusal. A second such refusal
        writes the entry's `otherwise` text when it has one and stops. Never more than that one
        retry, and a refusal for `limit`, `cycle` or `model` is not retried.
        """
        if depth > MAX_DEPTH:
            return self._refuse(page, {}, None, actor, at, cause, _CYCLE, depth)
        if unreadable := self._unreadable():
            reason = f"{Refusal.SHAPE}: {unreadable[0]}"
            return self._refuse(page, {}, None, actor, at, cause, reason, depth)
        pages = self._all()
        prompt = resolve_text(ask.prompt, pages, self._asks_left(pages))
        if ask.writes is not None:
            shown = any(
                (found.group(1), found.group(2)) == (ask.writes, MEMBERS)
                for found in EMBED.finditer(ask.prompt)
            )
            prompt = answer.instruction(page, ask.writes, shown) + prompt
        current = (self._peek(page) or Page()).fields
        if (
            skip_settled
            and (ask.into is None or ask.into in current)
            and current.get(ask.marker) == _mark(prompt, current.get(ask.into or ""))
        ):
            return None
        where = (page, actor, at, cause, depth)
        result = self._think(ask, pages, prompt, prompt, where, skip_settled)
        refused = None if result is None or result.plain else _turned_away(result)
        if refused is None:
            return result
        note = voice.told("retry", page=page, reason=_sentence(refused.reason))
        again = (page, actor, at, refused.id, depth)
        result = self._think(ask, pages, prompt, f"{prompt}\n\n{note}", again, False)
        refused = None if result is None or result.plain else _turned_away(result)
        if refused is None or ask.into is None or ask.otherwise is None:
            return result
        last = (page, actor, at, refused.id, depth)
        return self._plain(last, ask, pages, prompt, False)

    @arch.law(
        "law.budget.held",
        "A page may carry a budget of asks, counted from the history, and an ask past it is "
        "not made: a limit refusal is recorded instead, and writing the budget again refills it.",
        doc="../decisions/0058-a-budget-the-runtime-holds.md",
        roadmap="R17",
    )
    @arch.stage(
        "think",
        "stage.think.budget",
        "A page's asks are counted from the history, and an ask past its budget is refused for "
        "limit before any model is called.",
        doc="rules.md#a-budget",
        roadmap="R17",
    )
    @arch.change(
        "place.runtime.budget",
        "Counting a page's asks from the history and stopping the one past its budget.",
        doc="rules.md#a-budget",
        roadmap="R17",
    )
    def _budget(self, name: str, page: Page) -> tuple[str, int] | None:
        """Return the page that holds the budget a page lives under, and its asks, or None.

        A page's own `budget` wins. Without one it takes the budget of the nearest space above it
        that has one, by the order `page.above` gives and the theatre last. A space's budget is a
        default for each member, not a pool the members share.
        """
        if page.fields.get(BUDGET) is not None:
            return name, page.fields[BUDGET]["asks"]
        for owner, space, _ in self._above(name, page.within):
            if space is not None and owner != name and space.fields.get(BUDGET) is not None:
                return owner, space.fields[BUDGET]["asks"]
        return None

    def _count(self, name: str, holder: str) -> int:
        """Return the asks a page has made since the budget it lives under was last written.

        Read from the history alone, oldest first. An ask is a commit of the page, kept or
        refused, that records a model's answer and not a replay of one from the cache: an answer
        a rule refused is spent, and so is the ask repeated after it. A write that sets `budget`,
        on the page or on the space that holds the budget, starts the count again, whether or not
        the value changed.

        The commits are counted once each and kept in memory with the commit they were read to
        (decision 0079). When `main` has moved on from it, only the new commits are read; when
        it is not a descendant of that commit, the whole history is read again.
        """
        tip = git.run(["rev-parse", "main"], self.path).strip()
        if tip != self._tally.tip:
            self._tally = self._catch_up(self._tally, tip)
        return self._tally.count(name, holder)

    def _catch_up(self, tally: _Tally, tip: str) -> _Tally:
        """Return the tally read up to `tip`, reading only the commits after its own when it can.

        The new commits are read back from `tip`, a few at a time, until the tally's own commit
        is met along a line of single parents. A range such as `kept..tip` would do the same,
        but Git walks the whole history for it when the commits share one date. Anything else,
        a merge, a rewritten history or a long way back, reads the whole history again.
        """
        if tally.tip:
            want = CATCH_UP
            while want <= CATCH_UP_MOST:
                out = git.run(["log", f"-{want}", "--format=%x1e%H%x1f%P%x1f%B", tip], self.path)
                records = [r.split("\x1f", 2) for r in out.split("\x1e")[1:]]
                ids = [r[0] for r in records]
                if tally.tip in ids:
                    new = records[: ids.index(tally.tip)]
                    if all(r[1] == older for r, older in zip(new, ids[1:], strict=False)):
                        for _, _, message in reversed(new):
                            tally.add(message)
                        tally.tip = tip
                        return tally
                    break
                if len(records) < want:
                    break
                want *= 4
        fresh = _Tally()
        out = git.run(["log", "--reverse", "--format=%x1e%B", tip], self.path)
        for message in out.split("\x1e")[1:]:
            fresh.add(message)
        fresh.tip = tip
        return fresh

    def _asks(self, name: str, page: Page) -> dict[str, int]:
        """Return `asks` as a rule reads it: what a page has spent and has left.

        Without a budget nothing is counted: `spent` is 0 and `left` is UNLIMITED.
        """
        held = self._budget(name, page) if self._has_commits() else None
        if held is None:
            return {"spent": 0, "left": UNLIMITED}
        spent = self._count(name, held[0])
        return {"spent": spent, "left": max(held[1] - spent, 0)}

    def _spent(self, name: str) -> str | None:
        """Return the limit reason when the page's budget is spent, or None when it may ask."""
        page = self._peek(name) or Page()
        held = self._budget(name, page)
        if held is None or self._count(name, held[0]) < held[1]:
            return None
        said = voice.line("budget-spent", page=name, asks=held[1], holder=held[0])
        return f"{Refusal.LIMIT}: {said}"

    def _asks_left(self, pages: dict[str, Page]) -> Callable[[str], str | None]:
        """Return a function that says what a page has left to ask, or None with no budget."""

        def left(name: str) -> str | None:
            target = pages.get(name)
            held = self._budget(name, target) if target is not None else None
            if held is None:
                return None
            gone = self._count(name, held[0])
            return voice.line("asks-left", left=max(held[1] - gone, 0), asks=held[1])

        return left

    def _try_provider(
        self,
        provider_page: str,
        provider_: model.Provider,
        secret: Callable[[], str | None],
        ask: Ask,
        pages: dict[str, Page],
        prompt: str,
        sent: str,
        where: tuple[str, str, str, str | None, int],
        moment: str,
    ) -> tuple[tuple[str, list[tuple[str, str]]] | None, Result | None]:
        """Try provider_ up to TRIES times for a passing failure.

        Returns (None, result) when one try answers, or (exc_info, None) with the failure
        details for the named provider case.
        """
        for try_no in range(1, model.TRIES + 1):
            try:
                reply = model.ask_once(self.cache, provider_, secret, sent, self.keys_dir, moment)
                if reply is not None:
                    return None, self._answered(provider_, reply, ask, pages, prompt, sent, where)
            except model.ModelError as exc:
                if not exc.passing or try_no == model.TRIES:
                    return (provider_page, [(Trailer.ATTEMPT, str(exc))]), None
                time.sleep(model.WAITS[min(try_no - 1, len(model.WAITS) - 1)])
        return (provider_page, [(Trailer.ATTEMPT, "all tries failed")]), None

    def _think(
        self,
        ask: Ask,
        pages: dict[str, Page],
        prompt: str,
        sent: str,
        where: tuple[str, str, str, str | None, int],
        skip_settled: bool,
    ) -> Result | None:
        """Put sent to the models in order and write what comes back, or a plain sentence.

        The question is settled by prompt, the digest of what the entry asked, so a retry that
        adds a note to sent still settles the entry's own prompt.

        A named provider page is tried first, with up to TRIES retries for a passing failure
        and one model refusal recorded after its last try if all fail. Then each detected
        provider is tried in order, also with retries but with no refusal recorded. When none
        answers a plain sentence is written.
        """
        page, actor, at, cause, depth = where
        spent = self._spent(page)
        if spent is not None:
            return self._refuse(page, {}, None, actor, at, cause, spent, depth)
        moment = cause or self._head()
        if ask.provider is not None:
            try:
                loaded = self._peek(ask.provider)
                found = model.provider(ask.provider, None if loaded is None else loaded.fields)

                def secret(found: model.Provider = found) -> str | None:
                    return model.find_secret(found.secret, self.keys_dir) if found.secret else None

                failed, result = self._try_provider(
                    ask.provider, found, secret, ask, pages, prompt, sent, where, moment
                )
                if result is not None:
                    return result
                if failed is not None:
                    self._refuse(
                        page,
                        {},
                        None,
                        actor,
                        at,
                        cause,
                        f"{Refusal.MODEL}: no model from {failed[0]} answered: "
                        f"{failed[1][0][1] if failed[1] else 'all tries failed'}",
                        depth,
                    )
            except model.ModelError as exc:
                told = f"{Refusal.MODEL}: {exc}"
                self._refuse(page, {}, None, actor, at, cause, told, depth)
        for choice in model.detect().choices:

            def kept_secret(choice: model.Choice = choice) -> str | None:
                return choice.secret

            _, result = self._try_provider(
                choice.provider.page,
                choice.provider,
                kept_secret,
                ask,
                pages,
                prompt,
                sent,
                where,
                moment,
            )
            if result is not None:
                return result
        return self._plain(where, ask, pages, prompt, skip_settled)

    @arch.stage(
        "act",
        "stage.act.field",
        "The answer is written to `into` by the asking page.",
        doc="rules.md#asking-a-model",
        roadmap="R4",
    )
    def _answered(
        self,
        found: model.Provider,
        reply: model.Answer,
        ask: Ask,
        pages: dict[str, Page],
        prompt: str,
        sent: str,
        where: tuple[str, str, str, str | None, int],
    ) -> Result:
        """Write a model's answer to the asking page, with the trailers that record it.

        When the entry may write pages, the answer is cut into plain text and page blocks. The
        text goes to `into`, and once that write has held each block is written in order as the
        actor, caused by the answer, one level deeper.
        """
        page, actor, at, cause, depth = where
        trailers = [(Trailer.MODEL, found.page), (Trailer.MODEL_NAME, reply.model or found.name)]
        if reply.effort is not None:
            trailers.append((Trailer.EFFORT, reply.effort))
        if reply.cached:
            trailers.append((Trailer.CACHE, CACHE_HIT))
        if reply.tokens_in is not None:
            trailers.append((Trailer.TOKENS_IN, str(reply.tokens_in)))
        if reply.tokens_out is not None:
            trailers.append((Trailer.TOKENS_OUT, str(reply.tokens_out)))
        if reply.cache_read is not None:
            trailers.append((Trailer.CACHE_READ, str(reply.cache_read)))
        if reply.cache_created is not None:
            trailers.append((Trailer.CACHE_CREATED, str(reply.cache_created)))
        read = embedded(ask.prompt, pages, self._asks_left(pages))
        trailers += [(Trailer.READ, name) for name in read]
        text, blocks = reply.text, []
        if ask.writes is not None:
            text, blocks = answer.split(reply.text)
        changes = {ask.marker: _mark(prompt, text if ask.into is not None else None)}
        if ask.into is not None:
            changes[ask.into] = text
        result = self._write(page, changes, None, actor, at, cause, depth, (trailers, sent))
        if not (result.ok and blocks and ask.writes is not None):
            return result
        landed = self._land(blocks, ask.writes, page, actor, at, result.id, depth + 1)
        return Result(True, result.id, pages=landed)

    @arch.law(
        "law.answer.pages",
        "An answer is pages, so a character can make notes, characters, spaces and rules.",
        doc="rules.md#an-answer-that-is-pages",
        roadmap="R29",
    )
    @arch.stage(
        "act",
        "stage.act.page",
        "Each page is a write by the asker inside the named space.",
        doc="rules.md#an-answer-that-is-pages",
        roadmap="R29",
    )
    @arch.judged(
        "check.character.organise",
        "State, after a live run, whether the single character organised itself "
        "in a way that helped the task or only looked busy.",
        "The vault's pages and its history: which pages it wrote, which rules "
        "and watch entries it added, and what each was caused by.",
        "1 hurt, 2 no effect, 3 helped, 4 helped and is worth keeping",
        checks=["law.answer.pages", "flow.ask.pages"],
    )
    def _land(
        self,
        blocks: list[answer.Block],
        space: str,
        asker: str,
        actor: str,
        at: str,
        cause: str,
        depth: int,
    ) -> tuple[tuple[str, Result], ...]:
        """Write each page block into space, in order. A bad block is one recorded refusal."""
        landed = []
        for block in blocks:
            name = block.name if NAME.match(block.name) else asker
            try:
                if block.problem is not None:
                    raise ShapeError(block.problem)
                changes, body = given(block.text)
            except ShapeError as exc:
                reason = f"{Refusal.SHAPE}: page block {block.name or '(no name)'}: {exc}"
                landed.append((name, self._refuse(name, {}, None, actor, at, cause, reason, depth)))
                continue
            landed.append(
                (name, self._write(name, changes, body, actor, at, cause, depth, bound=space))
            )
        return tuple(landed)

    @arch.change(
        "place.runtime.plain",
        "Writing a plain sentence when no model answers.",
        doc="providers.md#when-no-model-answers",
        roadmap="R26",
    )
    def _plain(
        self,
        where: tuple[str, str, str, str | None, int],
        ask: Ask,
        pages: dict[str, Page],
        prompt: str,
        skip_same: bool,
    ) -> Result | None:
        """Write a plain sentence because no model answered, and leave the question unsettled.

        The field `<into>_asked` is not written, so the next ask with a model asks for real.
        Returns None when a reaction would write the sentence the page already holds. An ask
        with no `into` has nowhere to put a sentence, so the failure is recorded as a refusal
        and no page is written.
        """
        page, actor, at, cause, depth = where
        if ask.into is None:
            reason = (
                f"{Refusal.MODEL}: no model answered, so no pages were written: "
                f"to give Conky one, {model.WAYS}"
            )
            return self._refuse(page, {}, None, actor, at, cause, reason, depth)
        if ask.otherwise is None:
            text = model.plain_sentence(page, ask.into, prompt)
        else:
            text = resolve_text(ask.otherwise, pages).strip()
        if skip_same and (self._peek(page) or Page()).fields.get(ask.into) == text:
            return None
        trailers = [(Trailer.MODEL, "none")] + [
            (Trailer.READ, name) for name in embedded(ask.prompt, pages, self._asks_left(pages))
        ]
        changes = {ask.into: text}
        result = self._write(page, changes, None, actor, at, cause, depth, (trailers, prompt))
        return Result(result.ok, result.id, result.reason, plain=True)


def _false(rule: str, owner: str) -> str:
    """Return what a refusal says of a rule that is false: its own words, or else the rule."""
    words = says(rule)
    return f"{words} (from {owner})" if words else f"{rule} (from {owner}) is false"


def _sentence(reason: str | None) -> str:
    """Return a refusal's reason on one line and ended, so a sentence can follow it."""
    text = " ".join((reason or "").split())
    return text if text.endswith((".", "!")) else f"{text}."
