---
kind: reference
title: Design
status: current
date: 2026-11-29
source: maintainers
---

# Design

## Overview

Everything a person sees of conky, the schematic figures, the demo recording and the viewer's drawn trials, is drawn from one token file, `src/conky/tokens.json`. It holds a monochrome ground, five pens that carry meaning, weights, dashes, sizes, spacing, type stacks, a symbol for each concept and nine port colours. The benchmark charts are drawn with a maintained Plotly template, and the five pens are that template's five colours. Nothing a model is shown is in scope: a prompt is text, not design. This page lists every token with its value, states the rules for figures, and says how this documentation site uses the tokens.

By day a figure reads like a page of a printed scientific magazine, and by night like a console. It is almost monochrome, and a pen appears only where it carries meaning, as a mark or a line and never as a word.

<p align="center"><img src="../assets/figures/writegate.svg" alt="The write gate: nine checks in order, a refusal branch to an empty signed commit, and a signed write commit at the end, drawn in monochrome with coral for the refusal and yellow, teal, green and mint where they carry meaning." width="760"></p>

Schematic: a figure in the house style. Ink and mute carry the structure, and each pen marks one meaning.

## Philosophy

The design follows the [paradigms](../paradigms.md) and the tenets that matter to a reader. [Few parts, much said](../philosophy.md#few-parts-much-said) becomes five pens and no more: a pen is never added, and its colour changes only when the chart template's does. [Evidence, not scripts](../philosophy.md#evidence-not-scripts) becomes tests over the tokens: the pens match the installed chart template, each light value follows one stated rule, every pen clears a contrast floor, and the figures shown on the README set no text below 11 pixels. [No debt](../philosophy.md#no-debt) becomes one source: a colour, weight or size is read from `tokens.json`, never copied by hand into a figure. Decisions [0046](../decisions/0046-figures-are-drawn-from-the-shared-tokens.md) and [0061](../decisions/0061-figures-take-the-chart-themes-colours.md) record the tokens, and [0048](../decisions/0048-charts-are-drawn-by-plotly-and-words-sit-in-markdown.md) and [0057](../decisions/0057-charts-use-plotlys-built-in-themes-and-default-styles.md) record the charts.

## Paradigms

| Paradigm | In practice |
|---|---|
| Colour is meaning | Ink draws structure. A pen draws one of five meanings: added, refused, heard, kept, thought. A reader who learns the five reads every figure. |
| Light and dark are one drawing | Every figure has a look for each ground, checked on `#ffffff` and on `#0d1117`. |
| Text is text | A heading, label or sentence is never an image. Words about a figure sit in Markdown beside it. |
| One source | The token file is read by the figure tooling, the viewer and the chart kit. Nobody picks a colour by eye. |

## Ground

| Token | Light | Dark | Used for |
|---|---|---|---|
| `paper` | <span style="display:inline-block;width:14px;height:14px;background:#fbfaf7;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#fbfaf7` | <span style="display:inline-block;width:14px;height:14px;background:#030620;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#030620` | the cross on a filled mark; the page a figure is checked against |
| `ink` | <span style="display:inline-block;width:14px;height:14px;background:#141413;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#141413` | <span style="display:inline-block;width:14px;height:14px;background:#f2f2ef;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#f2f2ef` | text, strokes, axes, frames |
| `mute` | <span style="display:inline-block;width:14px;height:14px;background:#595854;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#595854` | <span style="display:inline-block;width:14px;height:14px;background:#a3a7ad;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#a3a7ad` | secondary text, at the small size or larger |
| `sunken` | <span style="display:inline-block;width:14px;height:14px;background:#f1f0ec;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#f1f0ec` | <span style="display:inline-block;width:14px;height:14px;background:#0b1038;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#0b1038` | a surface that owns its page, one step down |
| `raised` | <span style="display:inline-block;width:14px;height:14px;background:#ffffff;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#ffffff` | <span style="display:inline-block;width:14px;height:14px;background:#070b2c;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#070b2c` | a surface that owns its page, one step up |
| `hair` | <span style="display:inline-block;width:14px;height:14px;background:#c9c8c3;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#c9c8c3` | <span style="display:inline-block;width:14px;height:14px;background:#2c3568;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#2c3568` | gridlines and leaders only, never text or data |

The dark ink is a neutral near-white because the figures sit on GitHub's own dark page, `#0d1117`, where a neutral white reads best.

## Pens

| Pen | Meaning | Light | Dark | Used for |
|---|---|---|---|---|
| `mint` | `thought` | <span style="display:inline-block;width:14px;height:14px;background:#2a7763;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#2a7763` | <span style="display:inline-block;width:14px;height:14px;background:#7bc5af;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#7bc5af` | a model's thought |
| `coral` | `refused` | <span style="display:inline-block;width:14px;height:14px;background:#a43000;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#a43000` | <span style="display:inline-block;width:14px;height:14px;background:#fa7851;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#fa7851` | a refusal; the focus |
| `green` | `kept` | <span style="display:inline-block;width:14px;height:14px;background:#04996d;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#04996d` | <span style="display:inline-block;width:14px;height:14px;background:#83fbc8;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#83fbc8` | what was kept or passed; success |
| `yellow` | `added` | <span style="display:inline-block;width:14px;height:14px;background:#9c7900;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#9c7900` | <span style="display:inline-block;width:14px;height:14px;background:#fed56b;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#fed56b` | something a character added; a warning |
| `teal` | `heard` | <span style="display:inline-block;width:14px;height:14px;background:#025b6a;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#025b6a` | <span style="display:inline-block;width:14px;height:14px;background:#4c9bad;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#4c9bad` | what is heard; information |

The pens are the five series colours of the Minty chart template, in its order, so a figure and a chart share one palette ([decision 0061](../decisions/0061-figures-take-the-chart-themes-colours.md)). The dark value is the template's colour. The light value is derived from it by one rule, kept in the token file as `pen_light` and never picked by hand: the colour in OKLCH with its lightness multiplied by 0.67, its hue kept, and its chroma lowered only as far as sRGB needs, in steps of 0.001. The pastels need it: on white the green and the yellow are about 1.3 to 1. A test holds both agreements, the pens with the installed template and each light value with the rule.

Five pens only. A pen draws marks and lines that carry meaning: an edge, a frame, a rule beside a row, a line under a name, a filled mark, a symbol. It never colours a word. Every pen clears 3 to 1 on each ground it is drawn on, in both looks.

The `meaning` section of the file maps each meaning to its pen: `added` to yellow, `refused` to coral, `heard` to teal, `kept` to green and `thought` to mint. A test holds that every meaning names a pen and every pen carries one.

## Ports

The ports of a drawn trial are a carve-out from the pens ([decision 0059](../decisions/0059-ports-are-bright-labelled-blocks-on-paired-boards.md)): nine bright block colours in the `port` section, one for each kind of port, each carrying a white name (`label`) at 4.5 to 1. They are not Minty's and do not change with it.

| Port | Light | Dark |
|---|---|---|
| `heard` | <span style="display:inline-block;width:14px;height:14px;background:#573ffe;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#573ffe` | <span style="display:inline-block;width:14px;height:14px;background:#5b4cff;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#5b4cff` |
| `refused` | <span style="display:inline-block;width:14px;height:14px;background:#d00b54;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#d00b54` | <span style="display:inline-block;width:14px;height:14px;background:#d21055;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#d21055` |
| `wrote` | <span style="display:inline-block;width:14px;height:14px;background:#9c4700;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#9c4700` | <span style="display:inline-block;width:14px;height:14px;background:#a04c00;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#a04c00` |
| `kept` | <span style="display:inline-block;width:14px;height:14px;background:#00837b;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#00837b` | <span style="display:inline-block;width:14px;height:14px;background:#00837b;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#00837b` |
| `asks` | <span style="display:inline-block;width:14px;height:14px;background:#aa04d7;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#aa04d7` | <span style="display:inline-block;width:14px;height:14px;background:#af14dc;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#af14dc` |
| `writes` | <span style="display:inline-block;width:14px;height:14px;background:#006e29;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#006e29` | <span style="display:inline-block;width:14px;height:14px;background:#1b7b36;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#1b7b36` |
| `connector` | <span style="display:inline-block;width:14px;height:14px;background:#525d78;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#525d78` | <span style="display:inline-block;width:14px;height:14px;background:#606b87;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#606b87` |
| `hands` | <span style="display:inline-block;width:14px;height:14px;background:#d008a4;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#d008a4` | <span style="display:inline-block;width:14px;height:14px;background:#d008a4;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#d008a4` |
| `shows` | <span style="display:inline-block;width:14px;height:14px;background:#7d7800;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#7d7800` | <span style="display:inline-block;width:14px;height:14px;background:#7d7800;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#7d7800` |
| `label` | <span style="display:inline-block;width:14px;height:14px;background:#ffffff;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#ffffff` | <span style="display:inline-block;width:14px;height:14px;background:#ffffff;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#ffffff` |

A port with something plugged in is a solid block with its name in white. A port with nothing plugged in has no fill and no edge on three sides: it is a solid bar in its kind's colour along the edge that touches the cell, `port.idle_bar` (0.2) of the port's depth, with its name in ink in the room left. A chip that names such a port is the same, with the bar on its leading edge.

### Sockets

A socket is the kind of port, with the pen its meaning takes and the word the viewer prints.

| Socket | Pen it takes | Word | Prefix |
|---|---|---|---|
| `heard` | `heard` | heard | `hr` |
| `refused` | `refused` | turned away | `ta` |
| `wrote` | `added` | wrote | `wr` |
| `kept` | `kept` | kept | `kp` |
| `asks` | `thought` | asks | `as` |
| `writes` | `added` | writes into | `wi` |
| `connector` | `heard` | connector | `cn` |
| `hands` | `added` | hands down | `hd` |
| `shows` | `kept` | shows | `sh` |

## Symbols

Each concept has an icon name for the viewer, a one-character text mark for plain text, and a word.

| Concept | Icon | Text mark | Word |
|---|---|---|---|
| `space` | `square-dashed` | `[]` | space |
| `character` | `user` | `@` | character |
| `note` | `sticky-note` | `=` | note |
| `page` | `file-text` | `-` | page |
| `provider` | `cpu` | `%` | provider |
| `measure` | `gauge` | `~` | measure |
| `reflex` | `zap` | `*` | reflex |
| `screen` | `monitor` | `#` | screen |
| `hands` | `hand` | `&` | hands |
| `connector` | `plug` | `+` | reaches |
| `term` | `tag` | `'` | term |
| `fields` | `hash` | `:` | fields |
| `rule` | `shield` | `!` | rule |
| `hears` | `ear` | `)` | listens for |
| `refusal` | `ban` | `x` | turned away |
| `thought` | `message-circle` | `?` | answered |
| `kept` | `eye` | `o` | kept or shown |

## Weights, dashes, sizes, space

| Weight | hair | fine | base | bold | heavy |
|---|---|---|---|---|---|
| Stroke width | 0.8 | 1.2 | 1.6 | 2.4 | 3.2 |

| Dash | dot | short | long |
|---|---|---|---|
| Pattern | `1 3` | `3 3` | `6 3` |

| Size | micro | small | base | large | display |
|---|---|---|---|---|---|
| Points | 7 | 8.5 | 10 | 12 | 22 |

| Space | hair | fine | base | wide | far |
|---|---|---|---|---|---|
| Units | 2 | 4 | 8 | 16 | 32 |

Radius is `0` and there are no shadows (`none`) in the drawn tokens.

## Type

| Stack | Faces | Used on |
|---|---|---|
| `text` | Newsreader, Iowan Old Style, Palatino, Georgia, serif | Surfaces that own their page, such as the viewer. |
| `label` | Doto, JetBrains Mono, monospace | Dot-matrix labels on surfaces that own their page. |
| `code` | JetBrains Mono, monospace | Code and tabular numbers on such surfaces. |
| `embedded_text` | -apple-system, BlinkMacSystemFont, Segoe UI, Noto Sans, Helvetica, Arial, sans-serif | Text in a figure that sits on GitHub or on this site. |
| `embedded_code` | ui-monospace, SFMono-Regular, SF Mono, Menlo, Consolas, Liberation Mono, monospace | Code in such a figure. |

A README image cannot load a web font, so a front-page figure sets its text in the faces GitHub renders the page in, named once on the figure's root. The serif and dot-matrix stacks belong to surfaces that own their page.

## Words

The `words` section holds the fixed phrases a drawn trial prints, so the viewer and the figures say the same thing: `holds`: holds, `bound`: bound by, `when`: when, `then`: then, `each`: for every page within, `itself`: for itself, `from`: from, `within`: within, `aka`: aka, `more`: more, `members`: members, `idle`: nothing plugged in, `ports`: ports.

## Charts

A benchmark chart is drawn by Plotly with the Minty figure templates from `dash-bootstrap-templates`: `minty` for the light file and `minty_dark` for the dark file. It keeps Plotly's default style for its chart type. The colours of its marks, its layout, its legends and its text sizes are the template's. A maintained theme beats a hand-made one.

One small overlay for each look, in `bench/kit.py`, sits on top of each template so a chart can stand on a README page in either mode: a transparent ground, so GitHub's own page colour shows; the faces GitHub renders the page in (`type.embedded_text`); tight margins; no outline on a bar; and a fixed export width. Harnesses are listed in one order, the subject first, so the template's colour sequence gives the subject its first colour in every chart.

Words and rules are monochrome. Every word on a chart (axis titles, tick values, legend names, the label on the goal line) is the look's `color.ink`, and every axis line, tick and gridline is its `color.mute`. Colour is carried only by the marks. Minty's colours are pastels, and on GitHub's white page its light green and yellow marks are pale ([decision 0060](../decisions/0060-charts-take-the-minty-theme-with-monochrome-text.md) gives the numbers). The marks are not held to the contrast floor of a schematic figure, and the text is, through the ink token.

## Figure rules

These rules hold for every schematic figure in the README and in these docs. A test enforces the ones marked measured, and a reviewer holds the rest.

| Rule | Held by |
|---|---|
| Text is text. A heading, label or sentence is never an image. | review |
| Every colour, weight, dash and size comes from the tokens. A figure repeats a token value as a named variable and never invents one. A chart takes its colours from its Plotly template. | measured for chart drawing code, review for figures |
| Backgrounds are transparent. A figure paints no paper. | review |
| Text is ink, or mute where it is secondary. No word is set in a pen or lettered on one. | review |
| A schematic's text clears 4.5 to 1 against the page it is shown on, and a stroke 3 to 1. | measured for the README figures |
| No text is smaller than about 11 pixels at the width the figure is shown. | measured for the README figures |
| Words about a figure sit in Markdown: a heading above, one caption line below that opens with `Schematic`, `Example` or `Data`, and alt text that describes the picture in a full sentence. | review |
| Separate with space, not rules. Lines appear only inside tables and charts. | review |
| A caption says what a figure shows, not what kind of figure it is. A number keeps its conditions beside it. | review |
| Brand marks keep their own colours: the sponsor wordmark and the three-band ornament are exempt from the colour audit, by name. | measured |

## Making a figure for these docs

A figure is one SVG file in `docs/assets/figures/`, with a lowercase name of one word where possible. It carries both looks in itself: the light token values as CSS variables on `:root`, and the dark values in an `@media (prefers-color-scheme: dark)` block, so one file follows the reader's setting.

```xml
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 880 200" role="img" aria-labelledby="t">
<title id="t">A sentence that says what the figure shows</title>
<style>
:root{--ink:#141413;--mute:#595854;--raised:#ffffff;--coral:#a43000}
@media (prefers-color-scheme: dark){:root{--ink:#f2f2ef;--mute:#a3a7ad;--raised:#070b2c;--coral:#fa7851}}
svg{color:var(--ink);font-family:-apple-system,BlinkMacSystemFont,'Segoe UI','Noto Sans',Helvetica,Arial,sans-serif}
text{fill:var(--ink);font-size:12px}
.bx{fill:var(--raised);stroke:var(--ink);stroke-width:1.2}
.re{fill:none;stroke:var(--coral);stroke-width:2}
</style>
<rect x="20" y="20" width="160" height="60" rx="8" class="bx"/>
<text x="36" y="54">write</text>
<rect x="20" y="20" width="160" height="60" rx="8" class="re"/>
</svg>
```

Embed it with a centred image, a full-sentence alt text, and a caption line:

```markdown
<p align="center"><img src="../assets/figures/gate.svg" alt="A write meets a rule and is refused." width="760"></p>

Schematic: a refused write leaves the page unchanged and the history one commit longer.
```

The README's older figures come as a pair, `name.light.svg` and `name.dark.svg`, switched with a `<picture>` element and `prefers-color-scheme`. Either form is correct. Parse every SVG before committing it, for example `python -c "import xml.dom.minidom,sys;xml.dom.minidom.parse(sys.argv[1])" gate.svg`.

## How this site uses the tokens

The documentation site is [docsify](https://docsify.js.org), styled like a GitHub repository page. Its stylesheet is `docs/assets/site/theme.css`, and a small plugin, `docs/assets/site/plugin.js`, adds the page header, GitHub alerts and diagrams.

| Layer | Source | Carries |
|---|---|---|
| Page body | `github-markdown-css` 5.8.1, GitHub's own Markdown stylesheet | Headings, tables, code, lists: the page reads like a README on GitHub. |
| Shell | `theme.css`, using GitHub's Primer colours (`--fg`, `--fg-muted`, `--fg-accent`, `--bg`, `--bg-muted`, `--border` and friends) | The header bar, sidebar, search, page header, pagination. |
| Meaning | `theme.css`, `--pen-added`, `--pen-refused`, `--pen-heard`, `--pen-kept` and `--pen-thought`, with the pens' light and dark values from this page | Anything that carries one of the five meanings. |
| Figures | SVG files with their own style block | Their own looks, from the same token values. |
| Alerts and diagrams | `plugin.js` | `> [!NOTE]`, `> [!TIP]`, `> [!IMPORTANT]`, `> [!WARNING]` and `> [!CAUTION]` as on GitHub, and `mermaid` blocks that follow the light or dark scheme. |

The split is deliberate. The shell is GitHub's, so a reader moving between the repository and the site meets one look. The pens are conky's, so a coral line means a refusal in a figure and in a styled callout alike. Light and dark follow the reader's system setting through `prefers-color-scheme`, as GitHub does, with no toggle.

The pens in the shell are the same values as the token file:

| Variable | Light | Dark |
|---|---|---|
| `--pen-added` | <span style="display:inline-block;width:14px;height:14px;background:#9c7900;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#9c7900` | <span style="display:inline-block;width:14px;height:14px;background:#fed56b;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#fed56b` |
| `--pen-refused` | <span style="display:inline-block;width:14px;height:14px;background:#a43000;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#a43000` | <span style="display:inline-block;width:14px;height:14px;background:#fa7851;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#fa7851` |
| `--pen-heard` | <span style="display:inline-block;width:14px;height:14px;background:#025b6a;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#025b6a` | <span style="display:inline-block;width:14px;height:14px;background:#4c9bad;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#4c9bad` |
| `--pen-kept` | <span style="display:inline-block;width:14px;height:14px;background:#04996d;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#04996d` | <span style="display:inline-block;width:14px;height:14px;background:#83fbc8;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#83fbc8` |
| `--pen-thought` | <span style="display:inline-block;width:14px;height:14px;background:#2a7763;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#2a7763` | <span style="display:inline-block;width:14px;height:14px;background:#7bc5af;border:1px solid #8886;border-radius:3px;vertical-align:-2px"></span> `#7bc5af` |

Every page has frontmatter (`kind`, `title`, `status`, `date`, `source`), which the plugin turns into a header row with the kind as a label and the date at the right. A status other than `current` shows as a warning label.

## Not built

- Embedded fonts.
- Figures that stay legible at a phone width of about 360 pixels, where the schematics' smallest text lands near 5 pixels.
- A visual audit of the docs figures: the measured checks above cover the README figures and the charts, and the figures made for these docs are held by review.
