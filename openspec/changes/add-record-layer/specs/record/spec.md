# Spec Delta

## Purpose

The record is the lowest layer of the runtime: the signed history of one cell. It appends events as signed commits in Git's own format, reads any earlier state exactly, verifies itself with nothing but its own contents, and travels as a bundle. It stores bytes at paths and has no knowledge of pages, rules or models.

## ADDED Requirements

### Requirement: A record is an independent value

A record SHALL be a value opened over one store. A process SHALL be able to hold any number of records at once, and no record SHALL share state with another or read any setting of the machine, the user or the environment.

#### Scenario: Two records in one process

- **WHEN** two records are created over two stores and an event is appended to the first
- **THEN** the head, the history and the signers of the second are unchanged

#### Scenario: The machine's Git settings are not read

- **WHEN** a record is opened on a machine whose user-level Git configuration sets a signing format, a default branch name and a commit hook
- **THEN** every result is the same as on a machine with no Git configuration

### Requirement: The store is Git's format and needs no Git

A record SHALL keep its history as Git objects and one branch named `main`, in the formats Git reads, with SHA-1 object ids. The record SHALL NOT start the `git` program, the `ssh-keygen` program or any other program.

#### Scenario: Git accepts what the record wrote

- **WHEN** a record over a folder store has several events appended and Git 2.34 or newer is then run on that folder
- **THEN** `git fsck --strict` passes and `git log main` lists the events in order

#### Scenario: No program is needed

- **WHEN** a record is created, appended to, read and verified on a machine with no `git` and no `ssh-keygen` on the path
- **THEN** every operation succeeds

### Requirement: A store has a folder body and a memory body

The record SHALL work over a folder store and a memory store, and every operation SHALL give the same result over both. A folder store SHALL create a repository with no working tree. A folder store SHALL open, for reading, a repository with or without a working tree, with loose or packed objects and loose or packed references.

#### Scenario: The same events give the same ids in both stores

- **WHEN** the same sequence of events, with the same actors, keys, instants, messages and changes, is appended to a folder store and to a memory store
- **THEN** every event id is identical in the two

#### Scenario: A clone made by Git is read

- **WHEN** a repository cloned by Git from a bundle, holding one pack file and no loose objects, is opened as a folder store
- **THEN** its head, history and files are read correctly

#### Scenario: A repository with a working tree is not appended to

- **WHEN** an append is made to a folder store that has a working tree
- **THEN** the append is an error that writes nothing and says that this layer does not keep a working tree in step and that a copy with no working tree is to be written to instead

### Requirement: An event is one signed commit

Appending an event SHALL create exactly one commit on `main` whose parent is the current head, or which has no parent in an empty record. The author and the committer SHALL both be the actor's name with the email `ACTOR@conky` and the instant the caller supplied, to the second, in UTC. The message SHALL be stored byte for byte as supplied. The append SHALL return the id of the commit. The record SHALL NOT read a clock.

#### Scenario: A first event

- **WHEN** actor `alice` appends an event to an empty record with one file change, the message `write note` and the instant `2026-03-01T09:00:00Z`
- **THEN** `main` points at a commit with no parent, author and committer `alice <alice@conky>` at that instant with offset `+0000`, that message unchanged, and the returned id is the commit's id

#### Scenario: A following event

- **WHEN** a second event is appended
- **THEN** its single parent is the first event and `main` points at the second

#### Scenario: The message is kept verbatim

- **WHEN** an event is appended whose message has blank lines, trailing spaces and a last paragraph of `Key: value` lines
- **THEN** the message read back is equal byte for byte

### Requirement: An event carries a set of path changes, possibly empty

An event SHALL carry zero or more changes, each setting the bytes of a file at a path or removing the file at a path, and all of them SHALL land in the one commit or none SHALL. An event with no changes SHALL be recorded as a commit whose tree equals its parent's tree. The record SHALL treat file contents as opaque bytes.

#### Scenario: Several files in one event

- **WHEN** an event sets `pages/a.md` and `pages/b.md` and removes `pages/c.md`
- **THEN** one commit holds all three changes and every other file is as it was

#### Scenario: An event that changes nothing

- **WHEN** an event with no changes is appended by an actor already listed among the signers
- **THEN** a signed commit is recorded whose tree is identical to its parent's tree

#### Scenario: A path that leaves the record

- **WHEN** a change names a path that is absolute, is empty, has a `.` or `..` segment, or has a segment named `.git`
- **THEN** the append is an error that writes nothing and says which path is wrong and what a path may be

### Requirement: Every event is signed in Git's SSH signature format

Every commit SHALL carry a `gpgsig` header holding an OpenSSH signature over the commit as Git defines it, with the namespace `git` and the hash `sha512`, made with the acting actor's ed25519 key.

