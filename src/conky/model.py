"""Asking a model: a provider page says how to reach it, and one HTTP call gets the answer."""

from __future__ import annotations

import os
import re
import shlex
import shutil
import socket
import subprocess
import tempfile
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import Any, TypedDict

from conky import arch, voice
from conky.cache import Cache, Mode, digest
from conky.page import NAME

TIMEOUT = 60
COMMAND_TIMEOUT = 120
APIS = arch.constant(
    ("chat", "command"),
    "provider shape",
    "conky.model.APIS",
    "slot.shape",
    "How a provider page says to reach a model.",
    doc="providers.md#the-wire-formats",
)
# The most tokens a `chat` provider may write when its page names no max_tokens.
MAX_TOKENS = 1024
ANTHROPIC_DEFAULT_MODEL = "claude-sonnet-5-5"
# No OpenAI model id has been verified, so a detected openai choice needs CONKY_MODEL.
OPENAI_DEFAULT_MODEL: str | None = None
# A page written before the `chat` shape named its wire format instead. It is read forward:
# its api becomes `chat`, its model gains the format as a prefix, and its url loses the path
# the format added, so it names the base the adapter adds that path to (decision 0077).
FORMER = {"anthropic": "/v1/messages", "openai": "/chat/completions"}
# The key the adapter is given for a page that names no secret: it will not call without one,
# and given none it would read the machine's own key from the environment.
NO_KEY = "none"
# What an agent program is told so that it answers as a model would: its own instructions
# are replaced, so the prompt is the only thing it reads.
PLAIN = voice.line("plain")
BUILTIN_COMMANDS: dict[str, list[str]] = arch.constant(
    {
        "claude": [
            "claude",
            "-p",
            "--tools",
            "",
            "--strict-mcp-config",
            "--disable-slash-commands",
            "--no-session-persistence",
            "--setting-sources",
            "",
            "--system-prompt",
            PLAIN,
        ],
        "codex": ["codex", "exec"],
    },
    "built-in command",
    "conky.model.BUILTIN_COMMANDS",
    "slot.command",
    "Programs a command provider can run with nothing set up.",
    doc="providers.md#command",
)
# The efforts the built-in claude program accepts, from the lightest to the heaviest.
ANTHROPIC_EFFORTS = ("low", "medium", "high", "xhigh", "max")
# What each built-in program takes: the option that names a model, the option that names an
# effort, and the efforts it accepts. A program with no entry for an option takes none.


class BuiltinOptions(TypedDict, total=False):
    """What one built-in program takes; a missing key means it takes none."""

    model: str
    effort: str
    efforts: tuple[str, ...]


BUILTIN_OPTIONS: dict[str, BuiltinOptions] = arch.constant(
    {
        "claude": {
            "model": "--model",
            "effort": "--effort",
            "efforts": ANTHROPIC_EFFORTS,
        },
        "codex": {},
    },
    "built-in option",
    "conky.model.BUILTIN_OPTIONS",
    "slot.command.option",
    "The options a built-in command takes for a model and an effort, and the efforts it accepts.",
    doc="providers.md#command",
)
EFFORT = re.compile(r"^[A-Za-z0-9][A-Za-z0-9-]*$")
PROVIDER_VARIABLE = "CONKY_PROVIDER"
MODEL_VARIABLE = "CONKY_MODEL"
KEY_VARIABLES = {"anthropic": "ANTHROPIC_API_KEY", "openai": "OPENAI_API_KEY"}
SECRET_PREFIX = "CONKY_SECRET_"
COMMAND_PREFIX = "CONKY_COMMAND_"
ASK_MODEL_VARIABLE = "CONKY_ASK_MODEL"
ASK_EFFORT_VARIABLE = "CONKY_ASK_EFFORT"
CHOICES = arch.constant(
    ("anthropic", "openai", "claude", "codex", "none"),
    "provider choice",
    "conky.model.CHOICES",
    "slot.choice",
    "The models detection can choose, and none.",
    doc="providers.md#detection",
)
TRIES = arch.constant(
    3,
    "provider tries",
    "conky.model.TRIES",
    "slot.tries",
    "How many times a provider is tried for a passing failure before the next is tried.",
    doc="providers.md#when-a-provider-fails",
)
WAITS = arch.constant(
    (2, 8),
    "provider wait",
    "conky.model.WAITS",
    "slot.tries",
    "Seconds to wait before each later try; the first extra wait is WAITS[0], the second WAITS[1].",
    doc="providers.md#when-a-provider-fails",
)
WAYS = (
    "set ANTHROPIC_API_KEY, set OPENAI_API_KEY with CONKY_MODEL, "
    "put claude or codex on the PATH, or write a provider page and name it"
)


