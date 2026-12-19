---
name: use-protection-please
description: >-
  Static security-posture audit against a fixed registry (41 hardening + 14 compliance
  gates): a plan file per unit and a rendered README status table. Use to harden a
  codebase, check release readiness, or answer what security work is left. NOT live
  attack testing or diff review.
---

# use-protection-please — the recursive hardening audit

One skill, three artifacts, in this order:

1. **The audit** — every unit measured against the fixed gate registry in
   [CHECKLIST.md](CHECKLIST.md). Evidence, not vibes.
2. **The plan file** — `docs/plans/use-protection-please.md` in every unit, in
   **identical structure** so any two units diff cleanly.
3. **The README table** — a marker-delimited block at the bottom of each README,
   rendered by script from the plan file, showing Incomplete / Scheduled / Completed.

The full standard the gates come from is [STANDARD.md](STANDARD.md). Read it when you
need a gate's rationale or the technique behind it; the registry is enough to run an audit.

> **The plan file is the single source of truth.** The README table is generated output.
> Never hand-edit the README block — edit the plan file and re-run the renderer. Anything
> you type between the markers is destroyed on the next render, by design.

---

## 0. Configure the run (30 seconds, do not skip)

Ask, or infer and state your assumption:

| Setting | Default | Notes |
|---|---|---|
| **Roots** | the repo root | One repo, a portfolio of repos, or a subtree. |
| **Units** | workspace root + every member with its own README | A "unit" is anything that owns a README. |
| **Tier per unit** | inferred (§1.2) | Decides which gates apply. |
| **Depth** | `survey` | `survey` = static evidence only (files, config, grep). `deep` = also run the tools. |
| **Mirrors** | discovered (§1.1a) | Every other README that shows this unit to humans. All get the block. |
| **Portfolio name** | repo/org name | Substituted into the plan header. |

`survey` depth is the right default for a first pass over many units — it is minutes, not
hours, and it is honest: a gate whose tool you did not run is `Incomplete`, never
`Completed`. Only claim `Completed` from a probe you actually executed or a file you
actually read.

---

## 1. The audit

### 1.1 Discover units

```powershell
# Rust workspace members that own a README
cargo metadata --no-deps --format-version 1 | ConvertFrom-Json |
  ForEach-Object { $_.packages } | Select-Object name, manifest_path
```

Fall back to: every directory containing a manifest (`Cargo.toml`, `package.json`,
`pyproject.toml`) **and** a `README.md`. The repo root is always a unit.

### 1.1a Discover the unit's mirrors — do not skip this

A unit usually shows itself to humans in more than one place, and the block is required in
**all** of them (§3.1). Mirrors are easy to miss because nothing in the crate points at
them structurally — on the pilot, the landing repo was found only by noticing a sentence in
the README. Run the checks instead of relying on that:

```powershell
# 1. The README's own prose - landing pages almost always cross-link
Select-String -Path README.md -Pattern "standalone|landing|github\.com/" | Select-Object -First 5

# 2. Manifest metadata pointing somewhere other than the monorepo
Select-String -Path Cargo.toml -Pattern "^(repository|homepage|documentation)"

# 3. A same-named repo in the org (the usual landing-page convention)
gh repo list <org> --limit 100 --json name,description | ConvertFrom-Json |
  Where-Object { $_.name -match "<crate-name-without-prefix>" }

# 4. Is it published? Then the registry page is a mirror too
cargo search <crate-name> --limit 1
```

Record every hit in the plan file's **Mirrors** header field. Anything listed there must be
re-rendered whenever the plan file changes — that field is the only thing telling the next
auditor a mirror exists.

### 1.2 Assign a tier

Proportionality is the whole reason the standard is survivable. Tier decides which gates
are in the denominator:

| Tier | What lands here | Gates |
|---|---|---|
| **critical-path** | Parsers, decoders/codecs, network + P2P, crypto, identity, anything eating untrusted bytes | All 41 |
| **standard** | Application logic, orchestration, CLI binaries | All except `critical`-only gates |
| **utility** | Pure helpers, internal glue, dev tooling, no untrusted input | The `all`-tier gates only |

State the tier and the one-line reason in the plan header. A unit that eats bytes from
outside the process is **critical-path**, no matter how small it is.

### 1.3 Gather evidence

Work the registry in [CHECKLIST.md](CHECKLIST.md) top to bottom. Every gate carries a
probe and a pass criterion. `scripts/collect_evidence.ps1` runs the cheap static half in
one pass and prints a per-gate observation you can paste straight into the Evidence
column. It observes; it never assigns a status.

```powershell
& "$env:USERPROFILE\.claude\skills\use-protection-please\scripts\collect_evidence.ps1" -Unit .
& "$env:USERPROFILE\.claude\skills\use-protection-please\scripts\collect_evidence.ps1" -Unit crates/foo -Deep -Json
```

