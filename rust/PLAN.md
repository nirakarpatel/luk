# LUK | Apni Boli. Apna Code.

The 0.4.0-dev release implements initial versions of all nine extended language milestones. See FEATURES.md for scope and limitations. Public releases still require the beta checks below.

Luk is an Indian programming language for writing small AI programs. A learner can start in Roman Hindi, mix in English, and share the same program with an English-speaking teammate. One grammar and one runtime give both vocabularies the same meaning.

## First five minutes

1. Unzip Luk and run a .luk file. No Rust installation or cloud account required for the packaged executable.
2. Change clock from 4 to 5. See the other branch.
3. Give an agent an instruction, ask it something, then ask a follow-up.
4. Learn what stays in memory and when a prompt leaves the interpreter.

## Roadmap and acceptance criteria

| Milestone | Work | Ready when |
| --- | --- | --- |
| 0.1 development preview | Rust CLI, indentation, variables, expressions, conditions, loops, aliases, basic agents, local model connector | Both vocabularies give the same results, old playground sample runs, offline tests pass, local protocol tested with a stub |
| 0.1 public beta | Validate on a clean Windows x64 machine and a real small Ollama model, collect beginner feedback, improve diagnostics | A new user can run the clock demo and complete a two-turn conversation using only the guide |
| 0.2 | Functions, lists, maps, for loops, structured JSON results, agent pipelines and explicit context limits | A classifier can route requests to two specialists, with repeatable offline tests |
| 0.3 | Allowlisted tools, approval prompts, deadlines, call budgets, redacted traces | A model cannot execute arbitrary commands or access files by default. Test refusals, malformed output and prompt injection |
| 0.4 | Shared Rust parser for a WebAssembly playground, editor highlighting, formatter, Linux and macOS builds | CLI and browser pass the same language fixtures. Keep model access behind an explicit host bridge |
| 1.0 | Stable syntax, migration guide, versioned standard library and compatibility suite | Publish supported platforms and a backwards compatibility policy |

These are proposed milestones. Release dates depend on testing and feedback.

## Architecture

- Read UTF-8 source with line numbers. Split blocks by indentation. Handle inline branches and optional colon for legacy blocks.
- Map aliases at keyword boundaries. Leave strings, identifiers and model responses untouched. Parse expressions by precedence. Build statements before execution. Never evaluate source as JavaScript or shell code.
- Use Rust values for numbers, text, booleans and agent handles. Each agent owns an instruction and an independent conversation. A loop budget bounds accidental infinite loops.
- Start with a deterministic offline backend for learning and a localhost Ollama adapter for inference. JSON carries role-tagged messages. Send only the selected agent's history. Model output is text.
- Later split the core into a library, CLI and browser host. Add a backend trait before supporting multiple inference engines. Keep remote credentials out of source.
- For tiny models, benchmark a few quantized models on the intended hardware. Record RAM, first-token latency, tokens per second and English/Hinglish task accuracy. Prefer the smallest model meeting agreed tests. Evaluate embedded GGUF inference later. Training a base model needs a separate data, compute, evaluation and licensing plan.

## Publishing checklist

1. Confirm the project owner, repository, name availability and license. Review third-party licenses and ship notices. Keep model weights separate. Never commit tools, build caches, secrets or chat logs.
2. Initialize a repository in the Rust project, add CI for formatting, locked tests, example smoke tests and release builds. Add issue templates for language bugs and translation suggestions. Review dependencies and test the minimum supported Rust version.
3. Freeze syntax for the beta. Document breaking changes and known limitations in CHANGELOG.md. Match Cargo.toml, lockfile, binary version and tag, for example 0.1.0-beta.1.
4. On a clean runner, run cargo fmt --check, cargo test --locked and cargo build --release --locked. Test the built executable with examples, a missing server, and a real local model. Check that the archive runs without development tools.
5. After maintainer approval, sign the Windows binary if a certificate is available. Package luk.exe, examples, README, license, notices and changelog. Generate SHA-256 checksums after signing. Verify the downloaded archive and retain build provenance.
6. Push a signed version tag to the chosen repository. Create a draft GitHub Release, attach the archive and checksum file, add quick-start commands, limitations and feedback links. Mark beta as pre-release and publish after review.
7. Keep the prior working release available. For a regression, mark the bad version and publish a patch with a new version and checksums. Never silently replace a published binary.
8. Later consider crates.io and package managers after checking name availability. A package name such as luk-lang can still install a command named luk. No registry name is assumed reserved.

## Launch demo

Show one clock example in both languages, then a tutor that remembers the previous question. Ask learners which words felt natural and where the first error was confusing. Use these reports to prioritize aliases and error messages before adding more syntax.