class Probe(TypedDict):
    """The shape of PROBE."""

    variables: tuple[str, ...]
    programs: tuple[str, ...]
    address: tuple[str, str, int]
    host: str
    rooms: tuple[str, ...]


PROBE = arch.constant(
    Probe(
        variables=("ANTHROPIC_API_KEY", "OPENAI_API_KEY"),
        programs=("claude", "codex", "llm", "ollama"),
        address=("ollama", "127.0.0.1", 11434),
        host="CLAUDECODE",
        rooms=("bwrap", "docker", "podman"),
    ),
    "probe",
    "conky.model.PROBE",
    "slot.probe",
    "Everything the read-only look at this machine asks about, and nothing else.",
    doc="providers.md#what-conky-model-found",
)
PROBE_TIMEOUT = 0.3


@dataclass(frozen=True)
class Finding:
    """One thing the machine offers, and where Conky saw it."""

    what: str
    source: str


class ModelError(Exception):
    """A model could not be asked or did not answer; the message says what to do next.

    `passing` is true when the failure is the provider's own and may pass on retry:
    for a command, a non-zero exit or empty output; for `chat`, unreachable, a rate limit
    (429) or an overload (5xx). Everything else (a missing page, a bad secret, a bad request,
    a timeout, a program that cannot start) is not passing and is not retried.
    """

    def __init__(self, message: str, *, passing: bool = False) -> None:
        super().__init__(message)
        self.passing = passing


@dataclass(frozen=True)
class Provider:
    """How to reach a model: shape, optional base address, model name and optional secret name."""

    page: str
    api: str
    url: str | None
    model: str | None
    secret: str | None
    max_tokens: int | None
    command: str | None = None
    effort: str | None = None

    @property
    def name(self) -> str:
        """The model's name for the commit: the page's model, else the command's name."""
        return self.model or self.command or ""


@dataclass(frozen=True)
class Answer:
    """The text a model returned and, when the provider reported them, the token counts."""

    text: str
    tokens_in: int | None
    tokens_out: int | None
    cached: bool = False
    # The model a built-in program was told to answer with; None when the program's own was used.
    model: str | None = None
    # The effort a command or a `chat` provider was told; None when none was.
    effort: str | None = None
    # The prompt tokens a `chat` provider read from its own prompt cache and wrote to it;
    # None when it did not report them.
    cache_read: int | None = None
    cache_created: int | None = None


def _effort_fault(fields: dict[str, Any], levels: tuple[str, ...] | None) -> str | None:
    """Return `shape` when a page's effort is not one plain word, `levels` when it is not one of
    the levels accepted, else None."""
    if "effort" not in fields:
        return None
    effort = fields["effort"]
    if not (isinstance(effort, str) and EFFORT.match(effort)):
        return "shape"
    return "levels" if levels and effort not in levels else None


def forward(fields: dict[str, Any]) -> dict[str, Any]:
    """Return the fields of a provider page read forward into today's shape.

    A page of a former shape (FORMER) becomes a `chat` page; every other page is returned as it is.
    """
    api = fields.get("api")
    if api not in FORMER:
        return fields
    read = {**fields, "api": "chat"}
    url, name = fields.get("url"), fields.get("model")
    if isinstance(url, str):
        read["url"] = url.removesuffix(FORMER[api])
    if isinstance(name, str) and name:
        read["model"] = f"{api}/{name}"
    return read


