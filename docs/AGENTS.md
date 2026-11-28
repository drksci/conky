# Conky Documentation Guide for AI Agents

This file helps AI coding agents understand Conky documentation structure and conventions.

## Quick navigation

- [/primitives](primitives) - Complete reference: 6 layers (Git, Pages, Reflexes, Spaces, Characters, Edge), all primitives, 30 chapters
- [/examples/sims](examples/sims) - Sims 1 bridge: fiction/reveal narrative, character believes it is a real house guest
- [/examples/oregon](examples/oregon) - Oregon Trail bridge: terminal connector, party of 4 characters, reflex-only run
- [/examples/gta](examples/gta) - GTA III bridge: designed only, layered reflexes for real-time games
- [/reference/vocabulary](reference/vocabulary) - Every name the runtime exposes, checked against code
- [/reference/rules-and-reactions](reference/rules-and-reactions) - CEL rules, watches, measures, budgets, refusals
- [/reference/connectors](reference/connectors) - Terminal and post connectors, export commands
- [/reference/providers](reference/providers) - Provider pages, detection, secrets, cache
- [/reference/vault-format](reference/vault-format) - Page format, commits, signing, verify checks
- [/reference/cli](reference/cli) - All commands, options, flags
- [/reference/design](reference/design) - Visual design tokens, figure rules
- [/reference/architecture](reference/architecture) - Generated from code: laws, parts, flows, checks

## Documentation conventions

- All docs are Markdown with YAML frontmatter (kind, title, status, date, source).
- Figures have light and dark SVG variants, switched by prefers-color-scheme.
- The README uses raw HTML for layout; docsify uses clean Markdown.
- Code examples use fenced blocks with language tags.
- Cross-references use relative Markdown links.

## Architecture overview

Conky has 6 layers from the code (src/conky/arch.py): Git, Pages and history, Reflexes, Spaces, Characters, The edge.
The stimulus-to-act loop: stimulus, notice, think, act.
Four ideas: everything is a page, history is truth, reflexes are free, thought costs.
