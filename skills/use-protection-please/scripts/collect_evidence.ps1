<#
.SYNOPSIS
  Gather per-gate evidence for a use-protection-please hardening audit.

.DESCRIPTION
  Runs the cheap STATIC probes from CHECKLIST.md over one unit and prints an observation
  per gate, ready to paste into the plan file's Evidence column. With -Deep it also runs
  the TOOL probes (cargo deny/audit/vet/geiger/miri/clippy), which are slow.

  This script OBSERVES. It never decides a status - a probe that finds a file proves
  configuration exists, not that the policy is clean. Only a tool probe you actually ran
  can justify `Completed` on an outcome gate.

.EXAMPLE
  powershell -File collect_evidence.ps1 -Unit .
  powershell -File collect_evidence.ps1 -Unit crates/foo -Deep

.NOTES
  ASCII-only on purpose: Windows PowerShell 5.1 reads a BOM-less .ps1 as ANSI, and a
  stray em dash decodes into a quote character that terminates the string early.
#>
[CmdletBinding()]
param(
    [string]$Unit = ".",
    [switch]$Deep,
    [switch]$Json
)

$ErrorActionPreference = 'Continue'
$root = (Resolve-Path $Unit).Path
$obs = [ordered]@{}

function Note([string]$id, [string]$text) { $obs[$id] = $text }

function Has([string]$rel) { Test-Path (Join-Path $root $rel) }

function FirstExisting([string[]]$rels) {
    foreach ($r in $rels) { if (Has $r) { return $r } }
    return $null
}

function GrepCount([string]$pattern, [string]$glob = '*.rs') {
    $src = Join-Path $root 'src'
    if (-not (Test-Path $src)) { return 0 }
    $files = Get-ChildItem -Path $src -Recurse -Filter $glob -File -ErrorAction SilentlyContinue
    if (-not $files) { return 0 }
    return (($files | Select-String -Pattern $pattern -AllMatches -ErrorAction SilentlyContinue) |
        Measure-Object).Count
}

# Appends to any static observation already recorded for the gate, so a tool result
# never erases the configuration evidence gathered for the same ID.
function AddNote([string]$id, [string]$text) {
    if ($obs.Contains($id)) { $obs[$id] = "$($obs[$id]); $text" } else { $obs[$id] = $text }
}

# Tools MUST run inside the audited unit, not in the caller's working directory -
# otherwise a per-crate audit silently measures whatever directory you started in.
function RunTool([string]$id, [string]$label, [scriptblock]$block) {
    if (-not $Deep) { AddNote $id "$label not run (survey depth, needs -Deep)"; return }
    Push-Location $root
    try {
        $global:LASTEXITCODE = 0
        $out = & $block 2>&1 | Out-String
        $code = $LASTEXITCODE
        $tail = ($out -split "`n" | Where-Object { $_.Trim() } | Select-Object -Last 1)
        if ($null -eq $tail) { $tail = '(no output)' }
        if ($code -ne 0) {
            AddNote $id "$label exit=$code NOT A PASS - $($tail.Trim())"
        } else {
            AddNote $id "$label exit=0 in $root - $($tail.Trim())"
        }
    } catch {
        AddNote $id "$label FAILED to run - $($_.Exception.Message)"
    } finally {
        Pop-Location
    }
}

Write-Host "use-protection-please - evidence sweep for $root" -ForegroundColor Cyan
Write-Host ("depth: " + $(if ($Deep) { "deep (tools will run)" } else { "survey (static only)" })) -ForegroundColor DarkGray
Write-Host ""

# ---- Phase 0 - threat modeling
$tm = FirstExisting @('docs/threat-model.md', 'docs/THREAT-MODEL.md', 'SECURITY.md')
Note 'H-01' $(if ($tm) { "$tm present - verify it names assets + adversaries and that README links it" } else { "no docs/threat-model.md or SECURITY.md" })
Note 'H-02' $(if ($tm) { "$tm last modified $((Get-Item (Join-Path $root $tm)).LastWriteTime.ToString('yyyy-MM-dd')) - compare against last major change" } else { "n/a until H-01 exists" })