#### Scenario: Git verifies the signature

- **WHEN** Git is run on a folder store written by the record with `gpg.format=ssh` and `gpg.ssh.allowedSignersFile` set to the record's `keys/allowed_signers`
- **THEN** `git verify-commit` reports a good signature for every commit, by the principal `ACTOR@conky`

#### Scenario: The same key and content give the same event

- **WHEN** the same event is appended to two empty records with the same key
- **THEN** the two commit ids are identical

### Requirement: Signers are listed in the record and a name cannot be taken over

The record SHALL keep public keys in the file `keys/allowed_signers`, one line for each actor in the form `ACTOR@conky namespaces="git" ssh-ed25519 KEY`. An actor's first event SHALL append its line in that same commit. An actor name SHALL match `^[a-z0-9][a-z0-9_-]{0,63}$`. An append under a name that is listed with a different key SHALL be refused before any commit is made. A change supplied by a caller SHALL NOT name `keys/allowed_signers`.

#### Scenario: A first event lists the actor

- **WHEN** actor `depot`, not yet listed, appends an event
- **THEN** that commit adds exactly one line for `depot@conky` to `keys/allowed_signers`, after the lines already there

#### Scenario: A later event leaves the signers alone

- **WHEN** an actor already listed appends an event
- **THEN** `keys/allowed_signers` is unchanged by that commit

#### Scenario: A name with another key

- **WHEN** an append is made as `alice` with a key that is not the one listed for `alice@conky`
- **THEN** no commit is made and the error says that a name cannot be taken over and that the key directory holding the listed key is to be given

#### Scenario: A name that is not allowed

- **WHEN** an append is made as `Alice Smith`
- **THEN** no commit is made and the error states the form a name must have

#### Scenario: A caller writes the signers file

- **WHEN** a change in an event names the path `keys/allowed_signers`
- **THEN** the append is an error that writes nothing and says that the record keeps that file itself

### Requirement: Private keys stay outside the record

A private key SHALL never be written to a record's store. Signing SHALL go through a signer the caller supplies. The default signer SHALL be a key directory holding, for each actor, an ed25519 private key in OpenSSH format with no passphrase at `KEYDIR/ACTOR` and its public key at `KEYDIR/ACTOR.pub`, creating the pair on the actor's first use when the record does not yet list the actor.

#### Scenario: A key is made on first use

- **WHEN** an actor with no key in the key directory and no line in the record appends an event
- **THEN** a key pair is created in the key directory, the private key file is readable by its owner only, and no object in the store holds the private key

#### Scenario: A key made by OpenSSH is used

- **WHEN** the key directory holds a pair made by `ssh-keygen -t ed25519 -N ""`
- **THEN** the record signs with it and Git verifies the result

#### Scenario: A listed actor with no key here

- **WHEN** an append is made as an actor the record lists and the key directory holds no private key for it
- **THEN** no commit is made and the error says that the key directory holding that actor's key is to be given

### Requirement: Any state can be read exactly

The record SHALL give the id of the head, the list of paths at any event, the bytes of any file at any event, and the history from the first event to the head in order, each entry with its id, parent, actor, instant, message and the paths it changed. Reading SHALL NOT change the store.

#### Scenario: An earlier state

- **WHEN** a file is set to `one` in the first event and to `two` in the second
- **THEN** reading it at the first event gives `one` and at the head gives `two`

#### Scenario: A file that is not there

- **WHEN** a path that no event has set is read
- **THEN** the result says the file is absent, and it is not an error

#### Scenario: The history in order

- **WHEN** the history of a record with three events is walked
- **THEN** three entries are given, oldest first, each naming the paths its commit changed

#### Scenario: An empty record

- **WHEN** a record with no events is read
- **THEN** it has no head, an empty history and no files

### Requirement: A record has an identity

The identity of a record SHALL be the id of its first event. An empty record SHALL have no identity. The identity SHALL be the same in every copy of the record.

#### Scenario: A copy has the same identity

- **WHEN** a record is written to a bundle and the bundle is opened as a new record
- **THEN** the two identities are equal

### Requirement: An append never loses an event

An append SHALL move `main` only from the head the append was built on. When `main` has moved in the store since the record read it, the append SHALL fail with an error, SHALL leave `main` as it found it, and SHALL say that the record is to be opened again and the event appended again.

#### Scenario: Two handles on one folder

- **WHEN** two records are opened on the same folder store, the first appends an event, and the second then appends without reopening
- **THEN** the second append fails, `main` still points at the first handle's event, and the history holds that event

### Requirement: A record verifies with nothing but itself

