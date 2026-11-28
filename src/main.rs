// The deliverable declares the allocator, exactly once, as the playbook says.
#[global_allocator]
static GLOBAL_ALLOC: rusty_alloc_api::RustyAlloc = rusty_alloc_api::RustyAlloc;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use newinternet::content;
use newinternet::gates::{self, CheckOptions};
use newinternet::project::{self, LoadOptions};
use newinternet::{learn, report, scaffold, swap};

#[derive(Parser)]
#[command(
    name = "newinternet",
    version,
    about = "Build apps for the New Internet: check your project against the playbook, find pure-Rust crates, and learn step by step.",
    after_help = "Start here:\n  newinternet new cli my-app     make a starter app\n  newinternet check my-app       run the playbook's gates on it\n  newinternet learn              tutorials for building with an AI coding tool"
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Run the playbook's gates on a Rust project; each result has a one-line fix.
    Check {
        /// Project folder (default: the current folder).
        path: Option<PathBuf>,
        /// Machine-readable output (schema newinternet/check@1).
        #[arg(long, conflicts_with = "sarif")]
        json: bool,
        /// SARIF 2.1.0 output, for GitHub code scanning.
        #[arg(long)]
        sarif: bool,
        /// Also build every library for wasm32-unknown-unknown (slow).
        #[arg(long)]
        wasm: bool,
        /// Treat warnings as failures.
        #[arg(long)]
        strict: bool,
        /// Run only these gates (repeatable).
        #[arg(long = "only", value_name = "GATE")]
        only: Vec<String>,
        /// Do not run `cargo metadata`; check manifests and sources only (works offline).
        #[arg(long)]
        no_graph: bool,
        /// Show every finding, including the ones that passed.
        #[arg(long, short)]
        verbose: bool,
        /// Write the report to a file instead of standard output.
        #[arg(long, short, value_name = "FILE")]
        output: Option<PathBuf>,
    },
    /// List every gate: what it checks and whether a machine or a person decides it.
    Gates,
    /// Suggest house crates for the dependencies a project already has.
    Swap {
        path: Option<PathBuf>,
        /// Include dependencies of dependencies.
        #[arg(long)]
        all: bool,
        #[arg(long)]
        json: bool,
    },
    /// Browse the catalogue of house crates.
    Crates {
        /// Show one crate in full.
        name: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Tutorials for people who build with an AI coding tool.
    Learn {
        #[command(subcommand)]
        action: Option<LearnCmd>,
    },
    /// Create a starter app from a template.
    New {
        /// Template: `cli` or `service` (see `newinternet new --list`).
        template: Option<String>,
        /// Package name, for example `my-app`.
        name: Option<String>,
        /// Folder to create (default: ./<name>).
        #[arg(long)]
        path: Option<PathBuf>,
        /// List the templates.
        #[arg(long)]
        list: bool,
    },
    /// What is live on the MATA network today (deploy preflight is coming).
    Deploy,
    /// Serve these tools to an AI agent over MCP (coming soon).
    Mcp,
}

#[derive(Subcommand)]
enum LearnCmd {
    /// List the lessons.
    List,
    /// Print a lesson.
    Show { id: String },
    /// Check a lesson's exercise.
    Check {
        id: String,
        /// Project folder (default: the current folder).
        path: Option<PathBuf>,
        /// Skip running `cargo test`.
        #[arg(long)]
        no_tests: bool,
        #[arg(long)]
        json: bool,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("newinternet: {e}");
            ExitCode::from(2)
        }
    }
}

fn emit(text: &str, output: Option<&PathBuf>) -> Result<(), String> {
    match output {
        Some(f) => {
            std::fs::write(f, text).map_err(|e| format!("cannot write {}: {e}", f.display()))
        }
        None => {
            print!("{text}");
            Ok(())
        }
    }
}

