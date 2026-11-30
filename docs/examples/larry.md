---
kind: example
title: Leisure Suit Larry
status: draft
date: 2026-11-30
source: maintainers
---

# Leisure Suit Larry

## Overview

Planned, not built. Nothing on this page runs yet.

The example would put a character into a classic point-and-click adventure with a text parser, played through an open engine the way [the house](sims.md) is played through one. The game is not distributed: a player brings their own copy.

<p align="center"><a href="https://ko-fi.com/Z6F22BJVPR"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/support/donate-larry.dark.svg"><img src="../assets/support/donate-larry.light.svg" alt="Button: Donate, Leisure Suit Larry. Funds the next example, on Ko-fi." width="390"></picture></a>&nbsp;&nbsp;<a href="https://ko-fi.com/Z6F22BJVPR"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/support/support-conky.dark.svg"><img src="../assets/support/support-conky.light.svg" alt="Button: Support conky, time and materials. Supports the project on Ko-fi." width="390"></picture></a></p>

## What it would show

- A parser as the character's hands: the character writes a command page, and the connector types it.
- Room descriptions and objects as pages the character reads, so a room is a page and an inventory is a page.
- A world that waits for input, like [Oregon Trail](oregon.md), but with a parser that answers back and a story that can be wrong-footed.

## Adapters it needs

- The engine connector: starts the open engine, reads its screen text and sends keys.
- Room and object pages: turns the game's descriptions and objects into pages, and keeps them current.
- The parser as hands: turns a written command into the engine's input and records the reply.

## What is not here

No game data, screenshots or art. The plan is tracked in [the issue](https://github.com/drksci/conky/issues?q=is%3Aissue+Leisure+Suit+Larry).

## How to support it

The Ko-fi buttons above fund this example and conky's time and materials: [ko-fi.com/Z6F22BJVPR](https://ko-fi.com/Z6F22BJVPR).