def check_provider(fields: dict[str, Any]) -> str | None:
    """Return what is wrong with the model and effort of a provider page, else None.

    A page with no `api` is not a provider page and is never checked. A `chat` page is checked
    for its model, when present, and its effort, one plain word; it needs its model only when
    asked. A command page is checked for its model and effort, and a built-in program's effort
    for being one it accepts.
    """
    fields = forward(fields)
    api = fields.get("api")
    model = fields.get("model")
    if api == "chat":
        if "model" in fields and not (isinstance(model, str) and model):
            return voice.line("model-chat")
        return voice.line("effort-shape") if _effort_fault(fields, None) else None
    if api != "command":
        return None
    if "model" in fields and not (isinstance(model, str) and model):
        return voice.line("model-shape")
    command = fields.get("command")
    levels = None
    if isinstance(command, str):
        levels = BUILTIN_OPTIONS.get(command, {}).get("efforts")
    fault = _effort_fault(fields, levels)
    if fault == "levels":
        return voice.line("effort-levels", command=command, levels=", ".join(levels or ()))
    return voice.line("effort-shape") if fault else None


@arch.law(
    "law.provider.page",
    "A provider is a page, and a secret is never written to a vault.",
    doc="../decisions/0019-providers-are-pages.md",
    roadmap="R4",
)
@arch.archetype(
    "kind.provider",
    "a person, or a character without a secret or a command",
    "A page naming `api`, `model`, `url`, `secret` or `command`.",
    doc="providers.md#the-provider-page",
    roadmap="R4",
)
@arch.change(
    "place.page.known",
    "Provider fields, a connector's screen and hands, a measure's value.",
    doc="providers.md#the-provider-page",
)
@arch.step(
    "flow.ask.model",
    6,
    "lane.runtime",
    "lane.history",
    "a missing or malformed provider page is a model refusal",
    refusal=True,
)
def provider(page: str, fields: dict[str, Any] | None) -> Provider:
    """Return the provider described by the fields of the page called page."""
    if fields is None:
        raise ModelError(
            f"provider page {page!r} does not exist: write it with api, model and secret"
        )

    def bad(why: str) -> ModelError:
        return ModelError(f"provider page {page!r} is malformed, {why}: correct that field")

    fields = forward(fields)
    api, url, model = fields.get("api"), fields.get("url"), fields.get("model")
    secret, limit = fields.get("secret"), fields.get("max_tokens")
    if api not in APIS:
        raise bad(f"api must be one of {', '.join(APIS)}")
    if api == "command":
        name = fields.get("command")
        if not (isinstance(name, str) and NAME.match(name)):
            raise bad("command must be the name of a program, never a command line")
        problem = check_provider(fields)
        if problem is not None:
            raise bad(problem)
        return Provider(page, api, None, model, None, None, name, fields.get("effort"))
    if url is not None and not (isinstance(url, str) and url.startswith(("http://", "https://"))):
        raise bad("url must be an http or https address, or left out")
    if not (isinstance(model, str) and model):
        raise bad("model must be the model's name, as in anthropic/claude-sonnet-5-5")
    if secret is not None and not (isinstance(secret, str) and NAME.match(secret)):
        raise bad("secret must be the name of a secret, not the secret itself")
    if limit is not None and not (
        isinstance(limit, int) and not isinstance(limit, bool) and limit > 0
    ):
        raise bad("max_tokens must be a positive whole number")
    problem = check_provider(fields)
    if problem is not None:
        raise bad(problem)
    return Provider(page, api, url, model, secret, limit, None, fields.get("effort"))


def _read(path: Path) -> str:
    """Return the trimmed text of a file beside the keys, or nothing when it is absent."""
    try:
        return path.read_text(encoding="utf-8").strip() if path.is_file() else ""
    except (OSError, UnicodeDecodeError) as exc:
        raise ModelError(
            f"cannot read {path.name} in the key directory ({type(exc).__name__}): "
            "make it a readable text file or delete it"
        ) from exc


@arch.change(
    "place.beside.secret",
    "Secrets, by name, from the environment or the key directory.",
    doc="providers.md#secrets",
    roadmap="R4",
)
@arch.step(
    "flow.ask.model",
    7,
    "lane.runtime",
    "lane.outside",
    "find the secret by name: the environment, then the key directory",
)
def find_secret(name: str, keys_dir: Path) -> str:
    """Return the secret name, from CONKY_SECRET_<NAME> or else <name>.secret in keys_dir."""
    variable = f"{SECRET_PREFIX}{name.upper()}"
    value = os.environ.get(variable, "").strip()
    if not value:
        value = _read(keys_dir / f"{name}.secret")
    if not value:
        raise ModelError(
            f"secret {name!r} not found: set {variable} or put it in {name}.secret "
            "in the key directory"
        )
    return value