`-Deep` additionally runs the tool probes (audit, geiger, clippy, Miri, careful) — slow,
and the only way an outcome gate earns `Completed`. `-Json` emits the observations as an
object for scripting. The script is ASCII-only on purpose: Windows PowerShell 5.1 reads a
BOM-less `.ps1` as ANSI, and one em dash decodes into a quote that eats the rest of the
string.

Rules for the Evidence column, in force for every row:

- **Point at something checkable** — a path, a command + its verdict, a CI job name, a
  commit. `"looks fine"` is not evidence and the row stays `Incomplete`.
- **A tool you did not run is not a pass.** `survey` depth can only ever confirm
  configuration gates (a file exists, a policy is set), never outcome gates (`cargo deny
  check` is clean).
- **Never edit a gate's ID or wording.** IDs are the join key between plan files, the
  renderer, and any history. New needs get new IDs appended, never a renumber.

### 1.4 Assign a status

Exactly four tokens are legal in the Status cell:

| Token | Means | Counts toward |
|---|---|---|
| `Incomplete` | Not done, or not evidenced | denominator |
| `Scheduled` | Committed to, with an owner **and** a date in the Target column | denominator |
| `Completed` | Evidenced pass | numerator + denominator |
| `N/A` | Gate does not apply to this unit — requires a one-line reason in Evidence | **excluded from both** |

`Scheduled` without a date in Target is `Incomplete`. This is the one rule that keeps the
table from becoming a wishlist; the renderer enforces it and will tell you which rows it
demoted.

> **Note on `N/A`**: the progress bar counts three statuses. `N/A` is the fourth, and it
> exists because a tier system without an escape hatch turns into 41 fake
> `Completed` rows on a utility crate. It is excluded from the totals and shown
> separately, so it can never flatter the percentage.

---

## 2. The plan file

Copy [templates/use-protection-please.md](templates/use-protection-please.md) to
`<unit>/docs/plans/use-protection-please.md` (create `docs/plans/` if absent), fill the
header, and set the Status/Evidence/Target cells.

**Identical structure is a hard requirement.** Every plan file carries all 41 rows, in
registry order, under the same twelve phase headings, whatever the tier — a gate the tier
excludes is `N/A`, not a deleted row. That is what makes two units diffable and what lets
one renderer serve every repo.

Only these parts of the file are free-form: the threat sketch, the Scheduled work notes,
the residual-risk register, and the waivers. The checklist tables are structured data.

### Re-running the audit later

Re-audit **in place**: update Status/Evidence/Target, bump `Audited` in the header, and
append a dated line to the Audit log at the bottom. Do not regenerate the file from the
template — that discards the evidence trail and every scheduled date. The registry is
recursive by design (STANDARD.md §13): each pass should move rows rightward and tighten
the evidence on rows already `Completed`.

---

## 3. The README table

Rendered, never hand-written:

```powershell
python ~/.claude/skills/use-protection-please/scripts/render_readme_table.py `
  --plan docs/plans/use-protection-please.md --readme README.md
```

Sweep a whole portfolio in one pass, and verify in CI:

```powershell
python .../render_readme_table.py --all --root .          # write every unit
python .../render_readme_table.py --all --root . --check  # exit 1 if any README is stale
```

The script:

- parses every `| H-xx | … |` row out of the plan file, grouped by its `###` phase heading;
- demotes dateless `Scheduled` rows to `Incomplete` and reports it;
- rewrites only the text between `<!-- HARDENING-TABLE:BEGIN … -->` and
  `<!-- HARDENING-TABLE:END -->`, appending the block at the end of the README if the
  markers are absent;
- is idempotent — running it twice produces a byte-identical README, which is what makes
  `--check` usable as a CI gate.

The rendered block is specified in [templates/readme-table.md](templates/readme-table.md).

**For CI, vendor the renderer.** `~/.claude/skills` is not visible to a CI runner, so copy
`scripts/render_readme_table.py` into the repo (`tools/render_hardening_table.py`) and run
the `--check` form from there. It is stdlib-only, so the copy carries no dependencies.

### 3.1 Mirrored READMEs — the block lives in every face of the unit

A unit often has more than one README pointed at humans: the crate README in the
monorepo, a **standalone landing repo** (`org/<name>`), and the **crates.io page**. The
hardening block is **required in all of them**. A landing page that omits it is claiming a
cleaner security posture than the crate has, purely by being the page people actually read.

The rules that keep mirrors honest:

1. **One plan file, many renders.** Never copy `use-protection-please.md` into the mirror.
   Two copies in two repos drift, and then the tables disagree with nobody noticing. The
   mirror renders from the *same* plan file.
2. **Absolute link in the mirror** via `--link`. A relative `docs/plans/...` path is
   meaningless in another repo, and **relative links do not resolve on crates.io at all**:

   ```powershell
   python render_readme_table.py --plan <mono>/crates/foo/docs/plans/use-protection-please.md `
     --readme <landing>/README.md `
     --link "https://github.com/<org>/<repo>/blob/<ref>/crates/foo/docs/plans/use-protection-please.md"
   ```
