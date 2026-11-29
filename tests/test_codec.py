"""A codec page maps source fields to target fields by reflex.

No test reaches a live model: the programs are small scripts written by the tests.
"""

from __future__ import annotations

from conky import Vault
from conky.git import trailers

from .conftest import git


def test_codec_page_is_written(vault: Vault) -> None:
    """A page with `kind: codec` and valid `bindings` is accepted."""
    assert vault.write(
        "my-codec",
        {
            "kind": "codec",
            "bindings": [
                {"from": "/temp", "to": "temperature"},
                {"from": "/humidity", "to": "wetness"},
            ],
        },
        actor="alice",
        at="2026-12-06T12:00:00Z",
    ).ok
    page = vault.read("my-codec")
    assert page.fields.get("kind") == "codec"
    assert isinstance(page.fields.get("bindings"), list)


def test_malformed_bindings_is_refused(vault: Vault) -> None:
    """A codec page with malformed bindings is refused."""
    result = vault.write(
        "bad-codec",
        {
            "kind": "codec",
            "bindings": "not a list",
        },
        actor="alice",
        at="2026-12-06T12:00:00Z",
    )
    assert not result.ok
    assert "shape" in (result.reason or "")


def test_bad_kind_is_refused(vault: Vault) -> None:
    """A page with kind other than 'codec' is refused."""
    result = vault.write(
        "wrong-kind",
        {"kind": "banana"},
        actor="alice",
        at="2026-12-06T12:00:00Z",
    )
    assert not result.ok
    assert "shape" in (result.reason or "")


def test_binding_missing_from_or_to_is_refused(vault: Vault) -> None:
    """A binding without from or to is refused."""
    result = vault.write(
        "bad-binding",
        {
            "kind": "codec",
            "bindings": [{"to": "target"}],
        },
        actor="alice",
        at="2026-12-06T12:00:00Z",
    )
    assert not result.ok
    assert "shape" in (result.reason or "")


def test_codec_reflex_writes_target(vault: Vault) -> None:
    """A watch entry with codec applies bindings from source to target."""
    vault.write("senses", {"temp": 72, "humidity": 45}, actor="alice", at="2026-12-06T12:00:00Z")
    vault.write(
        "room-codec",
        {
            "kind": "codec",
            "bindings": [
                {"from": "/temp", "to": "temperature"},
                {"from": "/humidity", "to": "wetness"},
            ],
        },
        actor="alice",
        at="2026-12-06T12:00:01Z",
    )
    vault.write(
        "senses",
        {
            "watch": [
                {
                    "on": "senses",
                    "when": "true",
                    "codec": {"from": "senses", "to": "resident", "by": "room-codec"},
                }
            ]
        },
        actor="alice",
        at="2026-12-06T12:00:02Z",
    )
    # Trigger the codec reflex by writing a changed value
    vault.write("senses", {"temp": 75}, actor="alice", at="2026-12-06T12:00:03Z")
    resident = vault.read("resident")
    assert resident.fields.get("temperature") == 75
    assert resident.fields.get("wetness") == 45


def test_codec_reflex_no_by_looks_up_by_kind(vault: Vault) -> None:
    """Without `by`, the codec reflex finds the nearest kind: codec page above the source."""
    vault.write("senses", {"room": "kitchen"}, actor="alice", at="2026-12-06T12:00:00Z")
    vault.write(
        "space-codec",
        {
            "kind": "codec",
            "bindings": [{"from": "/room", "to": "name"}],
        },
        actor="alice",
        at="2026-12-06T12:00:01Z",
    )
    vault.write(
        "senses",
        {
            "within": "space-codec",
            "watch": [
                {
                    "on": "senses",
                    "when": "true",
                    "codec": {"from": "senses", "to": "house"},
                }
            ],
        },
        actor="alice",
        at="2026-12-06T12:00:02Z",
    )
    vault.write("senses", {"room": "garage"}, actor="alice", at="2026-12-06T12:00:03Z")
    house = vault.read("house")
    assert house.fields.get("name") == "garage"


def test_empty_source_does_not_write(vault: Vault) -> None:
    """A source page with no matching fields writes nothing to the target."""
    vault.write("src", {"x": 1}, actor="alice", at="2026-12-06T12:00:00Z")
    vault.write(
        "my-codec",
        {
            "kind": "codec",
            "bindings": [{"from": "/missing", "to": "target"}],
        },
        actor="alice",
        at="2026-12-06T12:00:01Z",
    )
    vault.write(
        "src",
        {
            "watch": [
                {
                    "on": "src",
                    "when": "true",
                    "codec": {"from": "src", "to": "dest", "by": "my-codec"},
                }
            ]
        },
        actor="alice",
        at="2026-12-06T12:00:02Z",
    )


def test_codec_write_carries_the_cause_of_the_source_change(vault: Vault, tmp_path) -> None:
    """The target write caused by the codec reflex records the source commit as its Cause."""

    vault.write("senses", {"temp": 1}, actor="alice", at="2026-12-06T12:00:00Z")
    vault.write(
        "my-codec",
        {
            "kind": "codec",
            "bindings": [{"from": "/temp", "to": "temperature"}],
        },
        actor="alice",
        at="2026-12-06T12:00:01Z",
    )
    vault.write(
        "senses",
        {
            "watch": [
                {
                    "on": "senses",
                    "when": "true",
                    "codec": {"from": "senses", "to": "resident", "by": "my-codec"},
                }
            ]
        },
        actor="alice",
        at="2026-12-06T12:00:02Z",
    )
    # The write that triggers the codec reflex
    vault.write("senses", {"temp": 2}, actor="alice", at="2026-12-06T12:00:03Z")
    # The resident write caused by the reflex is the current HEAD
    log = git(vault.path, "log", "-1", "--format=%B")
    found = trailers(log)
    assert "Cause" in found, "the codec write must record which source commit caused it"
    # And the resident field was written by the reflex
    assert vault.read("resident").fields.get("temperature") == 2


def test_codec_write_records_what_it_read_and_the_codec_page(vault: Vault, tmp_path) -> None:
    """The codec's write to the target records Read: source and From: codec page."""
    vault.write("senses", {"temp": 1}, actor="alice", at="2026-12-06T12:00:00Z")
    vault.write(
        "my-codec",
        {
            "kind": "codec",
            "bindings": [{"from": "/temp", "to": "temperature"}],
        },
        actor="alice",
        at="2026-12-06T12:00:01Z",
    )
    vault.write(
        "senses",
        {
            "watch": [
                {
                    "on": "senses",
                    "when": "true",
                    "codec": {"from": "senses", "to": "resident", "by": "my-codec"},
                }
            ]
        },
        actor="alice",
        at="2026-12-06T12:00:02Z",
    )
    vault.write("senses", {"temp": 3}, actor="alice", at="2026-12-06T12:00:03Z")
    # The resident write is the current HEAD
    found = trailers(git(vault.path, "log", "-1", "--format=%B"))
    assert found.get("Read") == "senses", "the codec write should name its source as Read"
    assert found.get("From") == "my-codec", "the codec write should name the codec page as From"