@arch.change(
    "place.beside.command",
    "Command lines, from the environment or the key directory, never from a page.",
    doc="providers.md#command",
    roadmap="R26",
)
def find_command(
    name: str, keys_dir: Path, model: str | None, effort: str | None = None
) -> tuple[list[str], str | None]:
    """Return the argv for a command name and the model it is told, never through a shell.

    The order is the environment variable CONKY_COMMAND_<NAME>, then <name>.command in keys_dir,
    then the built-in argv when its program is on the PATH. A built-in is given the options its
    entry in BUILTIN_OPTIONS names: claude is told the model the page names, else
    ANTHROPIC_DEFAULT_MODEL, and the effort the page names. A configured command is run as
    written, so the model told is None.
    """
    variable = f"{COMMAND_PREFIX}{name.upper()}"
    text = os.environ.get(variable, "").strip()
    if not text:
        text = _read(keys_dir / f"{name}.command")
    try:
        argv = shlex.split(text)
    except ValueError as exc:
        raise ModelError(
            f"command {name!r} in {variable} or {name}.command cannot be split into words: "
            "correct its quoting"
        ) from exc
    if not argv and name in BUILTIN_COMMANDS and shutil.which(BUILTIN_COMMANDS[name][0]):
        argv, options, told = list(BUILTIN_COMMANDS[name]), BUILTIN_OPTIONS.get(name, {}), None
        if effort is not None and "effort" not in options:
            raise ModelError(
                f"command {name!r} takes no effort: remove effort from the page, or give the "
                f"program and its options in {variable}"
            )
        if "model" in options:
            told = model or ANTHROPIC_DEFAULT_MODEL
            argv += [options["model"], told]
        if effort is not None:
            argv += [options["effort"], effort]
        return argv, told
    if not argv:
        raise ModelError(
            f"command {name!r} is not set up: set {variable} to the program and its options, "
            f"or put them in {name}.command in the key directory"
        )
    return argv, None


def _run(found: Provider, argv: list[str], prompt: str, told: str | None) -> Answer:
    # The program is told, for this one process, the model and effort its page names.
    named = {ASK_MODEL_VARIABLE: found.model, ASK_EFFORT_VARIABLE: found.effort}
    env = {**os.environ, **{key: value for key, value in named.items() if value}}
    where = f"provider {found.page!r}"
    try:
        # A model sees its prompt and nothing else: the program starts in an empty folder, so
        # it finds no project files or instructions lying about.
        with tempfile.TemporaryDirectory(prefix="ask-") as room:
            done = subprocess.run(
                argv,
                input=prompt,
                capture_output=True,
                text=True,
                encoding="utf-8",
                timeout=COMMAND_TIMEOUT,
                check=False,
                cwd=room,
                env=env,
            )
    except FileNotFoundError as exc:
        raise ModelError(
            f"{where} cannot start {argv[0]!r}: install it or correct CONKY_COMMAND_"
            f"{(found.command or '').upper()}, then ask again"
        ) from exc
    except subprocess.TimeoutExpired as exc:
        raise ModelError(
            f"{where} gave no answer in {COMMAND_TIMEOUT} seconds: check that {argv[0]!r} "
            "runs without asking for input, then ask again"
        ) from exc
    except OSError as exc:
        raise ModelError(
            f"{where} cannot run {argv[0]!r} ({type(exc).__name__}): check the program "
            "and its permissions, then ask again"
        ) from exc
    if done.returncode != 0:
        detail = " ".join(done.stderr.split())[:200]
        raise ModelError(
            f"{where} exited with status {done.returncode}"
            f"{': ' + detail if detail else ''}: run {argv[0]!r} by hand to see why, "
            "then ask again",
            passing=True,
        )
    text = done.stdout.rstrip()
    if not text.strip():
        raise ModelError(
            f"{where} printed no answer: check that {argv[0]!r} writes its answer to "
            "standard output",
            passing=True,
        )
    return Answer(text, None, None, model=told, effort=found.effort)


@dataclass(frozen=True)
class Choice:
    """One model that detection found, with the secret it needs and why it was found."""

    provider: Provider
    secret: str | None
    why: str