# ---- Phase 1 - toolchain
$tc = FirstExisting @('rust-toolchain.toml', 'rust-toolchain', '../rust-toolchain.toml', '../../rust-toolchain.toml')
Note 'H-03' $(if ($tc) { "$tc present" } else { "no rust-toolchain.toml - builds use the developer default" })
$cc = FirstExisting @('.cargo/config.toml', '../.cargo/config.toml', '../../.cargo/config.toml')
Note 'H-04' $(if ($cc) { "$cc present - check for linker hardening args" } else { "no committed .cargo/config.toml" })

$manifest = FirstExisting @('Cargo.toml')
if ($manifest) {
    $cargo = Get-Content (Join-Path $root $manifest) -Raw
    Note 'H-05' $(if ($cargo -match 'overflow-checks\s*=\s*true') { "overflow-checks = true in this manifest" } else { "no overflow-checks=true here - may be inherited from the workspace root" })
    Note 'H-15' $(if ($cargo -match '\[lints\.') { "[lints.*] section present in $manifest" } else { "no [lints] section - check workspace lints inheritance" })
    Note 'H-13' $(if ($cargo -match 'git\s*=') { "git dependency present - verify each points at a release tag (tag = vX.Y.Z), not a branch or bare rev" } else { "no git dependencies" })
} else {
    Note 'H-05' "no Cargo.toml at this path"
    Note 'H-15' "no Cargo.toml at this path"
    Note 'H-13' "no Cargo.toml at this path"
}
Note 'H-06' "inspect CI workflow for the pinned security tool set"

# ---- Phase 2 - supply chain
$lock = FirstExisting @('Cargo.lock', '../Cargo.lock', '../../Cargo.lock')
Note 'H-07' $(if ($lock) { "$lock present - confirm it is git-tracked, not ignored" } else { "no Cargo.lock found" })
$deny = FirstExisting @('deny.toml', '../deny.toml', '../../deny.toml')
Note 'H-08' $(if ($deny) { "$deny present" } else { "no deny.toml" })
RunTool 'H-09' 'cargo audit' { cargo audit --deny warnings }
Note 'H-10' $(if (FirstExisting @('supply-chain/config.toml', '../supply-chain/config.toml', '../../supply-chain/config.toml')) { "supply-chain/ present (cargo vet initialised)" } else { "no supply-chain/ - cargo vet not initialised" })
RunTool 'H-11' 'cargo geiger' { cargo geiger --all-features --output-format Ascii }
Note 'H-12' $(if (FirstExisting @('sbom.cdx.json', 'sbom.json')) { "SBOM artifact in tree" } else { "no SBOM artifact in tree - check release assets" })
Note 'H-14' "check for Renovate/Dependabot config and the last cargo outdated triage"

# ---- Phase 3 - code level
RunTool 'H-15' 'cargo clippy -D warnings' { cargo clippy --all-targets --all-features -- -D warnings }
# Counts are precomputed into variables: Windows PowerShell 5.1 mis-parses a $(...)
# subexpression containing an unbalanced paren inside a nested quoted string.
$unsafeCount = GrepCount 'unsafe\s'
$safetyCount = GrepCount '//\s*SAFETY:'
$unsafeMd = if (Has 'UNSAFE.md') { 'present' } else { 'ABSENT' }
$arith = GrepCount '(checked_|saturating_|wrapping_)'
$unwraps = GrepCount '\.unwrap\(\)'
$expects = GrepCount '\.expect\('
$zeroize = GrepCount 'zeroize|secrecy'
$sendSync = GrepCount 'unsafe impl (Send|Sync)'
Note 'H-16' "src/: $unsafeCount 'unsafe' occurrences, $safetyCount SAFETY comments; UNSAFE.md $unsafeMd"
Note 'H-17' "src/: $arith explicit-arithmetic calls; review size/length 'as' casts by hand"
Note 'H-18' "src/: $unwraps unwrap() and $expects expect() occurrences (tests included - re-check untrusted paths only)"
Note 'H-19' "review the parse/deserialize entry points by hand"
Note 'H-20' "src/: $zeroize zeroize/secrecy references"
Note 'H-21' "src/: $sendSync manual Send/Sync impls"

