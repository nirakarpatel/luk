# Luk

**Apni Boli. Apna Code.**

Luk is a small programming language built in Rust. Write programs in English, Roman Hindi, or a mix of both. The development preview includes classes, collections, background jobs, exception handling and conversational agents.

```luk
kaam swagat(naam):
    wapas "Namaste, " + naam + "!"

maan lo dost = ["Asha", "Kabir", "Noor"]
har naam mein dost:
    bolo swagat(naam)
```

[![IDEAZIN presents Luk Programming • Watch the one-minute teaser](media/luk-loop.webp)](https://raw.githubusercontent.com/nirakarpatel/luk/main/media/Luk-IDEAZIN-60s.mp4)

[Watch the full teaser with sound](https://raw.githubusercontent.com/nirakarpatel/luk/main/media/Luk-IDEAZIN-60s.mp4) · [Video file](media/Luk-IDEAZIN-60s.mp4) · 60 seconds · 1080p

## Try Luk on Windows

Download the [Windows x64 preview 0.4.0-dev](rust/dist/luk-0.4.0-dev-windows-x64.zip) and [SHA-256 checksum](rust/dist/luk-0.4.0-dev-windows-x64.zip.sha256). Extract the ZIP and run these commands in PowerShell from the extracted folder.

```powershell
.\luk.exe examples\start.luk
.\luk.exe examples\friends.luk
.\luk.exe examples\offline.luk
.\LukStudio.ps1
```

Luk Studio is the Windows editor. The embedded educational model answers a small set of Luk questions offline. The demo agent echoes prompts and counts turns. For general AI chat, the tutor and team examples require a local Ollama server and an installed model. See the [language guide](rust/README.md) for setup and syntax.

## Build from source

With Rust and Cargo installed, run from the repository root:

```sh
cd rust
cargo test --locked
cargo run --locked -- examples/clock.luk
cargo build --release --locked
```

The local PowerShell development scripts assume a separate portable toolchain. Standard Cargo commands work without that directory.

## Explore

- [Rust interpreter](rust/src) and [examples](rust/examples)
- [Core language reference](rust/LANGUAGE.md) and [0.4 features](rust/FEATURES.md)
- [Roadmap and release plan](rust/PLAN.md)
- [Windows preview archives](rust/dist)

The original browser playground lives in `index.html`, `luk.js` and `style.css`. Open the HTML file locally to try the early JavaScript syntax. Use the Rust CLI for current language features. Only run scripts you trust.