fn pretty(v: &impl serde::Serialize) -> String {
    let mut s = serde_json::to_string_pretty(v).unwrap_or_else(|_| "{}".into());
    s.push('\n');
    s
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    match cli.command {
        Cmd::Check {
            path,
            json,
            sarif,
            wasm,
            strict,
            only,
            no_graph,
            verbose,
            output,
        } => {
            let path = path.unwrap_or_else(|| PathBuf::from("."));
            let known: Vec<String> = content::gates().into_iter().map(|g| g.meta.id).collect();
            if let Some(bad) = only.iter().find(|o| !known.contains(o)) {
                return Err(format!(
                    "no gate called `{bad}`; `newinternet gates` lists them"
                ));
            }
            let p = project::load(&path, LoadOptions { no_graph })?;
            let results = gates::run_all(&p, &CheckOptions { wasm, only });
            let text = if json {
                pretty(&report::json(&p, &results))
            } else if sarif {
                pretty(&report::sarif(&p, &results))
            } else {
                report::human(&p, &results, verbose)
            };
            emit(&text, output.as_ref())?;
            let s = report::summarize(&results);
            Ok(if s.failed > 0 || (strict && s.warnings > 0) {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        Cmd::Gates => {
            let mut out = String::new();
            for g in content::gates() {
                let kind = match g.meta.kind {
                    content::GateKind::Mechanical => "machine",
                    content::GateKind::Optional => "machine, --wasm",
                    content::GateKind::Manual => "person",
                };
                out.push_str(&format!(
                    "{}  {:<28} {:<16} {}\n",
                    g.meta.code, g.meta.id, kind, g.meta.title
                ));
            }
            print!("{out}");
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Swap { path, all, json } => {
            let p = project::load(
                &path.unwrap_or_else(|| PathBuf::from(".")),
                LoadOptions { no_graph: !all },
            )?;
            let r = swap::suggest(&p, all);
            print!("{}", if json { pretty(&r) } else { swap::human(&r) });
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Crates { name, json } => {
            let cat = content::catalogue();
            match name {
                None if json => print!(
                    "{}",
                    pretty(&cat.iter().map(|c| &c.entry).collect::<Vec<_>>())
                ),
                None => print!("{}", swap::catalogue_table()),
                Some(n) => {
                    let item = cat.iter().find(|c| c.entry.name == n).ok_or_else(|| {
                        format!("`{n}` is not in the catalogue; `newinternet crates` lists it")
                    })?;
                    if json {
                        print!("{}", pretty(&item.entry));
                    } else {
                        print!("{}", crate_detail(item));
                    }
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Learn { action } => match action.unwrap_or(LearnCmd::List) {
            LearnCmd::List => {
                print!("{}", learn::list());
                Ok(ExitCode::SUCCESS)
            }
            LearnCmd::Show { id } => {
                print!("{}", learn::show(&id)?);
                Ok(ExitCode::SUCCESS)
            }
            LearnCmd::Check {
                id,
                path,
                no_tests,
                json,
            } => {
                let path = path.unwrap_or_else(|| PathBuf::from("."));
                let (steps, all) = learn::check(&id, &path, !no_tests)?;
                if json {
                    print!(
                        "{}",
                        pretty(&serde_json::json!({
                            "schema": "newinternet/learn-check@1",
                            "lesson": id,
                            "passed": all,
                            "steps": steps,
                        }))
                    );
                } else {
                    print!("{}", learn::human_check(&id, &steps, all));
                }
                Ok(if all {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(1)
                })
            }
        },
        Cmd::New {
            template,
            name,
            path,
            list,
        } => {
            let Some(template) = template.filter(|_| !list) else {
                println!("Templates (newinternet new <template> <name>):");
                for (t, summary) in scaffold::templates() {
                    println!("  {t:<10} {summary}");
                }
                return Ok(ExitCode::SUCCESS);
            };
            let name =
                name.ok_or("give the app a name, for example `newinternet new cli my-app`")?;
            let dest = path.unwrap_or_else(|| PathBuf::from(&name));
            let files = scaffold::create(&template, &name, &dest)?;
            println!(
                "Created {} ({} files) from the `{template}` template.",
                dest.display(),
                files.len()
            );
            // Write Cargo.lock now so the lockfile gate passes from the start.
            let locked = std::process::Command::new(
                std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()),
            )
            .current_dir(&dest)
            .args(["generate-lockfile", "--quiet"])
            .status()
            .is_ok_and(|s| s.success());
            if !locked {
                println!(
                    "(Could not write Cargo.lock yet; `cargo build` will create it when you are online.)"
                );
            }
            println!();
            println!("Next:");
            println!("  cd {}", dest.display());
            println!("  cargo run            # build and run it");
            println!("  newinternet check    # every gate should pass");
            println!("\nThen open the folder in your AI coding tool and read README.md together.");
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Deploy => {
            print!("{}", deploy_text());
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Mcp => {
            eprintln!(
                "newinternet mcp is coming soon. Until then, install the plugin or the Agent Skill (see the README) and let your agent run `newinternet check --json`."
            );
            Ok(ExitCode::from(2))
        }
    }
}

fn crate_detail(item: &content::CatalogueItem) -> String {
    let e = &item.entry;
    let mut s = format!(
        "{}  (fit: {}, {})\n{}\n{}\n",
        e.name,
        e.fit.label(),
        e.status,
        e.title,
        e.link()
    );
    for m in &e.measured {
        s.push_str(&format!(
            "\nmeasured: {}\n  method: {}\n  source: {}\n",
            m.claim, m.method, m.source
        ));
    }
    if let Some(a) = &e.alternative {
        s.push_str(&format!("\nthe established alternative: {a}\n"));
    }
    if let Some(c) = &e.caveat {
        s.push_str(&format!("before you rely on it: {c}\n"));
    }
    s.push_str(&format!("\n{}\n", item.body.trim()));
    s
}

fn deploy_text() -> String {
    let mut s = String::from(
        "Deploy preflight is coming soon. Today, `newinternet check` runs the build-side gates.\n\n",
    );
    let page = content::playbook().into_iter().find(|p| p.slug == "deploy");
    if let Some(p) = page {
        let (a, b) = ("<!-- status:start -->", "<!-- status:end -->");
        if let (Some(start), Some(end)) = (p.body.find(a), p.body.find(b)) {
            s.push_str("What is live on the MATA network (from content/playbook/deploy.md):\n\n");
            s.push_str(p.body[start + a.len()..end].trim());
            s.push('\n');
        }
    }
    s
}
