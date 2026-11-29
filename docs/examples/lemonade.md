---
kind: example
title: A lemonade stand
status: current
date: 2026-11-29
source: maintainers
---

# A lemonade stand

## Overview

The lemonade stand is the smallest whole conky system you can watch. One command builds a vault of four pages in about a second, with no model, no network and no key to set up. In seven steps you see a house rule refuse a bad write, a supplier order lemons on its own, and a daybook notice that it has grown long. It is the first thing to run, and every other example is this one with a larger world around it.

```bash
conky demo lemonade --into stand
```

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/figures/demo.dark.svg"><img src="../assets/figures/demo.light.svg" alt="On the left, six numbered terminal steps, each marked written or refused in a coloured block; on the right, a window of four panels named stand, cooler, supplier and daybook, holding the house rule, a count of 4 cups, an order for lemons and four diary lines." width="760"></picture></p>

Example: the demo's output beside the same pages drawn as a screen, updating in step.

## Philosophy

The demo exists to make the root philosophy (see [philosophy](../philosophy.md)) concrete in under a minute.

- **Everything is somebody.** Maya, Sam, the supplier and the daybook each write under their own name. The history says who did what, and the supplier is as much a person in it as Maya is.
- **Limits, not plans.** The only constraint in the stand is one sentence written as a rule: the cooler never holds less than nothing. Nobody tells Sam what to do. Sam is only stopped from doing one thing.
- **Reflex before thought.** Nothing in the demo asks a model. The refusal, the order and the pressure measure are all reflexes (see [reflexes](../primitives/reflexes.md)), which is why the run is instant and free.
- **Few parts, much said.** Four pages carry a rule, a reaction handed down by a space, a reaction between pages and a measure of a page watching itself.

## Paradigms

Three habits of thought make the demo readable.

| Habit | In the demo |
|---|---|
| A rule is a sentence the runtime evaluates. | A `rules` entry with `each` on `stand`, applied to every page within it: the cooler holds `cups` of zero or more, or no `cups` at all. |
| A reaction is a watch. | `supplier` watches `cooler` and sets its own `order` when `other.cups < 10`. |
| A measure is a page watching itself. | `daybook` watches `daybook` and sets `pressure` to `size / 400`. |

Every one of these is an ordinary write, so every one is in the Git history and can be read back with `git log`.

## The six pages that are really four

The repository README draws the stand as a folder of six icons: `stand`, `cooler`, `supplier`, `daybook`, `maya` and `sam`. The demo itself writes four pages. Maya and Sam are people, not pages: each has a signing key beside the vault, and each is named in the history as the actor of a write. The supplier and the daybook also sign their own reactions, so a vault made by the demo holds four keys: `maya`, `sam`, `supplier` and `daybook`.

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/figures/fig-0-folder.dark.svg"><img src="../assets/figures/fig-0-folder.light.svg" alt="An early Macintosh folder window titled Lemonade stand, holding six page icons named stand, cooler, supplier, daybook, maya and sam, with dashed arrows from stand to cooler to supplier and a loop from the daybook back to itself." width="760"></picture></p>

Schematic: the stand as a folder, with the arrows that are reactions. The supplier, highlighted, has just changed by itself.

## The pages

| Page | Written by | What it holds |
|---|---|---|
| `stand` | Maya | The one rule, in `rules`, and a welcome in the body. It is a [space](../primitives/spaces.md): pages that say `within: stand` inherit its rule. |
| `cooler` | Maya, then Sam | `within: stand` and a count in `cups`. |
| `supplier` | Maya, then itself | A `watch` entry on `cooler`, an `order` field and an `ordered` flag. |
| `daybook` | Maya, then itself | A body of diary lines and a `pressure` number set by a watch on itself. |

## The demo beat by beat

The output below comes from running the command for real in an empty folder. The commit ids and times in the history differ on every run.

```console
$ conky demo lemonade --into stand
A lemonade stand
A small stand with a house rule, a supplier that orders for itself, and a
daybook that notices how long it has grown.

1. Maya sets up the stand and writes down its one house rule. The cooler never
   holds less than nothing.
     -> written: stand

2. She fills the cooler with 40 cups. From now on it follows the house rule.
     -> written: cooler

3. The supplier is asked to keep an eye on the cooler. If it drops below 10
   cups, lemons are ordered.
     -> written: supplier

4. Sam tries to write down minus one cup. The house rule turns him away.
     -> refused: cooler, because rule: !has(page.cups) || page.cups >= 0 (from
        stand) is false

5. A busy hour takes the cooler down to 4 cups. Nobody calls the supplier, and
   the order goes in anyway.
     -> written: cooler. Then supplier changed by itself

6. Maya starts the daybook for the day. It keeps a measure of how long it has
   grown.
     -> written: daybook

7. A long entry goes into the daybook, and the daybook notices its own weight.
     -> written: daybook. Then daybook changed by itself
```

### Steps 1 and 2: a space and a page inside it

Maya writes `stand` with one rule and a welcome. The rule is wrapped in `each`, which means every page within the space has it as if it carried the rule itself. Then she writes `cooler` with `within: stand` and `cups: 40`. From this write on, any change to `cooler` is judged against the stand's rule before it is kept (`law.write.only` in the [architecture index](../reference/architecture.md#law.write.only), and `part.space` in [the same page](../reference/architecture.md#part.space)).

