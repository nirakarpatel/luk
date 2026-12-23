<p align="center"><strong>IDEAZIN presents</strong></p>

# Luk

<p align="center"><strong>Apni Boli. Apna Code.</strong></p>

<p align="center">Write programs in English, Roman Hindi, or Hinglish.<br>Start with a greeting. Build a small AI assistant. Share it as a Windows app.</p>

<p align="center">
  <a href="https://github.com/nirakarpatel/luk/releases/download/v0.4.0-dev.2/luk-ide-windows-x64.zip"><strong>Download Luk IDE</strong></a> · <a href="https://github.com/nirakarpatel/luk/releases/download/v0.4.0-dev.2/luk-cli-windows-x64.zip">Download CLI</a> ·
  <a href="#run-your-first-program">Quick start</a> ·
  <a href="#build-a-study-assistant">AI tutorial</a> ·
  <a href="#example-library">27 examples</a>
</p>

[![IDEAZIN presents Luk Programming. Click the looping preview to watch with sound.](media/luk-loop.webp)](https://raw.githubusercontent.com/nirakarpatel/luk/main/media/Luk-IDEAZIN-60s.mp4)

<p align="center"><a href="https://raw.githubusercontent.com/nirakarpatel/luk/main/media/Luk-IDEAZIN-60s.mp4">Watch with sound</a> · 60 seconds · 1080p · <a href="media/Luk-IDEAZIN-60s.mp4">Video file</a></p>

Luk is an Indian programming language with a Rust interpreter. It gives familiar words like `agar`, `bolo`, and `pucho` precise meanings in code. You can switch between them and their English equivalents in the same file.

## Download and set up Luk

The Luk website provides Windows downloads and step-by-step setup guides for Luk IDE and the Luk command-line interface (CLI). Choose **Luk IDE** for a built-in editor or **Luk CLI** to work in your own terminal. You only need one download to start.

**Windows x64 · 0.4.0-dev preview 2**

| Download | Choose this if you want to… |
| --- | --- |
| [Luk IDE](https://github.com/nirakarpatel/luk/releases/download/v0.4.0-dev.2/luk-ide-windows-x64.zip) · 40.4 MB | Write, check and run Luk in one window. The interpreter and all 27 examples are included. |
| [Luk CLI](https://github.com/nirakarpatel/luk/releases/download/v0.4.0-dev.2/luk-cli-windows-x64.zip) · 1.1 MB | Use PowerShell or your own editor. Includes the same interpreter and examples. |
| [Optional AI pack](https://github.com/nirakarpatel/luk/releases/download/v0.4.0-dev.2/luk-ai-windows-x64.zip) · 506.7 MB | Generate and edit code locally with Qwen Coder 0.5B. Extract beside `luk.exe` and keep the `.tools` folder intact. |

### Start in Luk IDE

Extract the IDE ZIP to a writable folder. Open **Luk IDE.exe**, change the name in `welcome.luk`, then press **F6** to check or **F5** to run. Try this in a new tab.

```luk
naam <- Asha
score = 92
agar score >= 80 toh
    likho - Shabash, {naam}!
```

The output is `Shabash, Asha!`. For AI assistance, install the optional pack, reopen the IDE and press **Ctrl+J**. Ask for a small change such as “Add a second message for scores below 80.” Press **Ctrl+Enter** and review the suggestion before running it.

[IDE shortcuts](rust/ide/README.md) · [Language guide](rust/EXPANDED.md) · [Checksums](https://github.com/nirakarpatel/luk/releases/download/v0.4.0-dev.2/SHA256SUMS.txt)

### Start in PowerShell

1. Extract the CLI ZIP and open PowerShell in the folder containing `luk.exe`.
2. Run `.\luk.exe examples\start.luk` and enter your name when prompted.
3. Run `.\luk.exe repl` to open the interactive shell.

[Story](#the-story-of-luk) · [Install](#run-your-first-program) · [Studio](#luk-studio-and-the-interactive-shell) · [Syntax](#how-to-read-luk) · [AI](#build-a-study-assistant) · [Applications](#share-a-program) · [Troubleshooting](#troubleshooting) · [Source](#inside-the-interpreter)

## The story of Luk

### The four o’clock question

How would you explain a conditional to a friend? You might say, *“Agar chaar baje hain, toh batao. Nahi toh kuch aur bolo.”* If it’s four, say so. Otherwise, say something else.

One of Luk’s earliest design examples took that sentence almost literally. The [clock program](rust/examples/clock.luk) still carries the shorthand. Here it is with the two possibilities on separate lines.

```luk
clock = 4

agar clock == 4:
    dikha("4 baje hain")
nahi toh:
    dikha("4 nahi baje hain")
```

Change the first line to `clock = 5`. The program takes the other branch. In this lesson, you control the clock. It’s a variable, so you can test both outcomes in seconds.

That small example captures the idea behind Luk. A learner who already understands *agar* and *nahi toh* can concentrate on what changes the answer. Someone who learned `if` and `else` can read and edit the same program.

### Five words in a browser

The [original browser playground](index.html) preserves an earlier chapter. Its [JavaScript interpreter](luk.js) names five keywords — `dekhao`, `rakh`, `agar`, `nahin_to`, and `jabtak`. The sample starts a counter at zero, prints each number through four, then asks whether the count reached five.

The last number on screen is **4**, yet the program announces *“Ginti poori hui.”* Why? The loop increments the counter once more before checking its condition. The last value printed and the value stored in memory are different. That little surprise still makes a useful first debugging exercise.

Open `index.html` locally to try that early dialect. The examples below use the current Rust interpreter.

### From the counter to a conversation

The move to Rust brought a command-line interpreter and a way to save programs as `.luk` files. A loop that once counted numbers could now walk through questions. Each turn could use the same assistant, carrying the conversation forward while the program ran.

| Preview | What changed | Try it |
| --- | --- | --- |
| 0.1 | The Rust CLI ran bilingual scripts, conditions, loops, and agent calls. | [Clock](rust/examples/clock.luk) |
| 0.2 | Everyday phrases, functions, lists, and repetition made it easier to reuse an idea. | [Greet three friends](rust/examples/friends.luk) |
| 0.3 | Typed variables, collections, modules, an interactive shell, and executable bundles arrived. | [Import a function](rust/examples/app.luk) |
| 0.4 | The preview added objects, jobs, storage, graph algorithms, Studio, a native compiler subset, and an embedded model. | [Offline questions](rust/examples/offline.luk) |

The [first repository snapshot](https://github.com/nirakarpatel/luk/commit/30db7ebcc4bad4c8f97580e92e5def48cfc164d6) preserves the playground and early Rust previews. The [0.3 and 0.4 update](https://github.com/nirakarpatel/luk/commit/a065051dc0c8b69d9bb3a0a799670a48fea35b74) includes the model, training code, and compiler.

## Run your first program

### 1. Get the Windows preview

Download the [CLI ZIP](https://github.com/nirakarpatel/luk/releases/download/v0.4.0-dev.2/luk-cli-windows-x64.zip) or use the interpreter included in Luk IDE. To verify the CLI archive, compare the following command’s output with the [published SHA-256 checksum](https://github.com/nirakarpatel/luk/releases/download/v0.4.0-dev.2/SHA256SUMS.txt).

```powershell
Get-FileHash .\luk-cli-windows-x64.zip -Algorithm SHA256
```

Extract the ZIP. Open PowerShell **in the extracted folder containing `luk.exe`**. You can leave the compiler and Python uninstalled for this walkthrough.

```powershell
.\luk.exe --version
.\luk.exe -e 'bolo - Namaste, duniya!'
.\luk.exe examples\start.luk
```

Type `Asha` when asked for a name. Press Enter without a name to try the default greeting.

```text
luk 0.4.0-dev
Namaste, duniya!
Aapka naam kya hai? Asha
Namaste, Asha!
```

### 2. Save your own file

Create a UTF-8 text file called `hello.luk` beside `luk.exe`. Check that the filename ends in `.luk` rather than `.luk.txt`.

```luk
kaam swagat(naam):
    wapas "Namaste, " + naam + "!"

maan lo dost = ["Asha", "Kabir", "Noor"]
har naam mein dost:
    bolo swagat(naam)
```

```powershell
.\luk.exe check hello.luk
.\luk.exe hello.luk
```

```text
Syntax OK
Namaste, Asha!
Namaste, Kabir!
Namaste, Noor!
```

Add your name inside the brackets and run the file again. The loop automatically calls the function once for each name. The `check` command parses the file and resolves imports. Errors such as a missing variable or an invalid index show up when the program runs.

## Luk Studio and the interactive shell

Luk Studio is the earlier PowerShell editor in the [original 0.4 archive](rust/dist/luk-0.4.0-dev-windows-x64.zip). For the new desktop editor, see [Luk IDE](#start-in-luk-ide).

| To do this | Use this |
| --- | --- |
| Open the Windows editor | `.\LukStudio.ps1` in PowerShell on Windows with Windows Forms |
| Open or save a script | **Ctrl+O** or **Ctrl+S** |
| Check syntax or run | **F6** or **F5**. Both save pending edits. |
| End a running program | **Stop** in Studio |
| Run a script that asks for input | `.\luk.exe examples\start.luk` in PowerShell. Studio closes standard input. |
| Experiment without creating a file | `.\luk.exe repl` |
| See the command list | `.\luk.exe --help` |

In the interactive shell, try the lines after the prompts. Variables survive between commands. Enter a blank line to finish an indented block. Type `:quit` to leave.

```text
luk> marks = [70, 80, 90]
luk> sum(marks) / len(marks)
80
luk> marks.push(100)
luk> marks[-1]
100
luk> :quit
```

## How to read Luk

Roman Hindi means Hindi written with Latin letters. The parser recognizes a specific vocabulary. You can mix supported phrases freely within the grammar.

| Idea | English | Roman Hindi or Hinglish |
| --- | --- | --- |
| Show a value | `print(name)` | `dikha(name)`, `bolo name` |
| Assign a value | `let x = 4` | `rakh x = 4`, `maan lo x = 4` |
| Keep a value fixed | `const limit = 10` | `sthir limit = 10` |
| Choose a branch | `if x == 4:` | `agar x barabar 4 hai toh:` |
| Choose the fallback | `else:` | `nahi toh:`, `warna:` |
| Repeat | `repeat 3 times:` | `3 baar:` |
| Loop over items | `for x in items:` | `har x mein items:` |
| Keep looping | `while ready:` | `jab tak ready:` |
| Leave or skip a turn | `break`, `continue` | `ruko`, `jaari` |
| Define and return | `function`, `return` | `kaam`, `wapas` |
| Read keyboard input | `input("Name? ")` | `padho("Naam? ")` |
| True, false, missing | `true`, `false`, `null` | `sach`, `jhooth`, `khali` |
| Combine conditions | `and`, `or`, `not` | `aur`, `ya`, `nahi` |
| Define a class | `class` | `varg` |
| Handle errors | `try`, `catch`, `throw` | `koshish`, `pakdo`, `phenko` |
| Load a module | `import` | `lao` |
| Create and ask an agent | `agent`, `ask` | `sahayak`, `pucho` |

### Learn the punctuation

- `=` stores a value. `==` compares two values. `+=` adds to an existing value.
- A newline or `;` separates statements. Use `:` and consistent spaces for an indented block. A `#` starts a comment outside quotes.
- `()` calls a function, `[]` holds a list or selects an item, and `{}` holds a dictionary. Separate items with commas.
- `bolo - naam` prints the literal word **naam**. `bolo naam` reads the variable. To print a negative number, write `dikha(-4)`.
- Input arrives as text. Use `number("42")` or `sankhya("42")` for arithmetic.

### Pick a collection

```luk
array marks = [92, 78, 85, 99]
marks[1] += 2
print("Average", sum(marks) / len(marks))

linkedlist line = ["Asha", "Noor"]
line.push_front("Kabir")
print("Next", line.pop_front())
```

The average is **89**. Kabir goes first because `push_front` puts him at the head of the line. Indexes start at zero. `marks[-1]` reads the last score.

| When you need | Use | Useful operations |
| --- | --- | --- |
| A fixed number of slots | `array` | Index, update, sort |
| A sequence that grows | `list` | `push`, `pop`, `insert`, `remove` |
| Fast changes at either end | `linkedlist` | `push_front`, `push_back`, `pop_front`, `pop_back` |
| Undo history or ordered work | `stack`, `queue` | `push` / `pop`, `enqueue` / `dequeue` |
| Named fields or unique items | `map`, `set` | `get`, `keys`, `add`, `contains` |
| Sorted integers or highest priority first | `tree`, `heap` | `insert`, `peek`, `pop` |
| Routes between places | `graph` | `edge`, `connect`, `path` |

Use plain assignments for flexibility, or write `int count = 3`, `price: float = 12.5`, `bool ready = sach`, or `string city = "Pune"` for checked variables. Collections and objects are copied on assignment and when passed to functions. Agent handles share conversation history.

## Build a study assistant

Luk has three ways to experiment with AI. Start with the one that fits what you want to learn.

| Mode | What happens | What you need |
| --- | --- | --- |
| `sahayak("demo", ...)` | Echoes the prompt and counts turns. Useful for testing control flow. | Luk alone |
| `tiny(...)` or `chhota(...)` | Generates a short completion with the embedded educational model. | Luk alone |
| `agent("model-tag", ...)` | Sends the conversation to the Ollama server on your computer. | A running local server and an installed model |

### Step 1 · See how a conversation works

```luk
dost = sahayak("demo", "Help me learn Luk")
dikha(pucho(dost, "Namaste!"))
print(ask(dost, "What is a queue?"))
```

```text
[demo 1] Namaste!
[demo 2] What is a queue?
```

Both calls use the same assistant. The second turn proves that the program reused the conversation. The demo echoes whatever you send, so the question still needs an answer.

### Step 2 · Answer a queue of questions offline

Save this as `study.luk` next to the executable. The queue holds the questions in order. Each pass through the loop takes one question and prints the embedded model’s response.

```luk
queue questions = [
    "what is luk?",
    "what is a queue?",
    "how to repeat"
]

jabtak len(questions) > 0:
    question = questions.dequeue()
    bolo "Q: " + question
    bolo "A: " + tiny(question)
```

```powershell
.\luk.exe study.luk
```

```text
Q: what is luk?
A: Luk is a programming language.
Q: what is a queue?
A: First in first out.
Q: how to repeat
A: repeat 3 times: say - Hello
```

Try the last answer as a program. Luk prints `Hello` three times. The assistant’s answer is just text until you decide to run it.

The miniature model has **27,264 parameters**. Its [training script](rust/model/train.py) contains 32 short prompt and answer pairs. The [Rust inference code](rust/src/tiny.rs) generates up to 18 tokens. Try rephrasing a question and compare the answers. Unfamiliar wording can produce wrong or unrelated text.

### Step 3 · Talk to a local model

Start your local Ollama server with a model you already have installed. Open [tutor.luk](rust/examples/tutor.luk) and replace `qwen2.5:0.5b` with your exact model tag. Then run the script in PowerShell.

```powershell
.\luk.exe examples\tutor.luk
```

Ask *“What is a queue?”* The tutor sends a second request for another example using the same conversation. In [team.luk](rust/examples/team.luk), one agent writes an explanation and the program passes that text to a second agent for translation.

Luk sends the selected agent’s instructions and turn history to `http://127.0.0.1:11434/api/chat` with a 90-second timeout per request. History lasts for the process. Check the server’s model and privacy settings before sharing sensitive prompts. The optional IDE AI pack runs separately from this Ollama example. Install the Ollama server and any larger models separately.

## More ways to build

<details>
<summary><strong>Classes and error handling</strong> · Give a student a score</summary>

```luk
class Student(naam, score):
    kaam result(self):
        agar self.score >= 40: wapas "Pass"
        wapas "Try again"

s = Student("Asha", 35)
bolo s.result()
s.score += 10
print(s.naam, s.result())

try:
    print(1 / 0)
catch problem:
    print(problem)
```

The first call returns `Try again`. The next prints `Asha Pass`. The handler receives the runtime error as text. Syntax errors must be fixed before execution.

</details>

<details>
<summary><strong>Files and data</strong> · Remember a preference after the program exits</summary>

```luk
db_put("study.lukdb", "language", "Hinglish")
print(db_get("study.lukdb", "language"))
```

Run the second line again in a new process from the same directory. The value persists in a local JSON file. Keys and values are text. Use one process per database. It has no encryption or SQL support.

For plain files, `write_file` creates a new file, `append_file` adds text, and `read_file` reads it. Use plain filenames in a writable folder. Studio uses the script folder. PowerShell uses your current directory. See [storage.luk](rust/examples/storage.luk) for an example that creates two files.

</details>

<details>
<summary><strong>Background jobs</strong> · Run two calculations</summary>

```luk
function work(n):
    return sum(range(n))

a = async("work", 100)
b = spawn("work", 50)
print(await(a) + await(b))
```

The result is `6175`. Each job receives copies of its arguments. Collect every result once with `await`. It waits for completion and forwards output or errors. Up to eight workers can be outstanding. A worker cannot start another worker or receive an agent handle.

</details>

<details>
<summary><strong>Modules and local packages</strong> · Share a function across programs</summary>

Run these once from the extracted folder.

```powershell
.\luk.exe pkg add examples\maths.luk
.\luk.exe pkg list
```

Save the following as `squares.luk` beside `luk.exe`. Run `.\luk.exe squares.luk` to print `144`.

```luk
lao "luk_packages/maths.luk"
print(square(12))
```

Imports use a relative path on a top-level line. The local package manager copies the module and expands its imports. It refuses to overwrite an installed file. There is no public package registry in this preview.

</details>

## Share a program

**Bundle the full interpreter** to give someone your study assistant. From the folder containing `study.luk`, run the following commands.

```powershell
.\luk.exe build study.luk -o study.exe
.\study.exe
```

The executable includes the interpreter, the script, expanded imports, and the miniature model. The recipient can run this example on Windows x64 without installing Luk, Rust, or Python. Source text remains readable inside the bundle. Keep secrets out of it. Scripts that use Ollama still need that server.

**Compile a scalar program** if you have a configured Rust toolchain with `rustc` on your PATH.

```powershell
.\luk.exe native examples\native.luk -o sums.exe
.\sums.exe
```

The output is `Sum = 55`. Native mode translates a subset of Luk to Rust and invokes the compiler. It supports untyped scalar assignments, arithmetic, text, comparisons, single-value printing, conditions, and simple loops. Use `build` for programs with collections, functions, classes, or agents.

## Example library

Each link opens an included program. To try one, run `.\luk.exe examples\filename.luk` with its actual filename.

| Explore | Programs |
| --- | --- |
| New in this preview | [Hinglish input](rust/examples/boli.luk) · [Data](rust/examples/data.luk) · [Pipelines](rust/examples/pipeline.luk) · [Study coach](rust/examples/mentor.luk) |
| Start here | [Your name](rust/examples/start.luk) · [Clock](rust/examples/clock.luk) · [English conditions](rust/examples/english.luk) · [Variables](rust/examples/variables.luk) |
| Functions and repetition | [Friends](rust/examples/friends.luk) · [Everyday English](rust/examples/everyday.luk) · [Math module](rust/examples/maths.luk) · [App using the module](rust/examples/app.luk) |
| Organize data | [Arrays](rust/examples/arrays.luk) · [Linked lists](rust/examples/linkedlist.luk) · [Stacks, queues and maps](rust/examples/structures.luk) · [Trees, heaps and graphs](rust/examples/algorithms.luk) |
| Build applications | [Objects](rust/examples/objects.luk) · [Exceptions](rust/examples/errors.luk) · [Workers](rust/examples/workers.luk) · [Storage](rust/examples/storage.luk) · [Native compilation](rust/examples/native.luk) |
| Experiment offline | [Demo agent](rust/examples/demo.luk) · [Batch prompts](rust/examples/batch.luk) · [Agent queue](rust/examples/agent_queue.luk) · [Miniature model](rust/examples/offline.luk) |
| Use a local model | [Tutor](rust/examples/tutor.luk) · [Writer and translator](rust/examples/team.luk) |

## Troubleshooting

| What you see | What to try |
| --- | --- |
| PowerShell cannot find `luk.exe` | Extract the ZIP, open the folder containing the executable, and type `.\luk.exe --version`. |
| Studio cannot launch | Check that Windows Forms and PowerShell are available. If local policy blocks scripts, use the CLI. |
| A prompt receives no answer in Studio | Run interactive examples in a terminal. |
| Unexpected indentation | Replace tabs with spaces. Align `warna` or `nahi toh` with its matching `agar`. |
| Unknown name | Define the variable before use. Put literal words in quotes. |
| An array index fails | A three-item array has indexes 0, 1 and 2. Use `-1` for the last item. |
| Import cannot be resolved | Check the path relative to the importing script and use a quoted `.luk` filename. |
| An agent repeats the question | The `demo` backend echoes inputs. Try `tiny` for the offline lesson or configure Ollama. |
| Ollama request fails | Verify the local server is running, the model tag matches, and the model can reply within 90 seconds. |
| Build refuses an existing file | Pick a new output filename. |
| Native compiler rejects a feature | Use `luk build` for the full language. |

## Inside the interpreter

1. The [module loader](rust/src/bundle.rs) resolves local imports and rejects cycles.
2. The [parser](rust/src/parser.rs) reads tokens, groups indented blocks, and maps English and Hindi forms to the same statements.
3. The [runtime](rust/src/main.rs) evaluates expressions, runs functions, and manages variables, conversations, and workers.
4. [Collections](rust/src/collections.rs) and [extensions](rust/src/ext.rs) provide data structures, algorithms, file access, and storage. The [native compiler](rust/src/native.rs) is a separate path for supported programs.

The interpreter limits a run to 100,000 statements and 24 nested function calls. These limits do not provide a sandbox. Only run scripts you trust.

### Build and test from source

With Git, Rust, and Cargo available, use a fresh checkout.

```sh
git clone https://github.com/nirakarpatel/luk.git
cd luk/rust
cargo test --locked
cargo run --locked -- examples/clock.luk
cargo build --release --locked
```

The Windows binary appears at `target/release/luk.exe`. The repository’s PowerShell development scripts expect a private portable toolchain under `.tools`. The Cargo commands above work with a standard configured toolchain.

### Where Luk goes next

The public beta checklist includes testing on a clean Windows machine, verifying real local-model conversations, and gathering feedback from learners. Better diagnostics, controlled agent tools, and a shared parser for the browser playground are longer-term goals.

If a sentence feels awkward or a valid program fails, [open an issue](https://github.com/nirakarpatel/luk/issues/new) with the Luk version, a short example, the result you expected, and what you saw. Remove any private prompts or credentials first.

[Core language reference](rust/LANGUAGE.md) · [0.4 feature notes](rust/FEATURES.md) · [Roadmap](rust/PLAN.md) · [Preview archives](rust/dist) · [Back to top](#luk)
