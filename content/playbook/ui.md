+++
title = "UI: Dioxus, the chrome crates, and a design that does not look generated"
order = 7
summary = "One codebase for web, desktop and mobile with Dioxus 0.7 and its expensive footguns, the glyph/token/accessibility crates to take before the first component, the staged-progress pattern, and the design rules that keep a screen from looking AI-generated."
+++

One codebase across web, desktop (Windows, macOS, Linux) and mobile (iOS, Android).
"Cross-platform" means all of them; "works on my target" is not working. Remember the ordering
rule from `architecture.md` §2: **the operation exists before the button**. This page is about
the button.

## 1. Chrome first: do not hand-roll glyphs, colours or ARIA

Take the three chrome crates before your first component. They are `no_std` and wasm-checked,
and each installs rusty_alloc by default (opt out with `default-features = false` if your app
declares its own allocator).

```toml
rusty_symbols = "<what cargo add writes>"
rusty_tokens  = "<what cargo add writes>"
rusty_a11y    = "<what cargo add writes>"
# or all three in one, by git at a release tag (thoth on crates.io is someone else's):
# thoth = { git = "https://github.com/Remade-With-Rust/thoth", tag = "vX.Y.Z" }
```

- **`rusty_symbols`: glyphs as named constants.** Source files stay ASCII (`\u{...}` escapes), so
  an encoding round trip cannot garble your icons, and text presentation is pinned so a web view
  shows the same glyph everywhere.
- **`rusty_tokens`: the theme contract.** Token names are the CSS API (`--rt-color-fg`). The
  defaults are neutral; apps override them in CSS. `css::root_sheet()` emits the `:root` block.
- **`rusty_a11y`: chrome a screen reader can hear.** Labelled glyphs, and polite or assertive live
  regions for "saved", "offline" and "syncing". HTML string builders, no DOM crate, no JavaScript.

## 2. Dioxus 0.7 footguns that cost hours

**A dynamic `style:` does not re-apply on re-render; a dynamic `class:` does.**

```rust
// does not update when `active` changes:
div { style: if active() { "color: red" } else { "color: gray" } }
// updates correctly:
div { class: if active() { "text-accent border-b border-accent" } else { "text-fg/50 border-b border-transparent" } }
```

Symptom: a tab "reverts to the old look" on click even though the signal changed. Drive visual
state with classes; if you truly need a dynamic inline style, change the element's `key` to force
a remount.

**A prebuilt `tailwind.css` makes new utility classes silently do nothing.** A class added in RSX
that is not in the compiled file has no effect and no error. Search the file for it (with `-F`,
because of escaped dots) before blaming your logic, and regenerate Tailwind.

**What `dx serve` serves decides where files go:**

| You have | Result |
|---|---|
| `asset!("/assets/x.css")` | a hashed path, served |
| a file in `assets/` not referenced through `asset!()` | 404 in dev; only appears in a static build |
| anything in `public/` | served as-is at the web root |

Put runtime, uploaded and static files in `public/` so the same path works in dev and in the
built bundle.

**`[web.resource.dev]` scripts are injected only during `dx serve`**, never in a release build.

**Scripts in `<head>` run before `<body>` exists.** Defer DOM work:

```js
function mount(){ /* touch document.body here */ }
if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", mount); else mount();
```

**RSX interpolation:** compute display values before `rsx!` and interpolate a plain binding;
`for` in RSX takes nodes, not statements.

**Big inline JS or HTML: a const plus `.replace()`, never `format!`** (which needs every brace
doubled). Check generated JavaScript with `node --check`.

**Desktop is a system web view.** A localhost iframe inside it can be blocked by origin rules, and
third-party OAuth flows cannot run inside it; open those in the system browser. (mID sign-in
avoids that class of problem.)

## 3. The staged-progress pattern

A button that spawns a multi-stage task and changes nothing on screen is bad UX and impossible to
debug: you cannot tell a stall from a no-op from a wrong mode. Give the task a `Signal<Progress>`
and update it at each real stage (each retry, each poll), and make the failure state say what
happened ("no device paired" tells you instantly you are in a mock mode). A progress view *is* a
diagnostic. `Signal` is `Copy`: capture it into the spawned task by value and `.set()` from there.

## 4. Patterns worth copying

- **Multi-phase flows in one component:** return early by state, most terminal first (outcome,
  then pending input, then live view, then the start screen).
- **Live counters from a channel:** spawn one task when the flow starts, re-check that the flow is
  still active before processing each event, and treat a `Lagged` error as "keep going".
- **Closing a dialog from a task:** write the global signal directly instead of threading an
  event handler into the task.

## 5. A design that does not look generated

Screens built quickly with AI tools tend to share the same tells: purple gradients, glows,
gradient text, emoji used as icons, "New" badges with sparkles, and uneven spacing. Before a
screen ships:

- Pick a direction from the product itself (who uses it, where, for what), not from a template.
- Fix spacing first: one spacing scale, applied everywhere.
- Colour from tokens (`rusty_tokens` overrides), never hex literals scattered in RSX.
- Icons from `rusty_symbols` or drawn SVG, never emoji as labels.
- One rich, memorable visual per screen, with quiet chrome around it.
- Plain, specific words on buttons and empty states.

## 6. The UI is a client, not the boundary

The process holding the vault key, the database or the provider keys is the trust boundary
(`architecture.md` §6). A UI relays intent over localhost and never holds keys. Gate that path
with a per-session token, a localhost bind and explicit CORS.