@dataclass(frozen=True)
class Detected:
    """Every model the environment offers, in the order to try them, and what was skipped."""

    choices: list[Choice]
    notes: list[str]


@arch.law(
    "law.fallback.always",
    "Everything works with nothing configured, and rules stay strict.",
    doc="../decisions/0026-it-always-works.md",
    roadmap="R26",
)
@arch.part(
    "part.provider.detect",
    "layer.character",
    "The models the environment offers, in the order to try them.",
    doc="providers.md#detection",
    roadmap="R26",
)
@arch.change(
    "place.runtime.detect",
    "Choosing a model when none is named.",
    doc="providers.md#detection",
    roadmap="R26",
)
@arch.step(
    "flow.ask.model",
    11,
    "lane.runtime",
    "lane.outside",
    "no answer yet: detect CONKY_PROVIDER, keys, then claude, then codex",
)
def detect() -> Detected:
    """List the models to try, from the environment and the PATH alone, never from a vault.

    CONKY_PROVIDER, when it names one, goes first. Then come ANTHROPIC_API_KEY, OPENAI_API_KEY
    with a model, claude on the PATH and codex on the PATH. CONKY_PROVIDER=none lists nothing.
    """
    env = os.environ
    wanted = env.get(PROVIDER_VARIABLE, "").strip().lower()
    notes: list[str] = []
    if wanted == "none":
        return Detected([], ["CONKY_PROVIDER is none"])
    if wanted and wanted not in CHOICES:
        notes.append(
            f"CONKY_PROVIDER is {wanted!r}, which is ignored: use one of {', '.join(CHOICES)}"
        )
        wanted = ""
    override = env.get(MODEL_VARIABLE, "").strip()
    found: dict[str, Choice] = {}
    for kind, key_name, default in (
        ("anthropic", KEY_VARIABLES["anthropic"], ANTHROPIC_DEFAULT_MODEL),
        ("openai", KEY_VARIABLES["openai"], OPENAI_DEFAULT_MODEL),
    ):
        key = env.get(key_name, "").strip()
        if not key:
            continue
        name = override or default
        if not name:
            notes.append(f"{key_name} is set but no default model is known: set CONKY_MODEL")
            continue
        page, name = f"detected:{kind}", name if "/" in name else f"{kind}/{name}"
        found[kind] = Choice(
            Provider(page, "chat", None, name, None, None), key, f"{key_name} is set"
        )
    for program in BUILTIN_COMMANDS:
        if shutil.which(program):
            page = f"detected:{program}"
            provider_ = Provider(page, "command", None, None, None, None, program)
            found[program] = Choice(provider_, None, f"{program} is on the PATH")
    if wanted and wanted not in found:
        notes.append(f"CONKY_PROVIDER is {wanted} but it is not available: {_MISSING[wanted]}")
    order = ([wanted] if wanted in found else []) + [k for k in found if k != wanted]
    return Detected([found[k] for k in order], notes)


_MISSING = {
    "anthropic": "set ANTHROPIC_API_KEY",
    "openai": "set OPENAI_API_KEY and CONKY_MODEL",
    "claude": "put claude on the PATH",
    "codex": "put codex on the PATH",
}

PLAIN_LIMIT = 60


def plain_sentence(page: str, into: str, prompt: str) -> str:
    """Return the built-in sentence written when no model could answer the prompt."""
    words = prompt.split()
    asked = " ".join(words)
    if len(asked) > PLAIN_LIMIT:
        asked = asked[:PLAIN_LIMIT].rsplit(" ", 1)[0] + "..."
    return (
        f'No model was around to answer "{asked}", so {page} keeps this line in {into} '
        "until one is."
    )


def _adapter() -> Any:
    """Return LiteLLM, imported on the first call so that a run with no `chat` page never pays.

    The model list it ships is read from the package, not fetched, it reads no `.env` file (in
    its default mode it loads one from the working folder on import), and it prints no advice
    of its own: a failure reaches the record only as a `model:` reason.
    """
    os.environ.setdefault("LITELLM_LOCAL_MODEL_COST_MAP", "True")
    os.environ.setdefault("LITELLM_MODE", "PRODUCTION")
    import litellm

    litellm.suppress_debug_info = True
    return litellm


