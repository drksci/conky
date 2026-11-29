---
title: Conky
---

# Conky

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/figures/fig-layers.dark.svg"><img src="assets/figures/fig-layers.light.svg" alt="Seven layers." width="800"></picture></p>

The unharnessed harness: a Git folder where everything is a page, and every page is alive. Signed history, enforced rules and things that simply happen, in plain Markdown.

## Start

One command runs a lemonade stand that minds itself. It needs [uv](https://docs.astral.sh/uv/), Git and `ssh-keygen`.

```
uvx --from git+https://github.com/drksci/conky conky demo lemonade
```

- [Getting started](guide/getting-started.md): the demo, then the same by hand.
- [Concepts](guide/concepts.md): the ideas in plain words.
- [Playing a program](guide/playing-a-program.md): a vault with eyes and hands on a terminal game.

## Reference

Start with the [primitives overview](reference/primitives.md), then the [vocabulary](reference/vocabulary.md), which lists every name.

{% assign refs = site.pages | where_exp: "p", "p.path contains 'reference/'" | sort: "path" %}
{% for p in refs %}- [{{ p.title }}]({{ p.url | remove_first: '/' }})
{% endfor %}

## Examples

How Conky bridges a game or a program: [the examples](examples/).

## Design

[Design](design.md): the technical model in short. [Topology](guide/topology.md): seven schematics of the same system.

{% assign groups = "decisions|Decisions,ideas|Ideas,essays|Essays,research|Research,project|Project" | split: "," %}
{% for g in groups %}{% assign kv = g | split: "|" %}
## {{ kv[1] }}
{: id="{{ kv[0] }}"}

{% assign list = site.pages | where_exp: "p", "p.path contains kv[0]" | sort: "path" %}
{% for p in list %}{% if p.path contains "/" and p.path != "decisions" %}- [{{ p.title }}]({{ p.url | remove_first: '/' }})
{% endif %}{% endfor %}
{% endfor %}
