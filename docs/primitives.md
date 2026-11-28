<div class="conky-hero">
<img class="mark" src="assets/conky-mark.png" alt="Conky" />
# The Complete Reference
<div class="tagline">A folder of plain documents that behaves like a living system.</div>
<div class="badge-row">
  <span class="badge green">6 layers</span>
  <span class="badge blue">30 chapters</span>
  <span class="badge purple">13,000+ lines</span>
  <span class="badge dark">Signed history</span>
</div>
</div>

Read the whole thing from the ground up: the Git store, pages and history, reflexes, spaces, characters, and the edge. Each layer sits on the one before.

<div class="conky-grid">
  <div class="conky-card"><h3><span class="emoji">🌍</span>Layer 1 — Git</h3><p>The vault, keys, signing, travel, assimilate.</p></div>
  <div class="conky-card"><h3><span class="emoji">📄</span>Layer 2 — Pages</h3><p>The write path, refusals, embeds, trailers.</p></div>
  <div class="conky-card"><h3><span class="emoji">⚡</span>Layer 3 — Reflexes</h3><p>CEL rules, watches, measures, handed-down.</p></div>
  <div class="conky-card"><h3><span class="emoji">📂</span>Layer 4 — Spaces</h3><p>within, the theatre, context in prompts.</p></div>
  <div class="conky-card"><h3><span class="emoji">🤖</span>Layer 5 — Characters</h3><p>providers, ask, budget, secrets, cache.</p></div>
  <div class="conky-card"><h3><span class="emoji">🔌</span>Layer 6 — The Edge</h3><p>connectors, CLI, export, demo, assimilate.</p></div>
</div>

---

# Conky: The Complete Reference

## Part I: Foundations

### Chapter 1: What This Is

Conky is a runtime for systems where characters perceive a world, make decisions, and act on them. Most agent frameworks are a mind with no body - a language model that has to think about every breath. Conky is the body. It handles the things that should happen automatically - enforcing rules, signing records, noticing changes - by reflex, the way breathing does. That leaves the mind free for the interesting part: being someone.

The name comes from Trailer Park Boys, where Conky is a ventriloquist dummy the characters treat as real. The parallel is intentional: the pages are the dummy, the characters that write them are the ventriloquists, and the runtime is nobody - it just holds the pages and enforces the rules.

### Chapter 2: The Architecture from the Code

The runtime has six layers. Each sits on the one before. These are not abstractions or design documents - they are what the code actually builds. Every part, every flow, every law is annotated in the source code itself.

1. Git. The repository, signed commits, clone, bundle, ssh-keygen, git fsck.
2. Pages and history. The page format, the write path, trailers, refusals.
3. Reflexes. CEL rules, reactions, the depth bound, measures, pressure.
4. Spaces. within, rules handed down, leaving judged.
5. Characters. Pages that ask a model, providers, answers that are pages.
6. The edge. The command line, presenters, connectors, demo, assimilate.

The stimulus-to-action chain has four stages: stimulus, notice, think, act. A write arrives (stimulus). Watchers notice it (notice). If no reflex can answer, a provider is asked (think). The answer is written (act). Each stage is a signed event.

### Chapter 3: The Four Ideas

Everything in Conky composes from four ideas. Every mechanism traces back to them.

1. Everything is a page. Rules, providers, spaces, measures, letters, characters - all are pages with fields. One format, one write path, one set of rules. A character that can write one page can write any of them. The reserved keys (within, rules, watch, budget, aka) are what the runtime reads; everything else belongs to the page author. There is no hidden state, no special type only the runtime can create.

2. The history is the truth. Every change - every write, every reaction, every model answer, every refusal - is a signed Git commit. Nothing is edited in place. Nothing is deleted without detection. The history is a complete, tamper-evident record. Anyone with the vault can replay the history and see exactly what happened, without calling a model. The Git repo is ordinary: clone it, log it, bundle it. Only the signing is Conky-specific.

3. Reflexes are free. A reflex is a watch entry with set. When a condition holds, the runtime evaluates a CEL expression and writes the result. No inference, no API call, no budget cost. The runtime never calls a model by itself. Only a page ask entry or a conky ask command does.

4. Thought costs. ask calls a model. Every ask is metered by a page budget. Past the budget, a limit refusal is recorded. The prompt, model name, and token counts are in the commit trailers. A cache hit means no model was called.