def _takes_effort(litellm: Any, name: str) -> bool:
    """Return whether the adapter can carry an effort to the model called name."""
    try:
        model, family, _, _ = litellm.get_llm_provider(name)
        taken = litellm.get_supported_openai_params(model=model, custom_llm_provider=family)
    except Exception:  # an unknown family is the call's own failure, reported there
        return False
    return "reasoning_effort" in (taken or ())


def chat_arguments(found: Provider, secret: str | None, prompt: str, effort: bool) -> dict:
    """Return the arguments of the one streamed call a `chat` provider makes through LiteLLM.

    The prompt is one user message. For an Anthropic model, reached directly or through
    OpenRouter, the prompt is marked with `cache_control` so its stable start is read from the
    provider's cache on the next call; other families cache by themselves and are sent it
    plain. The effort goes as `reasoning_effort` when `effort` says the model takes one.
    LiteLLM never retries: `ask` has the one retry rule.
    """
    name = found.model or ""
    content: Any = prompt
    family, _, rest = name.partition("/")
    if family == "anthropic" or rest.startswith("anthropic/") or name.startswith("claude"):
        content = [{"type": "text", "text": prompt, "cache_control": {"type": "ephemeral"}}]
    arguments: dict[str, Any] = {
        "model": name,
        "messages": [{"role": "user", "content": content}],
        "max_tokens": found.max_tokens or MAX_TOKENS,
        "stream": True,
        "stream_options": {"include_usage": True},
        "api_key": secret or NO_KEY,
        "timeout": TIMEOUT,
        "num_retries": 0,
        "max_retries": 0,
    }
    if found.url is not None:
        arguments["api_base"] = found.url
    if effort and found.effort is not None:
        arguments["reasoning_effort"] = found.effort
    return arguments


def _count(usage: Any, key: str) -> int | None:
    value = getattr(usage, key, None)
    return value if isinstance(value, int) and not isinstance(value, bool) else None


def _gather(stream: Any, effort: str | None) -> Answer:
    """Return the one answer a stream adds up to, with the usage its last piece reports."""
    parts: list[str] = []
    usage = None
    for piece in stream:
        if piece.choices and piece.choices[0].delta.content:
            parts.append(piece.choices[0].delta.content)
        usage = getattr(piece, "usage", None) or usage
    text = "".join(parts)
    if not text.strip():
        raise ValueError("no text")
    return Answer(
        text.strip(),
        _count(usage, "prompt_tokens"),
        _count(usage, "completion_tokens"),
        effort=effort,
        cache_read=_count(usage, "cache_read_input_tokens"),
        cache_created=_count(usage, "cache_creation_input_tokens"),
    )


def _cause(exc: BaseException) -> BaseException | None:
    """Return the first operating system error under exc, else None."""
    seen: BaseException | None = exc
    while seen is not None:
        if isinstance(seen, OSError):
            return seen
        seen = seen.__cause__ or seen.__context__
    return None


def _chat(found: Provider, secret: str | None, prompt: str) -> Answer:
    """Ask a `chat` provider once and map the adapter's failures to conky's (decision 0069)."""
    where = f"provider {found.page!r}"
    litellm = _adapter()
    effort = found.effort is not None and _takes_effort(litellm, found.model or "")
    told = found.effort if effort else None
    try:
        return _gather(litellm.completion(**chat_arguments(found, secret, prompt, effort)), told)
    except litellm.Timeout as exc:
        # A timeout has already cost its whole wait, so it is not passing.
        raise ModelError(
            f"{where} gave no answer in {TIMEOUT} seconds: check its url and the network, "
            "then ask again"
        ) from exc
    except litellm.APIConnectionError as exc:
        raise ModelError(
            f"cannot reach {where}: check its url and the network, then ask again",
            passing=True,
        ) from exc
    except (KeyError, IndexError, TypeError, AttributeError, ValueError) as exc:
        raise ModelError(
            f"{where} sent no answer text: check that its model and url name a chat model"
        ) from exc
    except Exception as exc:
        if not type(exc).__module__.startswith("litellm"):
            raise
        # The adapter reports a refused connection or a lost one as a server error; the cause
        # under it says which it was.
        cause = _cause(exc)
        if isinstance(cause, TimeoutError):
            raise ModelError(
                f"{where} gave no answer in {TIMEOUT} seconds: check its url and the network, "
                "then ask again"
            ) from exc
        if isinstance(cause, OSError):
            raise ModelError(
                f"cannot reach {where} ({type(cause).__name__}): check its url and the network, "
                "then ask again",
                passing=True,
            ) from exc
        # Every other failure the adapter reports carries the status the service answered.
        code = getattr(exc, "status_code", None)
        passing = isinstance(code, int) and (code == 429 or code >= 500)
        raise ModelError(
            f"{where} answered HTTP {code}: check its model, url and secret, then ask again",
            passing=passing,
        ) from exc


