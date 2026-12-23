# Luk programming guide

Open **Luk IDE.exe** and try [boli.luk](examples/boli.luk). Run with F5. Check syntax with F6. Use Ctrl+J to ask Luk AI for a program. No account or API key is needed on the configured Windows machine.

## Think in names

~~~luk
naam <- Asha
suno - Favourite city? -> city
likho - Namaste {naam}! Welcome to {city}.
~~~

The arrow stores text. Use = for a computed value. In a message, {name} looks up a variable and {a + b} evaluates an expression. The first closing brace ends the expression. Use normal quoted strings for literal braces, punctuation such as # or semicolons, or multiline escapes. Existing bolo - text stays literal. For negative calculations use bolo(-2 ** 2). The leading dash of bolo - starts a message.

## Define your own logic

~~~luk
kaam bonus lo score, extra
    wapas clamp(score + extra, 0, 100)

naam <- Asha
score = bonus(72, 5)
agar score >= 40 toh
    likho - Shabash {naam}! Score {score}
warna
    likho - Try again, {naam}.
~~~

Indent the body with spaces. A function without parameters still uses empty parentheses. Use ** for powers. It groups from the right. Comparisons, aur, ya and nahi can be combined with parentheses. English keywords and older Luk forms still work.

## Chain functions in reading order

~~~luk
kaam passing lo score
    wapas score >= 40

kaam square lo n
    wapas n ** 2

marks = [35, 50, 70, 90]
average = marks phir chuno(passing) phir ausat
likho - Passing average {average}
bolo [1, 2, 3] |> map(square) |> sum
~~~

This prints 70 and 14. Each stage receives the previous result as its first argument. The pipe has lower precedence than arithmetic and comparison. A bare stage name calls it with one argument. See [pipeline.luk](examples/pipeline.luk) and [data.luk](examples/data.luk).

| Operation | What it does |
| --- | --- |
| badlo(items, fn), map(items, fn) | Transform each item with a one-parameter function. The zero-argument map() still builds a dictionary. |
| chuno(items, fn), filter(items, fn) | Retain items that pass a test. |
| sameto(items, fn, start), reduce(items, fn, start) | Combine the running value and next item using a two-parameter function. |
| any(items, fn), all(items, fn) | Stop as soon as the answer is known. |
| mean, average, ausat, median, variance, stdev | Numeric summaries. Variance and standard deviation use the whole population. |
| pow, floor, ceil, sin, cos, tan, log, pi(), clamp | Angles in radians and natural logarithms. |
| enumerate, zip, flatten, reversed, sorted, frequencies | Zero-based positions, shortest-input pairing, one-level flattening, ordering and counts. |
| slice(value, start, end) | End excluded. Negative offsets count from the end. Text uses Unicode scalar values. |
| words, replace, starts_with, ends_with, count | Whitespace splitting, substitution, prefix and suffix tests, occurrence counts. |
| from_json, to_json | Decode or encode text, finite numbers, booleans, nulls, lists and maps. Arrays encode as JSON lists. |

Callbacks must be defined Luk functions. Supply either their names directly or a string containing the name. Data pipelines return new values. The interpreter uses floating-point numbers. Large JSON integers may lose precision.

## Local language models

~~~luk
role <- You are a patient teacher.
teacher = llm("local", role)
suno - Ask a question -> question
reply = prompt(teacher, question)
likho - Teacher says {reply}
~~~

Open [mentor.luk](examples/mentor.luk) for an interactive study coach with score processing, a JSON report and an LLM call. Local calls use Qwen2.5 Coder 0.5B on the CPU and load the model for each turn. Conversations share history through the same agent. Use a new agent for a fresh conversation. Local replies have a 224-token limit and can end mid-sentence. The model can make mistakes. Use llm("demo", role) for an echo test, or specify an installed Ollama model name for the existing loopback API. The aliases agent, sahayak, ask and pucho also work.

## Scope

These additions target the interpreter, REPL and interpreter bundles. The native compiler still handles only its previous subset. Bundles do not embed local model weights. The interpreter has a 100,000-statement limit and a call depth limit of 24. It does not import Python libraries. See [language syntax](LANGUAGE.md), [collections and jobs](FEATURES.md), and [Luk AI setup](ide/README.md).