## Part II: Layer 1 - Git (The Store)

### Chapter 4: The Vault

A vault is a Git repository. Every change is a signed commit. The history is the truth.

conky init creates an empty vault. It sets up the Git repository with the correct branch name, hooks, and an empty keys/allowed_signers file. After init, the vault is an ordinary Git repo: you can add a remote, push to GitHub, clone it on another machine, and conky verify will check every seal.

Vault directory structure after init:

pages/ - Page files, one per page, named name.md.
keys/ - allowed_signers file listing public keys. Private keys never enter here.
.git/ - The Git repository. Plain git commands work on it.
marionette.md - Settings for this machine. Kept outside the Git history, never committed.

Only files under pages/ and keys/ are part of the vault state. Everything else - derived data like exports, connector state, or logs - lives beside the vault and can be deleted and rebuilt.

### Chapter 5: Commands (conky init, conky verify, conky rebuild, conky log)

conky init PATH creates a vault at PATH. It runs git init with the correct initial branch. It creates pages/ and keys/ directories. It writes a starter keys/allowed_signers file. It is the only way to start a vault.

conky verify checks the vault for consistency. It reads the latest commit and checks that pages/ and keys/ in the working tree match it exactly. It runs git fsck on every object. It reads every commit and checks that it is signed by a key in the allowed_signers file and that the signer matches the actor name in the commit. It checks that the trailers (Kind, Page, Cause, etc.) have the right shape. It checks that no private key material appears anywhere under the vault directory. Stops at the first problem.

conky rebuild restores the working tree from the committed state. It does git reset --hard to the latest commit, then removes untracked files under pages/ and keys/. Any hand edit or stray file is discarded. This is always safe because the committed state is the truth.

conky log prints the history, oldest first. One line per commit: commit id, date, actor, kind (write or refused), page name, and optional Cause (the commit that triggered this one). The same information that the Git log shows, filtered to page events.

### Chapter 6: Keys and Signing

Every author - a person, a reacting page, a connector - has an SSH key pair. The private key stays in the key directory (default ~/.conky/keys/). The public key is recorded in keys/allowed_signers by the first commit the author makes.

The signers list only grows. A name is claimed by first use and cannot be borrowed. A commit claiming to be by maya must be signed by the same key that first used maya. This prevents impersonation across vault copies. Verify checks this.

The key directory holds one file per key, named after the actor. The allowed_signers file is the standard Git SSH format: each line is PRINCIPAL, TYPE, KEY. conky verify reads this file and rejects commits whose signer is not listed or whose key does not match.

### Chapter 7: Travel (Clone, Bundle, Assimilate)

A vault moves by plain Git. git clone, git push, git bundle. On the other side, conky verify checks every seal using only the public keys in the vault. No private key is needed to read, verify, or audit a vault.

conky assimilate takes this further. It reads a stopped vault from a directory, a Git bundle file, or a URL. It clones it into a new folder, verifies it, reads every page, creates a new key for the newcomer, and carries on as a new actor. The first writes by the newcomer are listed in the assimilate output. Then reactions fire, and the vault continues running. No model is involved - this is the mechanical form of the resume test.

---

## Part III: Layer 2 - Pages and History

### Chapter 8: What a Page Is

A page is a file in pages/ named name.md. It has three parts: frontmatter (YAML between --- fences), body (Markdown text after the frontmatter), and name (the filename without .md). Everything in the system is a page. There is no other storage format.

The frontmatter contains fields and reserved keys. Fields are named values: strings, numbers (integers or floats), booleans, lists, or maps. Nested values are allowed: page.inventory.lemons is valid in an expression. Reserved keys are the ones the runtime reads: within (which space the page belongs to), rules (CEL conditions that must hold), watch (how the page reacts to other pages), budget (model call limit), and aka (phrases that count as linking to this page).

The body is every line after the frontmatter. It is shown to models in prompts. It can contain embeds (see Chapter 10). It can be any length; size is a rule a space sets. A page with no body has an empty body.

Pages are serialised deterministically. The same frontmatter keys in any order produce the same serialised bytes. This is essential for signing: the commit covers the exact bytes.

### Chapter 9: The Write Path

Every write goes through seven steps, in order. A failure at any step records a refusal and stops:

Step 1: Check the working tree. If any file under pages/ or keys/ differs from the last commit, the write is refused. This prevents data loss from hand edits or concurrent writers. Run conky rebuild to restore.

Step 2: Load and apply. The page is loaded from the working tree as it exists. The caller changes are applied in memory. The page is not written to disk yet.

Step 3: Judge plain rules. The page own rules (the rules: list in its frontmatter) are evaluated. All must return the boolean true. Any other result - false, an error, a non-boolean value - counts as false and refuses the write. A false rule records a refusal with reason rule and the rule text.

Step 4: Judge space rules. The each rules of every space above the page are evaluated, nearest first. An each rule on a space a page is within applies to that page. If the write changes the page within, the rules of the spaces the page is leaving are also judged. A false rule records a refusal with reason rule and the space name.

Step 5: Sign and commit. A signed Git commit is made. The commit message is empty (the trailers carry the meaning). The trailers record: Kind (write), Page (the page name), Cause (the commit that triggered this reaction, if any), and any model-related trailers if the write was from an ask.

Step 6: Run watchers. Every page that watches the written page is visited, in order of page name. For each watch entry whose on matches and whose when evaluates to true, the runtime acts: for a set entry it evaluates the expressions and writes them to the watching page; for an ask entry it calls the model. Each reaction is itself a write that goes through steps 1-7. The cascade is bounded at depth 12.

Step 7: Return. The commit id is returned to the caller (the person at the command line, or the code that called write).

### Chapter 10: Refusals

A write that fails any step is refused and recorded as an empty signed commit. It changes no page, but it is in the history. The refusal has these trailers:

Kind: refused. Page: the page the write attempted. Reason: one of six reasons. Attempt: the change that was attempted, as compact JSON. Body-Bytes: the size of the body a refused write tried to set. From: the space whose rule refused (when a rule in a space refused).

Six refusal reasons:

shape. A reserved key (within, rules, watch, budget) is malformed. Example: within is a number instead of a page name. rules is a string that is not valid CEL. watch has an entry missing the on key.

rule. A rule is false or fails to evaluate. Example: page.cash >= 0 is false for cash: -1. An each rule that reads a field no member has. A rule that calls a text function with invalid input.

cycle. Reactions are nested deeper than 12. Example: A watches B, B watches C, C watches A - after 12 rounds the cascade stops and the 13th reaction is refused with cycle. The chain is still in the history up to that point.

watch. A watch condition or value expression fails to evaluate. Example: a when expression references a field that does not exist on the other page. A set expression tries to divide by zero.

model. A question to a model could not be asked. Example: no provider page is named and detection finds nothing. The ANTHROPIC_API_KEY is set but the API returns an error. The command provider program is not on the PATH.

limit. A budget is exceeded or a write would go outside the named space. Example: asks spent equals the budget, so no model is called. An answer that is pages tries to write a page outside the space named by writes.

A refusal is an ordinary event. It triggers on: refusal watches. A page that watches a refusal can count it, respond to it, or escalate it. The refusal reason is shown to the model on retry when an answer is refused for shape or rule.

### Chapter 11: Embeds

Embeds let one page include content from another. They are resolved when a page is read (for display) or when a prompt is assembled (for a model call).