# ---- Phase 4-7 - analysis, dynamic, fuzz, formal
Note 'H-22' "check CI for Semgrep / MIRAI / pattern rules beyond clippy"
RunTool 'H-23' 'cargo +nightly miri test' { cargo +nightly miri test }
Note 'H-24' "sanitizer runs are deep + nightly + build-std; record the last matrix run"
RunTool 'H-25' 'cargo careful test' { cargo careful test }
$fuzz = Join-Path $root 'fuzz/fuzz_targets'
$fuzzCount = if (Test-Path $fuzz) { (Get-ChildItem $fuzz -Filter *.rs -ErrorAction SilentlyContinue | Measure-Object).Count } else { $null }
Note 'H-26' $(if ($null -ne $fuzzCount) { "$fuzzCount fuzz target file(s)" } else { "no fuzz/fuzz_targets - no coverage-guided fuzzing" })
Note 'H-27' "record fuzz duration and open crashers from the campaign logs"
$props = GrepCount 'proptest|quickcheck'
Note 'H-28' "src/: $props property-test references"
Note 'H-29' "mutation/differential testing: check for cargo-mutants config or a differential harness"
$kani = GrepCount 'kani::proof'
Note 'H-30' "src/: $kani Kani harnesses"

# ---- Phase 8-11 - build, runtime, crypto, ops
Note 'H-31' "run checksec/hardening-check on the release binary (Linux) or verify process mitigations (Windows)"
Note 'H-32' "check for cargo-auditable in the release job"
$sandbox = GrepCount 'landlock|seccomp'
$ctime = GrepCount 'subtle|ct_eq'
Note 'H-33' "src/: $sandbox sandbox references; also review deployment config"
Note 'H-34' "review crypto dependencies in the manifest against the vetted list"
Note 'H-35' "src/: $ctime constant-time comparison references"
Note 'H-36' "review key lifetimes against the PQ horizon in the threat model"
$ci = Get-ChildItem -Path (Join-Path $root '.github/workflows') -Filter *.yml -ErrorAction SilentlyContinue
Note 'H-37' $(if ($ci) { "$($ci.Count) workflow file(s): $($ci.Name -join ', ')" } else { "no .github/workflows at this path" })
Note 'H-38' "check tag signing and the security section of the changelog"
Note 'H-39' $(if (Has 'SECURITY.md') { "SECURITY.md present - verify it carries a disclosure process" } else { "no SECURITY.md" })
Note 'H-40' "record the advisory subscription and the re-audit schedule"
Note 'H-41' "the risk register lives in docs/plans/use-protection-please.md"

$sorted = [ordered]@{}
foreach ($k in ($obs.Keys | Sort-Object)) { $sorted[$k] = $obs[$k] }

if ($Json) {
    $sorted | ConvertTo-Json -Depth 3
} else {
    foreach ($k in $sorted.Keys) { "{0,-6} {1}" -f $k, $sorted[$k] }
}

Write-Host ""
Write-Host "Observations only. A tool not run is not a pass - see SKILL.md section 1.3." -ForegroundColor Yellow
Write-Host "A tool that reported 0 tests / 0 targets passed VACUOUSLY. That is not evidence." -ForegroundColor Yellow

# This script observes; it is not a gate. Exit 0 so a failing probe (an absent tool, a
# dirty audit) does not fail the caller - the finding belongs in the plan file, not in
# this script's exit code. Without this, $LASTEXITCODE from the last cargo call leaks out.
exit 0