@arch.step(
    "flow.ask.model",
    9,
    "lane.runtime",
    "lane.provider",
    "one call, with up to TRIES retries for a passing failure",
)
def ask(found: Provider, secret: str | None, prompt: str, keys_dir: Path) -> Answer:
    """Send prompt to the provider; for a passing failure it is retried up to TRIES times."""
    if found.command is not None:
        argv, told = find_command(found.command, keys_dir, found.model, found.effort)
        return _run(found, argv, prompt, told)
    return _chat(found, secret, prompt)


def moment_key(found: Provider, prompt: str, cause: str) -> str:
    """Return the cache key of one question put in one moment.

    It is the hash of the provider's shape, its base address or command name, its model, the most
    tokens it may write, its effort when it names one, the whole prompt as sent and the event
    that caused the question. The same words asked after a new event have another key, so a
    character answers afresh.
    """
    limit = found.max_tokens or (MAX_TOKENS if found.api == "chat" else None)
    # The effort joins the key only when there is one, so every key of a page without it stays.
    effort = [found.effort] if found.effort else []
    return digest(
        "answer",
        found.api,
        found.url or "",
        found.command or "",
        found.model or "",
        str(limit or ""),
        prompt,
        cause,
        *effort,
    )


@arch.step(
    "flow.ask.model",
    8,
    "lane.runtime",
    "lane.outside",
    "look up the cache by the question and its moment, a hit skips the call",
)
def ask_once(
    cache: Cache,
    found: Provider,
    secret: Callable[[], str | None],
    prompt: str,
    keys_dir: Path,
    cause: str,
) -> Answer | None:
    """Return the cached answer to this question in this moment, else ask the provider and keep it.

    Returns None when the cache is in mode `only` and holds no answer: no provider is called.
    The secret is looked up only when the provider is called. A failed call is never kept.
    """
    key = moment_key(found, prompt, cause)
    kept = cache.get(key)
    if isinstance(kept, dict) and isinstance(kept.get("text"), str) and kept["text"].strip():
        told, effort = kept.get("model"), kept.get("effort")
        return Answer(
            kept["text"],
            None,
            None,
            cached=True,
            model=told if isinstance(told, str) else None,
            effort=effort if isinstance(effort, str) else None,
        )
    if cache.mode == Mode.ONLY:
        return None
    reply = ask(found, secret(), prompt, keys_dir)
    cache.put(key, {"text": reply.text, "model": reply.model, "effort": reply.effort})
    return reply


def _answers(host: str, port: int) -> bool:
    try:
        socket.create_connection((host, port), PROBE_TIMEOUT).close()
    except OSError:
        return False
    return True


def probe(answers: Callable[[str, int], bool] | None = None) -> list[Finding]:
    """Say what this machine offers: names only, never a value, nothing started or sent.

    It reads whether a variable is set, whether a program is on the PATH, and whether one local
    address answers. `answers` is that one question, so a test can stand in for the network.
    """
    ask = answers or _answers
    env = os.environ
    found = [
        Finding(f"{name} is set", "the environment, by name")
        for name in PROBE["variables"]
        if env.get(name, "").strip()
    ]
    found += [
        Finding(f"{name} is on the PATH", "PATH")
        for name in (*PROBE["programs"], *PROBE["rooms"])
        if shutil.which(name)
    ]
    who, host, port = PROBE["address"]
    if ask(host, port):
        found.append(Finding(f"{who} answers on {host}:{port}", f"the address {host}:{port}"))
    if env.get(PROBE["host"], "").strip():
        found.append(
            Finding("this session is hosted by Claude Code", f"{PROBE['host']} in the environment")
        )
    return found
