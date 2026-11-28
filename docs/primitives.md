---
kind: book
title: Conky
---

# Conky: The Complete Reference

## Part I: Welcome to Conky

### Chapter 1: What Conky Is

Conky is a runtime for agentic systems. Most agent frameworks are a mind with no body. Conky is the body. It handles rules, signing, and reactions by reflex. The model is the mind.

Conky is a Git repository with rules and reflexes. A set of primitives that compose. A runtime that enforces constraints without a model call. A bridge to outside programs. A traveling vault verified anywhere.

### Chapter 2: The Four Ideas

**1. Everything is a page.** Rules, providers, spaces, measures, letters, characters are all pages with fields. One format, one set of rules.

**2. The history is the truth.** Every change is a signed Git commit. Complete and tamper-evident. Replayable by anyone without a model call.

**3. Reflexes are free.** Watch entries with set evaluate CEL and write. No model call, no budget cost. The body handles what state can answer.

**4. Thought costs.** ask calls a model. Every ask is metered by a page budget. Prompts and tokens in commit trailers. Cache hits cost nothing.

### Chapter 3: The Four Layers

Stage: characters, worlds, pages, spaces, rules, watches. Backstage: providers, detection, secrets, cache, marionette. Basement: write path, refusals, signing, connectors, CLI. Router: letters between theatres.

### Chapter 4: Tracing a Write

1. Arrives at Basement. 2. Tree checked. 3. Page loaded, changes applied. 4. Plain rules judged. 5. Space rules judged. 6. Signed and committed with trailers. 7. Watchers fire (reflexes or model calls). 8. Id returned. The runtime never calls a model by itself.

### Chapter 5: Quick Start

You need Python 3.11+, Git, and an SSH key.

Install. Create a vault. Write a page. See the history. Verify. Run the lemonade demo. That is a working system.

---

## Part II: The Store Layer (Git)

### Chapter 6: The Vault

A vault is a Git repository. Every change is a signed commit. The history is the truth: nothing happens outside it.

conky init creates an empty vault: a Git repository with the correct branch name, hooks, and keys/allowed_signers file. It is the only way to start a vault. After init, the vault is an ordinary Git repository. You can add a remote, push to GitHub, clone it on another machine, and conky verify will check every seal.

The vault directory structure:

my-vault/
  pages/     - Page files, one per page, named name.md
  keys/      - Public keys in allowed_signers. Private keys never enter here.
  .git/      - The Git repository. Plain git works on it.
  marionette.md - Settings for this machine (outside the history, never committed)

Only files under pages/ and keys/ are part of the vault state. Everything else - derived data, exports, connectors - lives beside the vault.

### Chapter 7: Pages

A page is a file in pages/ named name.md. It has three parts: frontmatter (YAML between --- fences, containing fields and reserved keys), body (Markdown text after the frontmatter, shown to models), and name (the filename without .md, used for linking and watching).

Reserved keys the runtime reads: within (which space the page belongs to), rules (CEL conditions that must hold), watch (reactions to other pages), budget (model call limit), aka (phrases that count as linking to this page). Everything else in the frontmatter belongs to the page author.

A page has no fixed size limit. Size is a rule a space sets. A page can be a single field (like a provider page: api, url, model, secret) or a long document (like a character page with personality, knowledge, and rules).

Pages are never edited by hand. A hand edit is detected on the next write and blocked. Run conky rebuild to discard the edit and restore the committed state.

### Chapter 8: Keys and Signing

Every author - a person, a reacting page, a connector - has an SSH key pair. The private key stays in the key directory (default ~/.conky/keys/). The public key is recorded in keys/allowed_signers by the first commit the author makes.

The signers list only grows. A name is claimed by first use and cannot be borrowed. A commit claiming to be by maya must be signed by the same key that first used maya. This prevents impersonation across vault copies.

You can list the signers by reading keys/allowed_signers - it is a plain Git-tracked file in the standard ssh-keygen format.

### Chapter 9: The Write Path in Detail

Every write goes through seven steps, in order. A failure at any step records a refusal and stops:

1. Check clean tree. If any file under pages/ or keys/ differs from the last commit, the write is refused. This prevents data loss from hand edits or concurrent writers.
2. Load and apply. The page is loaded as it exists. The changes are applied in memory.
3. Judge plain rules. The page own rules are evaluated. All must return true.
4. Judge space rules. The each rules of every space above the page are evaluated, nearest first.
5. Sign and commit. A signed Git commit is made with trailers recording the event.
6. Run watchers. Every page that watches the written page is visited, in name order. Each whose when condition holds reacts.
7. Return. The commit id is returned to the caller.