3. **Pin the `<ref>` so it cannot die.** A branch URL breaks the moment the branch is
   deleted, and a `master` URL 404s until the audit merges. For a page that is live to the
   public, pin the **commit SHA** — it always resolves. Re-render to the default-branch URL
   once the audit lands there.
4. **Additive only.** A landing page is curated separately from the crate README. Render
   the block into it; never mirror the whole file over it. Verify `git diff --numstat`
   shows `N 0` — any deletion means you overwrote someone's positioning copy.
5. **Re-render every mirror in the same pass.** A stale mirror is worse than no mirror: it
   reports a hardening posture the unit no longer has. Mirrors are listed in the plan
   file's header so the next auditor knows what to re-render.

### 3.1a The Architect credit

The block's last line names the person accountable for the unit's security design:

```
**Architect** — [Name](https://link-to-them)
```

It is read from the plan file's `**Architect**:` header field, so **each unit names its
own** and the credit travels with the audit into every mirror. Markdown passes through, so
a link works. `--architect` overrides it for a one-off render; omit the field entirely and
the line is simply absent rather than empty. Never hardcode a person into the renderer -
an architect who has moved on should be changed in one plan file, not in a script.

### 3.2 Where the block has to land

Rendering it is not shipping it. The block's whole purpose is to be **read**, and a table
sitting on a side branch is read by nobody:

- **A landing repo's block belongs on its default branch.** That page *is* the product's
  front door; the block is invisible anywhere else. This is the one place where a side
  branch defeats the point.
- **A monorepo crate README follows the repo's normal flow** — branch and PR if that is how
  the repo works. It is one file among thousands and nobody browses it directly.
- **Published pages update on publish.** crates.io (or npm, PyPI) re-renders the README at
  the next release, so the block ships with the next version whether or not you thought
  about it. Make sure its links are absolute *before* that release, not after.

**Always confirm the deploy target before pushing**, and surface the cost:

- pushing a default branch that is ahead of its remote publishes **every** unpushed commit,
  not just the audit — check `git status -sb` and say the number out loud;
- a branch cut from a local default branch carries those commits too, so an isolated
  branch must be cut from `origin/<default>`;
- when the working tree is shared with other sessions, do the commit in a temporary
  `git worktree` so nothing of theirs is disturbed, and verify the render is additive
  (`git diff --numstat` -> `N 0`) before committing.

---

## 4. Reporting back

When the sweep finishes, give the user:

1. **The portfolio roll-up** — one line per unit: tier, `Completed/Scheduled/Incomplete`,
   v1.0 star count.
2. **The blocked list** — units where a `★` v1.0 gate is `Incomplete`. Those crates
   cannot be released as 1.0.0 (STANDARD.md §14) and that is the headline finding.
3. **The cheapest three moves** — usually `deny.toml` + `Cargo.lock` + `SECURITY.md`,
   which are minutes each and clear four or five gates.
4. **What you could not measure** — every gate left `Incomplete` because the depth was
   `survey`, named explicitly. Do not let survey depth read as a security finding.
5. **The proposed order, for them to schedule.** A first pass legitimately produces
   **zero** `Scheduled` rows: scheduling needs an owner and a date, and neither is the
   auditor's to assign. Hand over a proposed execution order with the Owner/Target columns
   blank and say plainly that filling them is the human step. A first-pass table showing
   `0 Scheduled` is correct output, not an omission.

---

## Laws

- **Evidence or `Incomplete`.** A checklist that records intentions is worse than none —
  it converts unknown risk into recorded safety.
- **A tool not run is not a pass.** Configuration present ≠ policy enforced ≠ policy clean.
- **The collector produces leads, not findings.** "32 unsafe occurrences, 126 unwraps" is
  a pointer; the finding is *which six files, which three classes of `unsafe`, and which
  of them is load-bearing*. Every worthwhile row in a real audit came from opening the
  file the count pointed at. Budget the time for that step — it is the audit.
- **A present file is not a passing gate.** `.cargo/config.toml` existed and contained one
  unrelated wasm flag; `[lints] workspace = true` inherited a policy of a single line.
  Read what is in the file, never just that it is there.
- **The plan file is the source; the README is a render.** One direction, always.
- **One plan file, every face.** The block belongs on the crate README, the standalone
  landing repo, and the published page — all rendered from the same plan file, never
  copied. The page people actually read must not be the one that omits the audit.
- **IDs are permanent.** Append; never renumber, never reword an existing gate.
- **Tier down, don't fake up.** A utility crate with 30 `N/A` rows is honest; the same
  crate with 30 `Completed` rows is a lie you will believe in six months.
- **`Scheduled` needs a date and an owner**, or it is `Incomplete`.
- **Never coarsen the checklist.** The temptation on the second pass is to merge gates
  into "supply chain: done". The granularity *is* the audit.
- **Re-audit in place.** The value is in the trend, and the trend lives in the file's
  history.
