# LUK
**Apni Boli. Apna Code.**

Write your first agent in English, Roman Hindi or both. Windows x64 development preview.

## 0.4 development preview

Start the editor with .\LukStudio.ps1 or try .\luk.exe examples\offline.luk. See [FEATURES.md](FEATURES.md) for classes, exceptions, graph algorithms, asynchronous jobs, local data storage, packages, native compilation and the embedded neural demo.

## Core language

Read [LANGUAGE.md](LANGUAGE.md) for variables, collections, operators, functions, modules and standalone programs.

    .\luk.exe repl
    .\luk.exe examples\linkedlist.luk
    .\luk.exe build examples\app.luk -o squares.exe
    .\squares.exe

## Your first conversation

Run .\luk.exe examples\start.luk in PowerShell. Enter your name or press Enter for a default greeting.

    mujhse pucho "Aapka naam kya hai? " -> naam
    agar naam barabar "" hai toh:
        bolo - Namaste, dost!
    warna:
        bolo "Namaste, " + naam + "!"

Here is the same idea in English.

    ask me "What's your name? " -> name
    if name is "" then:
        say - Hello, friend!
    else:
        say "Hello, " + name + "!"

Use the phrases below as patterns. Luk recognizes a defined vocabulary. It cannot interpret arbitrary sentences.

| English | Roman Hindi |
| --- | --- |
| set score to 10 | maan lo score = 10 |
| say - Hello | bolo - Namaste |
| repeat 3 times: say - Go! | 3 baar: bolo - Chalo! |
| if score is 10 then: | agar score barabar 10 hai toh: |
| else if score > 5: | warna agar score > 5: |
| and, or | aur, ya |
| for each name in friends: | har naam mein dost: |
| function greet(name): | kaam swagat(naam): |
| return name | wapas naam |
| number("42") | sankhya("42") |
| length(names) | ginti(naam) |
| text(42) | shabd(42) |

Input is text. Convert it before comparing numbers.

    ask me "Age? " -> years
    age = number(years)
    if age >= 18 and age < 60:
        say - Adult

## Reuse an idea

    kaam swagat(naam):
        wapas "Namaste, " + naam + "!"

    maan lo dost = ["Asha", "Kabir", "Noor"]
    har naam mein dost:
        bolo swagat(naam)

Define functions at the top level before calling them. Assignments inside a function are local. Functions can read global names. A function with no return produces empty text. Calls may nest up to 24 levels. Lists support iteration and length. See examples/friends.luk, everyday.luk and batch.luk for working programs.

## Try it

Open PowerShell in the folder containing luk.exe. Run these commands one at a time.

    .\luk.exe examples\clock.luk
    .\luk.exe examples\english.luk
    .\luk.exe examples\demo.luk
    .\luk.exe check examples\team.luk

Create a UTF-8 text file called hello.luk. Save the following in it, then run .\luk.exe hello.luk.

    dikha("Namaste, duniya!")
    clock = 4
    agar clock == 4:
        dikhaa - 4 bje gye h
    nahi toh:
        dikhaa - 4 nahi baje h

Change 4 to 5 in the assignment and run again. clock is a variable you choose. It does not read system time.

    agar clock==4: dikhaa - 4 bje gye h, nahi toh dikhaa -4 nahi baje h

## Vocabulary

| English | Roman Hindi | Meaning |
| --- | --- | --- |
| print | dikha, dikhaa, dekhao | Display a value |
| let | rakh | Assign a value. Both keywords are optional |
| if | agar | Choose a branch |
| else | nahi toh, warna, nahin_to | Fallback branch |
| while | jabtak | Loop while a condition holds |
| true, false | sach, jhooth | Boolean values |
| input | padho | Read one line of text |
| agent | sahayak | Create an assistant with a model and instruction |
| ask | pucho, poochho | Send a message and return the reply |

Use spaces to indent. Put # before a comment. Use quotes for strings. The dash form prints the remaining message literally, so use dikha(-4) for a negative number. Use quotes around messages containing commas, # or apostrophes. Names are case sensitive. Separate assignments with newlines or semicolons.

    rakh i = 1
    jabtak i <= 3:
        print("Ginti " + i)
        i = i + 1

Arithmetic supports + - * / % and parentheses. Compare using == != < > <= >=. Adding text joins values. Zero, false and empty text are false in conditions. The interpreter stops after 100,000 statements. The check command parses without executing. It cannot catch undefined names or model errors.

## Agents

    dost = sahayak("demo", "Keep answers short.")
    dikha(pucho(dost, "Hello"))
    print(ask(dost, "Again"))

The demo backend echoes each message with a turn number. It does no inference. Each agent keeps its own messages until the script exits. Assigning another name to an agent refers to the same conversation.

For real inference use an existing local Ollama server with a small locally installed model. In examples/tutor.luk or team.luk replace qwen2.5:0.5b with the exact model tag served on your machine. Run .\luk.exe examples\tutor.luk and type your question. The team example passes a writer's output to a second agent for translation.

All model names except demo send conversation history to http://127.0.0.1:11434/api/chat with a 90-second timeout per call. Verify your server uses a local model and keeps its own storage on the drive you intend. Luk does not install a server or download weights. Keep prompts short because history grows per turn. No persistent memory, autonomous tools, training or sandbox is included. Run trusted scripts only.

## Build from source

The local A: workspace includes a private portable toolchain under .tools. From A:\luk\rust in PowerShell run

    .\dev.ps1 test --locked --offline
    .\dev.ps1 build --release --locked --offline

The build creates target\release\luk.exe. On other machines with a configured Rust and Cargo installation use cargo test --locked and cargo build --release --locked. The preview archive contains the executable and examples. Source and build tools stay in the development folder.

See PLAN.md for release milestones and the public beta checklist.