### Chapter 10: Refusals

A write that fails any step is refused and recorded as an empty signed commit. It changes no page, but it is in the history. The refusal has a reason.

Six refusal reasons: shape (a reserved key is malformed, like within is a number), rule (a rule is false or fails to evaluate, like page.cups >= 0 is false for cups: -1), cycle (reactions nested deeper than 12), watch (a watch condition or value fails), model (a question could not be asked, like no provider found or network error), limit (budget exceeded or write outside the named space).

A refusal is an opportunity to learn. A character can watch on: refusal and count how many times it was rejected, then change its behaviour. The refusal reason is recorded in the commit and shown to the model on retry.

### Chapter 11: Verification and Travel

conky verify checks: the working tree matches the latest commit (no hand edits), every Git object passes git fsck, every commit is signed by a key listed in keys/allowed_signers and the signer matches the actor name in the commit, trailers are the correct shape, and no private key material is under the vault directory.

A vault moves by plain Git. git clone, git push, git bundle. On the other side, conky verify checks every seal using only the public keys in the vault. No private key is needed to read, verify, or audit a vault.

conky assimilate takes this further. It reads a stopped vault from a directory, bundle, or URL, checks it, and carries on as a new actor with a new key. This is the mechanical form of the resume test: a stranger can pick up a vault and continue where the original left off, with no model involved.

---

## Part III: The Stage (Characters and Worlds)

### Chapter 12: Pages in Depth

A page is the fundamental unit of everything in Conky. Everything is a page, so understanding pages deeply means understanding the system deeply.

**Page anatomy.** Every page is a file in pages/ named name.md. The frontmatter is YAML between --- fences. The body is everything after the frontmatter. The name is the filename without .md.

**Reserved keys.** within (string or list of strings: which spaces this page belongs to), rules (list of strings or mappings: CEL conditions), watch (list of mappings: reactions), budget (mapping with asks: model call limit), aka (list of strings: linking phrases). Everything else is the page author data.

**Field types.** Fields can be strings, numbers (integers or floats), booleans, lists, or maps. A value can be nested: a character might have inventory as a map of item names to quantities. Rules can read nested values using dot notation: page.inventory.lemons.

**Serialisation.** Pages are serialised deterministically every time. The same fields in a different order produce the same serialised form. This is essential for signing: the commit covers the exact bytes of the page.

### Chapter 13: Embeds

Embeds let one page include content from another. They are resolved when a page is read (for display) or when a prompt is assembled (for a model call).

