+++
title = "Design: make it beautiful, and make it work for people"
order = 8
summary = "How to give a screen its own character instead of the look AI tools default to: pick a direction from the product, then fix spacing, colour, icons, words, type, layout, visuals and motion in that order. Plus the checks that make it usable by everyone."
+++

A private, fast app that is ugly or confusing does not get used. This page is for the person
asking an AI to build a screen, and for the AI building it. `ui.md` covers the code side (Dioxus,
glyphs, tokens); this covers how it should look and behave.

AI tools drift toward one look: purple gradients, glowing cards, emoji as icons, everything
centred. None of it is wrong on its own. Together it says nobody made a choice. The cure is to
make the choices, in order.

## 1. Pick a direction before you pick a colour

Write three lines first, and keep them in the repo so the next session follows them:

1. **Who uses it, where, and what for?** "A baker checking orders at 5 a.m. with floury hands."
2. **What world does it belong to?** Paper and bread, a night sky, a workshop bench. Take colour
   and mood from that world, not from a template.
3. **What is the one thing people should remember?** One rich visual or moment per screen. The
   rest stays quiet so it stands out.

The test: swap in another product's name. If the screen still fits, the direction is too vague.

If the product already has a brand, keep it. A real brand colour, purple included, is a choice.

## 2. Fix things in this order

Each step makes the next one easier, so do not start with the animation.

| Step | Do this | Instead of |
|---|---|---|
| **Spacing** | One scale in steps of 4 (4, 8, 12, 16, 24, 32, 48, 64). Small gaps inside a group, bigger gaps between groups. | `margin: 13px`, rows of different heights |
| **Colour** | One neutral ramp, one accent. Use the accent for the main action and little else. | Gradients, glows and five shades of the same hue |
| **Icons** | One line-icon set at one size (`rusty_symbols` or drawn SVG), or none. | Emoji as labels, a sparkle on anything AI |
| **Words** | Say what the thing does, with its own nouns. "Send the invoice." | "Supercharge your workflow", "Welcome back!" |
| **Type** | A few sizes and two or three weights. Figures that line up (`tabular-nums`). | Wide-spaced capitals, ten sizes on a page |
| **Layout** | Let one thing lead. Vary widths so the eye knows where to start. | A grid of equal cards, everything centred |
| **Visuals** | The product itself, or one clear picture of what it does. | Glossy blobs, stock robots, made-up screenshots |
| **Motion** | Last, and only where it explains something. | Pulsing badges, parallax, everything flying in |

Put every value in `rusty_tokens` overrides (`--rt-color-*` and friends), never as hex codes
spread through the code. That is what lets you change your mind in one place.

## 3. Motion has to earn its place

Before something moves, finish this sentence: "it moves so that you can see…" Good endings are
where it came from, what changed, that your tap was heard, or that real work is going on.

- Quick: about 120 to 180 ms for a press, 160 to 220 ms for a menu, under 500 ms for anything.
- Leaving is faster than arriving.
- Animate `transform` and `opacity`. Animating width, height or position is what stutters.
- Never fake progress. A loader is tied to real work, or it is not there (`ui.md` §3).
- Honour `prefers-reduced-motion`: take the movement away, keep the feedback.

## 4. Beautiful is not enough: does it work?

Check these with your own hands before you call a screen done.

- **Every state has a design:** empty, loading, error, offline, one item, a thousand items. Say
  what happened and what to do next. Offline is normal on this network, so treat it as a state,
  not a failure.
- **It works without a mouse.** Tab through it. You can always see where you are, and Escape
  closes what Enter opened.
- **It can be read.** Body text at least 4.5 to 1 contrast, 16 px or larger on a phone. Colour is
  never the only signal.
- **It can be touched.** Targets around 44 px, with space between them.
- **It can be heard.** Buttons have names and changes are announced (`rusty_a11y`).
- **It fits.** Try a 360 px phone, a wide monitor, a very long name and a language that reads
  right to left.
- **It tells the truth.** No invented numbers, reviews or customer counts. Mark example data as
  an example.
- **Mistakes can be undone.** Prefer undo to "are you sure?". Keep what someone typed when a save
  fails.

## 5. Make the pictures with Freehold

Freehold is our free creative suite, written in Rust. It runs on your own machine with no account
and no upload, and an AI agent can drive every tool. It is alpha: keep copies of important files,
and expect Windows and macOS to warn on first launch, because the builds are not code-signed yet.

Download it from [mata.network/freehold](https://mata.network/freehold/), or from the Releases page
of each tool's repository (`Remade-With-Rust/freehold-fig` and so on).

| You are making | Use |
|---|---|
| App and website screens, components, prototypes | **Fig** |
| Logos, icons, illustration | **Vector** |
| A logo or character that moves, sprites for a game | **Ani** |
| Motion graphics and titles | **Effect** |
| Edited pictures, or a library of photos | **Photo**, **Light** |
| Game and product art: painted textures, tiling materials, 3D parts | **Texture**, **Material**, **Solid** |
| Technical drawings and plans | **CAD** |
| Brochures and books, slides, documents, PDFs | **Design**, **Deck**, **Docs**, **PDF** |
| Sound and video | **Sound**, **Film** |
| The tables behind a price list or a chart | **Grid** |

The command line has the same shape in every tool, so learn it once:

```sh
freehold-vector-cli commands export      # find a command and its parameters
freehold-vector-cli describe <command>   # one command in full
freehold-vector-cli run --in logo.free-vector --cmd '<command>={...}'
freehold-vector-cli mcp                  # let an agent drive it, with no window open
```

- **Look commands up, do not guess them.** They change between releases, and `commands` is always
  right for the version you have.
- **Give the agent the project's asset folder, not your home folder.** `mcp --help` shows whether a
  tool can limit which files it reads and writes.
- **Save before the session ends.** Work in a headless session is lost unless something saves it.
- **Keep the source file beside the export.** You will want to change it later.

A good order for a screen: sketch it in Fig, build it in code, then walk through section 2 on the
running screen and put what you decide back into the tokens.

## 6. What to say to your AI

Paste this, with the first line filled in:

> This screen is for **[who]**, doing **[what]**, in **[where]**. Before changing code, propose a
> direction in three lines and list the parts that look generic. Then fix spacing, colour, icons,
> words, type, layout, visuals and motion, in that order. Put values in tokens. Show me the empty,
> loading, error and phone versions. Keep everything that works today working.

Then look at it yourself, on a real phone. Your AI can measure contrast. It cannot tell you
whether a baker would smile.

## Credit

The idea of fixing a generated-looking screen pass by pass, several of the signs in the table, and
some of the starting values are adapted from [unslop](https://github.com/heydamir/unslop) by Damir
Sokolovsky ([heydamir.design](https://heydamir.design/unslop)), licensed
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Those parts stay under that licence, and
the credit must travel with them. The wording here is ours. For the full method, with palettes,
type scales, right-to-left guidance and scripts, use unslop itself.