```yaml
# pages/stand.md (front matter)
rules:
- each: '!has(page.cups) || page.cups >= 0'
```

The rule reads: either the page has no `cups` field, or `cups` is at least zero. The first half matters, because `stand` itself has no `cups` and must stay writable.

### Step 3: a reflex that is waiting

Maya writes `supplier` with a `watch` entry. It names a page to listen to (`cooler`), a condition (`other.cups < 10`) and what to set when the condition holds. Nothing happens yet, because `cooler` holds 40.

```yaml
# pages/supplier.md (front matter, as written in step 3)
watch:
- on: cooler
  when: other.cups < 10
  set:
    order: '"Two bags of lemons, please. We are nearly out."'
    ordered: 'true'
order: Nothing needed yet.
ordered: false
```

The values under `set` are expressions, so a text value needs a second pair of quotes. `part.watch` is described in [reflexes](../primitives/reflexes.md).

### Step 4: the refusal

Sam writes `cups: -1`. The rule is false, so the write is not kept as a change. It is recorded as an empty commit with the reason, which is why the history in the next section has a line for it, and why `cooler` still reads 40.

```mermaid
flowchart LR
  S["sam writes cups: -1"] --> R{"rule on stand:<br/>cups >= 0?"}
  R -- "true" --> K["kept: a signed commit"]
  R -- "false" --> E["refused: an empty commit<br/>with the reason"]
  E --> C["cooler still reads 40"]
```

Schematic: what the runtime does with Sam's write.


> [!NOTE]
> A refusal is not an error that vanishes. It is an empty commit with `Kind: refused`, so a character that was refused can read what happened and write again. This is `law.write.only` at work: nothing outside the history happened, and a refused write is still history.


### Step 5: the reflex fires

Sam writes `cups: 4`. This is allowed, and it is below 10, so the supplier's watch fires in the same moment: the supplier writes its own page, signed as `supplier`, with an `order` and `ordered: true`. Nobody called it.

```console
$ conky --vault stand read supplier
---
watch:
- on: cooler
  when: other.cups < 10
  set:
    order: '"Two bags of lemons, please. We are nearly out."'
    ordered: 'true'
order: Two bags of lemons, please. We are nearly out.
ordered: true
---
The supplier is the farm down the road. Orders usually arrive within the hour, and the bags are always heavier than they look.
```

### Steps 6 and 7: a measure

The `daybook` page watches itself. On every write it sets `pressure` to `size / 400`, where `size` is the length of its own text. A short diary gives 0. After the long entry in step 7 it gives 2. A measure here is only a field written by a reflex, so the number is itself a recorded event and reading history never evaluates an expression. Pressure is described in [reflexes](../primitives/reflexes.md) and the rules page ([rules and reactions](../reference/rules.md)).

## The history

The whole demo is nine commits. The refusal is one of them.

```console
$ conky --vault stand log
9d9f04e 2026-11-29T04:23:09Z maya write stand
2a75bdc 2026-11-29T04:23:09Z maya write cooler
532efdf 2026-11-29T04:23:09Z maya write supplier
a1208f1 2026-11-29T04:23:09Z sam refused cooler rule: !has(page.cups) || page.cups >= 0 (from stand) is false from stand
f711011 2026-11-29T04:23:09Z sam write cooler
15dfd83 2026-11-29T04:23:09Z supplier write supplier cause f711011
ddbe016 2026-11-29T04:23:09Z maya write daybook
79e23a5 2026-11-29T04:23:09Z maya write daybook
efa32e3 2026-11-29T04:23:09Z daybook write daybook cause 79e23a5
$ conky --vault stand verify
ok: 9 commits verified
```

Three things to read off it:

1. Line 4 is the refusal, by `sam`, and it names the rule and the space it came from.
2. Line 6 is the supplier writing as itself, with `cause f711011`: the write by Sam that made it react. A reflex is always traceable to the write that triggered it.
3. `verify` replays the history and checks every signature. A page that was edited by hand would fail here.

## What conky provides here

| What you saw | Where it lives |
|---|---|
| Every change is a signed commit | [Pages and history](../primitives/history.md) |
| The rule, the `each`, the supplier's watch, the measure | [Reflexes](../primitives/reflexes.md) |
| `within: stand` handing a rule down | [Spaces](../primitives/spaces.md) |
| The `conky demo` command that played the steps | [The edge](../primitives/edge.md) and `part.cli.demo` in the [architecture index](../reference/architecture.md#part.cli.demo) |

## Where it stands

Built and tested: all of the above. The demo is driven by a data file, `src/conky/examples/lemonade.yaml`, read by `src/conky/demo.py`, so the narration and the writes cannot drift apart. A second shipped example, `team`, is listed by `conky demo --list`.

Not shown by this demo: a character that asks a model, a connector, or a refusal that makes a character think again. Those are in [Oregon Trail](oregon.md), [the house](sims.md) and [the city](gta.md).

## Try it

```bash
conky demo --list
conky demo lemonade --into stand
git -C stand log --oneline
conky --vault stand read supplier
conky --vault stand verify
```

The demo refuses to write into a folder that already exists, so choose a new `--into` each time. Then try to break it: write `cups: -5` to `cooler` as `sam` with the command below and read the refusal in the log. The keys sit beside the vault, and `--keys` wants an absolute path.

```bash
conky --vault stand --keys "$PWD/keys" write cooler 'cups=-5' --as sam
```