The embed syntax: ![[page]] reads the body of the named page. ![[page#field]] reads one field. ![[space#members]] lists the pages within a space (name and first body line, sorted, max 20). ![[page#context]] shows what the spaces above say, each introduced by NAME says:, nearest first, nearest 5 shown. ![[page#asks]] shows how many asks are left.

Embeds are followed to a depth of 3. An embed inside an embed inside an embed is the last one followed. A loop or a deeper embed is cut and replaced by a stage direction. This prevents infinite recursion while still allowing rich composition.

The Read trailer records every page that was embedded in a model prompt. Reading the history shows exactly what context each model call had.

### Chapter 14: CEL Rules

Rules are written in the Common Expression Language (CEL), a sandboxed expression language designed for policy evaluation. CEL is safe by design: no side effects, no file I/O, no network calls, no access to the runtime environment. A rule can only read the values it is given and return a boolean.

Variables in scope: page (the fields of the page as they would be after the write), space (the fields handed down by spaces above, nearest winning), size (the byte length of the serialised page), text (the body of the page), event (the write being judged: kind, by, reason, id), asks (asks.spent and asks.left).

Three kinds of rule:

1. Plain rule. Applies only to the page that carries it. States an invariant of that pages state. Example: page.cash >= 0.
2. Each rule. Written on a space. Applies to every page within that space at any depth. Never applies to the space itself. Example: each: page.amount <= space.cash - 20.
3. Rule with commentary. Words after // become the refusal reason, shown to the model on retry. Example: each: !has(page.cups) || page.cups <= 50 // Sell 50 cups at most.

Who may write. event.by names the actor. within(NAME, SPACE) asks whether a page called NAME exists and lies within SPACE. So a space can say only staff may write here: each: within(event.by, staff).

Text functions in expressions: split, substring, indexOf, trim, lowerAscii, replace, join, captures, capturesAll, terms.

### Chapter 15: Watches (Reactions)

A watch entry defines how a page reacts to another page. When the watched page changes and the when condition holds, the watcher takes action.

Watch entry keys: on (the page to watch, or a relation: within, link, refusal), when (CEL condition that must be true to react), set (fields to write, each from a CEL expression - this is a reflex, no model call), ask (a question to put to a model instead of set), each (wraps an entry of a space: every member carries it).

Reaction cascade. After every write, pages are visited in name order. Each matching watch entry fires. If the reaction writes to the watcher page, that write triggers its own watchers in turn, depth first. The cascade is bounded at 12 levels. A reaction that would leave the page unchanged is skipped.

Variables available in watches (in addition to rule variables): other (fields of the page that was just written), other_text (its body), other_size (its byte length), other_name (its name).

### Chapter 16: Measures

A measure is a page watching itself. It records a computed value as its own event, so reading history never evaluates an expression.

Example: a self-watch that records pressure as the page grows, and a second entry that fires when the pressure threshold is crossed. Pressure is the first use case. It rises as the page grows without refusing work. Other pages watch the state field and react. Nothing yet relieves pressure, but the mechanism allows it.

### Chapter 17: Spaces

A space is a page that other pages name in their within field. Being within a space means the space rules, watch entries (via each), and fields (as space in expressions) apply to the member.

A page can be in several spaces at once. The first listed is the home. Fields from all spaces merge: the nearest space wins over a farther one; among equally near spaces, the first listed wins.

Joining and leaving are writes to within. The write is judged by the page own rules, the rules of the spaces it will be in, and the rules of the spaces it is leaving. A space that says nothing about leaving lets its members go.

### Chapter 18: The Theatre

If the vault has a page named theatre, every other page is implicitly within it, after all explicit spaces. The theatre each rules judge every write in the vault. Its fields are context at the lowest precedence. Its on: within and on: refusal entries hear every write and refusal.

Without a theatre page, nothing is outermost. Each page is only within the spaces it names. This is fine for simple vaults. The theatre becomes important when you want a rule that applies to the whole system.

### Chapter 19: Budgets

A page may carry a budget that limits its model calls. The budget is written as a field: budget with asks set to the maximum number of calls since the budget was last written.

Key behaviours. Asks are counted from the history. An ask is spent when a commit of the page records a Model trailer that is not none and has no Cache trailer. Past the budget: no model is called, a limit refusal is recorded. Writing the budget again (even to the same value) refills it. A space budget is a default for each member, not a shared pool. asks.spent and asks.left are readable in expressions.

---

## Part IV: Backstage (Providers, Settings, Secrets)

### Chapter 20: Provider Pages

A provider is a page that describes how to reach a model. It is an ordinary page, so changing the vault model means editing one page, not reconfiguring the runtime.

Three provider shapes: openai (chat completions wire format), anthropic (messages wire format), command (a named program that reads the prompt on standard input). A command provider may also name model and effort. Built-in commands: claude -p, codex exec.

Provider page fields: api (the shape: openai, anthropic, or command), url (the full address for HTTP shapes), model (the model name), secret (a name, looked up in environment or key directory), command (for command shape: the program name), max_tokens (optional, for HTTP shapes), effort (for command shape only).

### Chapter 21: Asking a Model

A watch entry with ask puts a question to a model. The sequence: embeds in the prompt are resolved (each embedded page is recorded as a Read trailer), if the prompt and the stored answer are unchanged nothing is asked (settled question rule), the provider page is read and the model is called once, the trimmed answer is written to into together with a digest, and the commit records the prompt, the model name and the token counts.

The settled question rule is essential. Without it, a reaction that calls a model would fire on every cycle, creating an infinite loop. The rule says: if the resolved prompt and the current answer in the field are the same as last time, skip the call. This means the model is asked again only when the situation changes.

### Chapter 22: Answers That Are Pages

With writes, the model answer may contain pages as well as text. Each page block is applied as an ordinary write by the asking page. The runtime enforces: pages must stay within the named space, cannot carry secret or command fields, and cannot widen their watch entries.

If a rule refuses the answer, the question is asked again once with the refusal reason. If refused a second time, the otherwise text is written or the asking stops.

### Chapter 23: Detection

When no provider is named, Conky tries in order: ANTHROPIC_API_KEY is set, OPENAI_API_KEY is set (needs CONKY_MODEL), claude is on the PATH, codex is on the PATH, then a plain sentence is written. CONKY_PROVIDER puts one choice first. CONKY_PROVIDER=none means no model.

### Chapter 24: Secrets

Secrets are named by CONKY_SECRET_NAME environment variable or a file in the key directory. They are never stored in the vault. The vault carries no secrets when it travels. A provider page names a secret by its name; the runtime looks it up on each machine.

### Chapter 25: Cache

Model answers are cached in ~/.conky/cache, keyed to the provider name, the full resolved prompt text, and the event that triggered the ask. Modes: on (read and write), off (neither read nor write), refresh (ignore cache, write new), only (read only, miss falls to plain sentence).

### Chapter 26: Marionette

marionette.md at the vault root, kept outside the history. Settings: name, domain, keys, cache, provider, model, command, carrier, outboxes. conky theatre prints every setting and its source: flag, environment variable, marionette file, theatre page, or built-in default.

---

## Part V: The Basement (Runtime, Connectors, CLI)

### Chapter 27: Refusal Reference

Six refusal reasons. shape: a reserved key is malformed. rule: a rule is false or fails to evaluate. cycle: reactions deeper than 12. watch: a watch condition or value fails. model: a question could not be asked. limit: budget exceeded or write outside the named space.

A refusal is an empty signed commit. It changes no page, but it is in the history. The refusal has the same Kind, Page, and Cause trailers as a write. The Reason trailer says why the write was refused. The Attempt trailer records the change that was attempted.

### Chapter 28: Signing and Trailers

Every commit carries trailers that make the history readable without calling a model. Kind: write or refused. Page: the page the event concerns. Cause: the commit id that triggered this reaction. Reason: why a write was refused. Model: which provider answered. Model-Name: the model name. Effort: the effort a command was told. Tokens-In and Tokens-Out: token counts from the provider. Read: each page embedded in the prompt. Cache: hit when the answer came from cache. Budget: the asks of the budget a write set. From: the space whose rule refused. Attempt: the refused change as compact JSON. Body-Bytes: the size of the body a refused write tried to set.

### Chapter 29: Terminal Connector

Runs a program in a pseudo-terminal. Creates two pages: screen (last 60 lines of output, control sequences stripped, field turn counts screens, field ended says why the run stopped) and hands (keys, turn, enter).

The connector starts the program in a PTY. When the program is quiet for the settle time (default 0.3 seconds), a screen is written. The connector polls the vault history about 20 times per second for hands changes. When hands.turn matches screen.turn and hands.keys has text, the keys are sent. The program exits, the max-steps limit is reached, or the user interrupts - ended is written.

Limitations: POSIX only, text only (no graphics, cursor movement stripped), polling-based, one program per connector instance.

### Chapter 30: Post Connector

Sends letters between two theatres. A letter is a page written within a peer space. send carries unsent letters into an outbox (a small vault beside the main one, authored by post, derived data). publish turns the outbox into a Git bundle. take clones the bundle, verifies every commit against the peer pinned key, and applies each letter as an ordinary write by the peer, judged by the receiver rules.

### Chapter 31: CLI Reference

init: create an empty vault. write: write fields and body to a page. ask: ask a model and write the answer. read: print a page with embeds resolved. log: print the history, oldest first. verify: check the tree, objects, seals and history. rebuild: restore the working tree from the committed state. theatre: print the vault and settings. model: print which model an ask would use. cache: show or clear the cache. demo: build a small example vault. assimilate: take over a stopped vault. connect: run a connector (terminal or post). export: show vault pages in another form (obsidian or notion).

---

## Part VI: The Router (Letters Between Theatres)

### Chapter 32: Letters

A letter is a page written within a peer space. conky connect post send PEER carries each unsent letter into the outbox. A rebuilt outbox never takes the same letter twice (known by its Cause). Letters carry fields and body only, never rules or watch entries. Who may send: the peer rules. No encryption.

### Chapter 33: Peers

A peer page stands for another theatre: key (the sender public key, pinned by first contact), carrier (which driver brings the bundle), bundle (path of the bundle file for the local driver).

### Chapter 34: Carriers

An interface with two methods: publish and fetch. The local driver writes git bundle create FILE main. The first real carrier planned is Radicle.

---

## Part VII: Self-Documenting Architecture

### Chapter 35: voice.md

Every line the runtime itself puts in front of a model lives in src/conky/voice.md. 40+ parametric sections, each named and referenced by the runtime. Changing what a model is told changes exactly one file. The runtime reads a section by name, fills in page and space names in braces.

### Chapter 36: arch.py and the Generated Index

Each built part, law, flow, layer, archetype, slot and stage is annotated in the source where it is defined. scripts/gen_architecture.py reads these markers and writes docs/reference/architecture.md. Nobody edits that page by hand. A planned or idea-level element is marked in its document frontmatter.

### Chapter 37: conky theatre and conky model

conky theatre prints every setting and its source. conky model prints which model an ask would use and why alternatives were skipped. conky --help and every subcommand --help list all options. No separate doc tool is needed.