The embed syntax: ![[page]] reads the body of the named page. ![[page#field]] reads the value of that field. ![[space#members]] returns a formatted list of the pages within that space: each pages name and first body line, sorted by name, max 20, with a count of the rest. ![[page#context]] returns what the spaces above that page say, each introduced by NAME says:, nearest first, the nearest 5 shown, with a count of the rest. ![[page#asks]] returns how many asks are left, as text like 3 of 5 asks left.

Embeds are followed to a depth of 3. An embed inside an embed inside an embed is the last that is followed. A loop - where page A embeds page B which embeds page A - is cut at the point where it closes, and a stage direction says the page is already shown. An embed past depth 3 is replaced by a stage direction saying embeds are followed only 3 deep. The Read trailer records every page that was embedded in a model prompt.

### Chapter 12: Trailers

Every commit carries trailers. They make the history readable without calling a model. The runtime never reads trailers; they are for people and tools.

Kind: write or refused. Page: the page the event concerns. Cause: the commit id of the event that triggered this reaction (empty for a direct write). Reason: why a write was refused (empty for a kept write). Attempt: the refused change as compact JSON (empty for a kept write). Body-Bytes: the size of the body a refused write tried to set (empty for a kept write). From: the name of the space whose rule refused the write (empty for a refusal by the page own rule).

Model: the provider page that answered (detected:anthropic, detected:claude, or the page name). Model-Name: the model name from the provider. Effort: the effort a command provider was told (low, medium, high, xhigh, max). Tokens-In: tokens in the prompt. Tokens-Out: tokens in the answer. Read: each page that was embedded in the prompt, comma-separated. Cache: hit when the answer came from the cache and no model was called. Budget: the asks of the budget a write set, or none when it was removed.

---

## Part IV: Layer 3 - Reflexes

### Chapter 13: Rules

Rules are CEL (Common Expression Language) expressions. CEL is a sandboxed expression language designed for policy evaluation. It has no side effects: no file I/O, no network, no access to the runtime environment. A rule can only read the values it is given and return a value.

A rule must return the boolean true for the write to be kept. Any other result - false, an error, the number 0, the string no - counts as false and refuses the write. A rule that cannot be parsed is refused at the write for shape. A rule that parses but fails to evaluate (a field it reads does not exist, a text function receives invalid input) is refused for rule.

Variables available in rules: page (the fields of the page as they would be after the write), space (the fields handed down by spaces above, nearest winning), size (the byte length of the serialised page as it would be after the write), text (the body of the page as it would be after the write), event (the write being judged: kind is write, by is the actor name, reason is empty text, id is empty text because the commit does not exist yet), asks (asks.spent and asks.left as they stand before the write).

Three kinds of rule:

1. Plain rule. Applies only to the page that carries it. Written as a list item under rules:. Example: page.cash >= 0. States an invariant of that page state. A write that would make cash negative is refused.

2. Each rule. Written on a space. Applies to every page within that space at any depth. Written as each: CONDITION under rules:. Never applies to the space itself. Example: each: page.amount <= space.cash - 20. Every page within this space obeys this limit.

3. Rule with commentary. Words after // become the refusal reason, shown to the model on retry. Example: each: !has(page.cups) || page.cups <= 50 // Sell 50 cups at most. When this rule is false, the refusal reason is rule: Sell 50 cups at most. (from stand) instead of the raw expression.

A rule is proven when written. Every rule is parsed at the write, and a syntax error is refused for shape. An each rule that is added to a space is tried against every page already within the space; if it is false for any of them, the write that adds it is refused for rule, naming the page that broke it.

Who may write. event.by names the actor of the write being judged. within(NAME, SPACE) returns true if a page called NAME exists and lies within SPACE. So a space can say only staff may write here: each: within(event.by, staff). A member who leaves staff stops being admitted at its next write, since the rule reads the current pages.

Text functions in expressions: split(text, sep) returns a list of text split on sep. substring(text, start, end) returns the characters from start to end. indexOf(text, find) returns the position or -1. trim(text) removes leading and trailing whitespace. lowerAscii(text) lowercases ASCII letters. replace(text, find, by) replaces matches. join(list, sep) joins text with sep. captures(text, pattern) returns the groups of the first match of a Python regex. capturesAll(text, pattern) returns the first group of every match. terms(text) returns the sorted names of pages whose aka phrases the text uses.

All functions are pure. Text over 65536 characters, a result over 65536, or a pattern over 256 characters is an evaluation error.

### Chapter 14: Watches

A watch entry defines how a page reacts to another page. When the watched page changes and the when condition holds, the watcher acts. Watches are the mechanism for reflexes: a reaction that writes to a page without calling a model.

Watch entry fields: on (required: the page to watch, or one of the relations within, link, or refusal), when (required: a CEL expression that must evaluate to true for the entry to fire), set (one of set or ask must be present: fields to write, each from a CEL expression; this is a reflex with no model call), ask (one of set or ask must be present: a question to put to a model, with prompt, into, and optionally provider, writes, and otherwise), each (optional: wraps a whole entry of a space; every page within the space carries it).

The on field can name a specific page or a relation. within fires when any page within the watching page is written, at any depth and by any path, once. link fires when a page whose text links to the watching page (by [[brackets]] or by using an aka phrase) is written. refusal fires when a write to the watching page, by it, or within it is refused.

Variables available in watches: all the rule variables (page, space, size, text, event, asks, for the watching page), plus other (the fields of the page that was just written), other_text (its body), other_size (its byte length), other_name (its name).

Reaction cascade. After every write, the runtime visits every page in order of name. For each page, it checks every watch entry. If the on matches the page just written (or the relation matches), and the when evaluates to true, the runtime acts. A set entry writes the expressions and commits. That commit triggers its own watchers. Depth first. The cascade stops at depth 12. A reaction that leaves the page unchanged (the expressions produce the same values already in the fields) is skipped, which is how the cascade settles.

### Chapter 15: Measures

A measure is a page watching itself. It records a computed value as its own event. Reading history never evaluates the expression - the value is in the commit.

A self-watch is a watch entry where on names the page itself. In a self-watch, size and other_size are equal (the page before the write and after the write have the same byte length if only the measure field changed).

Pressure is the first use. A page with no size rule takes a large write. A self-watch records pressure: size / 400 as a rising number. A second self-watch with when: page.pressure >= 2 sets a state field that other pages watch. The pressure rises without refusing work - it is a measure, not a wall. Nothing yet acts to relieve pressure; that is a future mechanism.

### Chapter 16: Handed-Down Reactions

A space may hand down a watch entry to every page within it. Written as each: ENTRY in the space watch list. The entry is an ordinary watch entry with on, when, and set. Every page within the space carries the entry as if it had written it itself.

A page reacts by its own entries first, in the order written, then by those handed down, from the nearest space outward. Each reaction is signed by the member, with Cause pointing to the event that triggered it.

Only set is handed down. An entry with ask handed down is refused for limit, because nothing meters an ask across members yet. Only a character that adds rules to its space may add each watch entries with set only.

---

## Part V: Layer 4 - Spaces

### Chapter 17: What a Space Is

A space is a page that other pages name in their within field. Being within a space means the space rules, watch entries (via each), and fields apply to the member. A space is a page - it has fields, rules, watches, a body. The only thing special about a space is that other pages can say they are within it.

A page within a space: the space each rules are evaluated against the page on every write. The space fields are available as space in expressions. The space watch entries with each are carried by the page. The space body is shown in ![[page#context]].

A page may be within several spaces. The within field is a list: within: [den, choir]. The first listed is the home. Fields from all spaces merge: the nearest space wins over a farther one. Among equally near spaces, the first listed wins. A space reached by two paths counts at its nearest distance.

### Chapter 18: Joining and Leaving

Joining a space is a write to within that adds the space name to the list. Leaving is a write to within that removes it. A write that changes within is judged twice: by the rules of the spaces the page will be in (after the change), and by the rules of the spaces the page was in before (before the change). A space that says nothing about leaving lets its members go.

A leaving refusal names the space that refused. The page stays in the space it tried to leave. The refusal is recorded.

### Chapter 19: The Theatre

When a vault has a page named theatre, every other page is implicitly within it, after every explicit space. The theatre each rules judge every write. Its fields are context at the lowest precedence. Its on: within and on: refusal entries hear every write and refusal. The theatre lies within nothing. Naming it in within changes nothing.

Without a theatre page, nothing is outermost. A vault with no theatre page has no implicit space. Each page is only within the spaces it explicitly names.

### Chapter 20: Context in Prompts

![[page#context]] shows what the spaces above a page say. Each space body is shown, nearest first, introduced by NAME says:. The nearest 5 are shown, with a count of the rest. No cap on a body length. Joining a space changes what the context shows; leaving takes it away.

---

## Part VI: Layer 5 - Characters

### Chapter 21: Provider Pages

A provider is a page that describes how to reach a model. It is an ordinary page. Changing the model means editing one page.

Provider fields: api (the shape: openai, anthropic, or command), url (the full address for openai and anthropic shapes, starting http:// or https://), model (the model name, sent as written), secret (a name, looked up in the environment or key directory), command (for api: command only: the program name, never a command line), max_tokens (optional, for openai and anthropic shapes).

Three shapes:

openai. Sends a POST request to the url with the OpenAI chat completions wire format. The secret is the API key. The model name is sent in the model field.

anthropic. Sends a POST request to the url with the Anthropic messages wire format. The secret is the API key. The model name is sent in the model field.

command. Runs a program on the local machine. The program receives the prompt on standard input. The program output is the answer. The program is started in an empty temporary directory with its tools off. The program name is looked up in CONKY_COMMAND_NAME from the environment or marionette.md, then on the PATH. Built-in commands: claude -p (with --tools off, --quiet, --model), codex exec.

A command provider may also name model and effort. The model is passed as CONKY_ASK_MODEL and the effort as CONKY_ASK_EFFORT. Built-in efforts for claude: low, medium, high, xhigh, max. A wrong effort or model on a command page is refused when written.

### Chapter 22: Asking a Model

A watch entry with ask puts a question to a model. The entry has prompt (the question, with embeds resolved), into (the field that receives the answer), and optionally provider (the provider page to try first), writes (a space the answer may write pages into), and otherwise (the text to write when no model answers).

The ask sequence:

1. Embeds in prompt are resolved. Each embedded page is recorded in a Read trailer.
2. The resolved prompt and the current answer are compared. If the field into_asked holds the SHA-256 digest of the resolved prompt and the answer in into matches the answer from last time, nothing is asked. A question is settled only while its recorded answer is still in place. This is the settled question rule.
3. The provider page is read. If a provider is named, that page is used. If none is named, detection runs (see Chapter 23).
4. The model is called once. If the call fails (network error, non-zero exit, empty output), the next provider in detection order is tried.
5. If no model answered, the otherwise text is written to into. If there is no otherwise text, the built-in sentence is written.
6. The trimmed answer is written to into together with the into_asked digest. The commit records the prompt, the model name, and the token counts. If an answer, the answer was refused for rule or shape, the question is asked again once with the refusal reason. A second refusal writes otherwise or stops.

### Chapter 23: An Answer That Is Pages

With writes, the model answer may contain pages as well as text. The reply is cut into lines. A line that reads exactly === page: name === starts a page. The page is Markdown with frontmatter, running to the next header line or to === end ===. Text before the first header and after === end === is the plain answer (written to into).

Each page is applied as an ordinary write by the asking page, one commit per page. The page fields and body are set. Keys left out stay as they are. The runtime enforces: the page must be within the named space, it must not carry a secret or command field, and its watch entries must not write outside the space. If the answer write was refused, no pages are applied.

When a rule refuses the answer, the question is asked again once with the reason. A second refusal writes otherwise or stops. A limit or cycle refusal is not retried.

### Chapter 24: Detection

When no provider is named, the runtime tries providers in order. It checks the environment and the PATH. Never a vault file.

Order: CONKY_PROVIDER (if set and available, this one goes first), ANTHROPIC_API_KEY (if set, uses Anthropic API with the default model, or CONKY_MODEL if set), OPENAI_API_KEY (if set, needs CONKY_MODEL because no default OpenAI model is known), claude on PATH (runs claude -p), codex on PATH (runs codex exec), then none (writes a plain sentence).

CONKY_PROVIDER=none means no model. CONKY_PROVIDER set to an unavailable choice is ignored with a note. The plain sentence is: No model was around to answer X, so Y keeps this line in Z until one is.

### Chapter 25: Budget

A page may carry budget: {asks: N}. This limits how many times the page may ask a model since the budget was last written. Asks are counted from the history. An ask is spent when a commit of the page records a Model trailer that is not none and has no Cache trailer. An answer refused for rule or shape is spent; the ask repeated after it is also spent. A replayed answer, a plain sentence, a failed provider, and a limit refusal are not spent.

Past the budget: no model is called. A limit refusal is recorded saying how many asks were allowed and that writing the budget again refills it. A cached answer is not looked for when past the budget.

Writing the budget again (even to the same value) refills it. Such a commit carries the Budget trailer. A page with no budget of its own takes that of the nearest space above it that has one, the theatre last. It is a default for each member, not a shared pool. Two members of a space with asks: 1 ask once each.

Conditions can read asks.spent and asks.left. With no budget, spent is 0 and left is 1000000. ![[page#asks]] in a prompt says 3 of 5 asks left.

### Chapter 26: Secrets and Cache

Secrets are named by the secret field of a provider page. The runtime looks for CONKY_SECRET_NAME in the environment. If not found, it looks for a file named NAME in the key directory. Secrets are never stored in the vault. The vault carries no secrets when it travels.

Model answers are cached on disk. The cache lives at ~/.conky/cache/ by default. Each entry is keyed to the provider name, the whole resolved prompt, and the event that caused the question. Four modes: on (read cache before asking, write new answers to cache), off (neither read nor write), refresh (ignore existing entries, write new ones), only (never call a provider, miss falls to the plain sentence). A cache hit records Cache: hit in the commit and charges no budget.

---

## Part VII: Layer 6 - The Edge

### Chapter 27: Terminal Connector

The terminal connector runs a program in a pseudo-terminal. It gives the vault eyes and hands on the program. It is started with: conky connect terminal [options] -- PROGRAM.

It creates two pages. The screen page (default name screen) holds the program output: the last 60 lines with terminal control sequences removed, field turn (counts screens, starts at 1), field ended (empty until the run ends, then the reason). The hands page (default name hands) holds what to type: field keys (text to send to the program), field turn (the screen number these keys answer), field enter (when false, no newline follows the keys; default sends a newline).

The connector starts the program in a PTY. When the program output is quiet for the settle time (--settle, default 0.3 seconds), a screen is written. It is an ordinary signed write by the connector actor (default terminal). A screen whose text equals the previous one is not written again. The connector polls the vault history about 20 times per second for hands changes. When hands.turn equals the current screen turn and hands.keys has text, the keys are sent. With --first-line, only the first non-empty line of keys is sent.

The run ends when the program exits (ended: the program exited with status N), after --max-steps screens (default 200), or on interrupt (ended: stopped after N screens or interrupted). The connector is POSIX only, text only (control sequences stripped), polling (not event-driven), and handles one program per run.

### Chapter 28: Post Connector

The post connector sends letters between two theatres. A letter is a page written within a peer space. conky connect post send PEER carries each unsent letter into the outbox. conky connect post publish turns the outbox into a Git bundle. conky connect post take PEER fetches the bundle and applies the letters.

The outbox is a small vault beside the main vault, authored by post, one per peer. It is derived data: deletable and rebuildable. A letter is sent when its latest kept write was not made by the peer (so what arrived is never sent back). The outbox commit has Cause pointing to the local commit the letter came from.

publish verifies the outbox and hands it to the carrier. take reads the peer page, asks the carrier for the bundle, clones it into a temporary folder, verifies the bundle as a vault, checks every commit against the one pinned key, lists kept writes oldest first skipping those already taken (known by Cause), and for each applies it as an ordinary write by the peer into the peer space, judged by the receivers rules. No encryption. Only the local carrier (writes a git bundle file) is built.

### Chapter 29: CLI Reference

conky init PATH - Create an empty vault at PATH.
conky write NAME [--body TEXT] [--as ACTOR] [--field KEY=VAL ...] - Write fields and body to a page.
conky ask NAME [--prompt TEXT] [--provider PAGE] [--writes SPACE] [--as ACTOR] - Ask a model.
conky read NAME - Print a page with its embeds resolved.
conky log - Print the history, oldest first.
conky verify - Check the vault (tree, objects, seals, history).
conky rebuild - Restore the working tree from the committed state.
conky theatre - Print the vault settings and where each came from.
conky model - Print which model an ask without a provider would use.
conky cache [--clear] - Show the cache or clear it.
conky demo [--list] [--into FOLDER] - Build a small example vault (lemonade or team).
conky assimilate [--into FOLDER] [--as NAME] [--then KEY=VAL ...] SOURCE - Take over a vault.
conky connect terminal|post ... - Run a connector.
conky export obsidian|notion [--out FOLDER] - Show vault in another form.

Global options: --vault V (vault directory, default: nearest vault above cwd), --keys K (key directory, default: ~/.conky/keys), --cache-dir D (cache directory), --cache-mode M (on, off, refresh, only), --color C (auto, always, never).

### Chapter 30: Theatre and Marionette

conky theatre prints the vault settings and where each came from. Sources: a command-line flag, an environment variable, the marionette.md file, the theatre page (if the vault has one), or a built-in default. Settings: name, domain, keys (key directory), cache (cache directory), provider (default provider), model (model for that provider), command (mapping of command name to command line), carrier (default carrier driver), outboxes (folder for peer outboxes).

marionette.md is an optional file at the vault root, kept outside the Git history. It is Markdown with frontmatter. It is never a page. It holds settings that are true of one machine and one vault but not of the vault itself.