Verification SHALL walk the whole history of `main`, oldest first, and SHALL stop at the first problem. A success SHALL report the number of commits verified. A failure SHALL name the commit, say what is wrong and say what to do next. Verification SHALL NOT need a private key and SHALL NOT change the store. The result SHALL be the same whatever number of workers checks signatures.

#### Scenario: A sound record

- **WHEN** a record with ten events by three actors is verified
- **THEN** the result is a success that reports ten commits

#### Scenario: An empty record

- **WHEN** a record with no events is verified
- **THEN** the result is a success that reports no commits

#### Scenario: The first problem is the one named

- **WHEN** the history holds two faulty commits and verification runs once with one worker and once with eight
- **THEN** both runs name the older of the two commits

### Requirement: Verification checks objects, signatures, names and signers

Verification SHALL check that every object reachable from `main` can be read and hashes to its id; that every commit carries a good signature by a key listed in the record's `keys/allowed_signers`; that the principal of the key that signed is `AUTHOR@conky` for the commit's author; and that a commit which changes `keys/allowed_signers` only appends lines for names not yet listed.

#### Scenario: A commit with no signature

- **WHEN** the history holds a commit with no `gpgsig` header
- **THEN** verification fails, names that commit, says it has no good signature from a listed key, and says to restore the record from another copy

#### Scenario: A commit signed by an unlisted key

- **WHEN** the history holds a commit signed by a key that `keys/allowed_signers` does not list
- **THEN** verification fails for that commit in the same way

#### Scenario: A borrowed name

- **WHEN** a commit names the author `alice` and is signed by the key listed for `depot@conky`
- **THEN** verification fails, names the commit, and says that it names `alice` but was signed as `depot`

#### Scenario: A signer's key is changed

- **WHEN** a commit replaces or removes a line of `keys/allowed_signers`, or lists a name a second time
- **THEN** verification fails, names the commit, and says that a name is claimed by first use and its key cannot change

#### Scenario: A damaged object

- **WHEN** one byte of a stored object is altered
- **THEN** verification fails and says that an object does not match its id and that the record is to be restored from another copy

### Requirement: A record travels as a bundle

The record SHALL write the whole history of `main` as a Git bundle of version 2 and SHALL open a Git bundle of version 2 that holds `refs/heads/main` over either store. A history that is bundled and opened again SHALL have the same commit ids and SHALL verify. A bundle the record wrote SHALL be accepted by Git.

#### Scenario: Round trip

- **WHEN** a record is written to a bundle and the bundle is opened over a memory store
- **THEN** the head id, every commit id and every file are equal to the original's, and the new record verifies

#### Scenario: Git reads the bundle

- **WHEN** a bundle written by the record is given to `git bundle verify` and to `git clone -b main`
- **THEN** both succeed and the clone's `main` is the record's head

#### Scenario: A bundle with no main

- **WHEN** a bundle that does not hold `refs/heads/main` is opened
- **THEN** the result is an error that says the bundle holds no `main` and how to make one that does

### Requirement: The golden vault is read and verified

The record SHALL open the fixture `tests/golden/v1.bundle` over a memory store with no Git installed, and SHALL verify it. The fixture SHALL NOT be regenerated or altered to make a test pass.

#### Scenario: The golden bundle verifies

- **WHEN** `tests/golden/v1.bundle` is opened over a memory store and verified
- **THEN** the result is a success that reports ten commits, and the signers are `alice`, `depot` and `journal`

#### Scenario: The golden files are exact

- **WHEN** each file `pages/NAME.md` at the head of the golden record is read
- **THEN** its bytes equal the text stored for `NAME` in `tests/golden/v1.pages.json`, and the names are the same set

#### Scenario: The golden history is exact

- **WHEN** the history of the golden record is walked
- **THEN** the head is `c235759153bd09ab115c9fbac39245937a285284`, the identity is `fa95288f583b8351a0997a10539f8efc576d3466`, and the third entry is a commit by `alice` that changes no file

### Requirement: The record runs natively and as WebAssembly

The record SHALL build for the host and, with the memory store, for the targets `wasm32-unknown-unknown` and `wasm32-wasip2`. Nothing in reading, verifying or opening a bundle SHALL need a file system, a clock, a network or a source of randomness.

#### Scenario: The crate checks for WebAssembly

- **WHEN** the crate is checked for `wasm32-unknown-unknown` and for `wasm32-wasip2` with the folder store left out
- **THEN** both checks succeed

### Requirement: Every error says what to do next

Every error the record returns SHALL say what was wrong and what the caller is to do about it, in one line, and SHALL NOT expose the text of an error from a dependency by itself.

#### Scenario: A folder that is not a record

- **WHEN** a folder that holds no Git repository is opened as a record
- **THEN** the error names the folder, says it holds no record, and says how to create one
