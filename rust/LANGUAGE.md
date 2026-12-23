# Luk 0.4 | Core language guide

Luk runs locally through a Rust interpreter. The Windows preview includes the runtime. Internet access is unnecessary for the core language and demo agent.

## First steps in PowerShell

    .\luk.exe repl
    .\luk.exe -e 'print(2 + 3)'
    .\luk.exe examples\arrays.luk
    .\luk.exe check examples\app.luk
    .\luk.exe build examples\app.luk -o squares.exe
    .\squares.exe

The interactive shell keeps variables and functions across commands. Press Enter on a blank line to finish an indented block. Use :quit to exit. Write imports in files.

## Variables and types

    var name = "Asha"
    rakh city = "Mumbai"
    int count = 3
    price: float = 19.75
    bool ready = sach
    char grade = "A"
    const rate = 2
    sthir title = "Luk"
    pending = khali
    count += 1
    print(name, count, price * count)

Plain assignment creates or updates a variable. The prefixes var, let, rakh and maan lo are optional. A typed declaration checks later assignments. Constants reject reassignment, indexed writes and changes through methods. Top-level variables live for one program. Names assigned inside a function are local. Functions can read global variables. Collections are copied on assignment and function calls. Return a changed value to share it. Agent handles share their conversation.

| Type | Meaning |
| --- | --- |
| int | Whole-number value |
| float, number | Numeric value including fractions |
| string, text, str | UTF-8 text |
| char | Text with one Unicode scalar value |
| bool | true, false, sach, jhooth |
| null | Missing value, also khali |
| list, array, linkedlist, stack, queue, set, map | Collections |
| agent | Conversational assistant |
| any | Accept any value |

Numbers use 64-bit floating point. Keep exact integers within plus or minus 9,007,199,254,740,991. A char is stored as a string. type(x) reports the runtime value, so a whole-valued float reports int. Use number("3.14"), int(4.9), bool(x) and text(x) for conversion.

## Separators and operators

| Syntax | Meaning |
| --- | --- |
| newline or ; | Separate statements at the same indentation level |
| spaces | Indent a block. Use consistent indentation |
| : | Start a block, separate a map key and value or add a type |
| , | Separate arguments, parameters, items or map entries |
| ( ) | Group an expression or call a function |
| [ ] | Write a list or access an index |
| { } | Create a dictionary |
| . | Call a method |
| # | Comment to the end of a line |
| single or double quotes | Text, including literal punctuation |

Lists, maps and calls may span lines. A semicolon ends an inline statement. To guard multiple statements, indent them on subsequent lines. Use parentheses for negative printed values because bolo - message is literal shorthand.

Operators include + - * / %, comparisons == != < <= > >=, and assignments = += -= *= /= %=. Use and / aur / &&, or / ya / || and not / nahi / ! for logic. Logical and and or skip an unnecessary right operand. Adding two lists concatenates them. Adding text joins displayed values.

## Collections

    array scores = [70, 82, 95]
    scores[0] += 10
    print(scores[-1])
    grid = array(2, array(3, 0))
    grid[0][1] = 7
    print(grid)

Indexes start at zero. Negative indexes count from the end. Invalid indexes, missing keys, division by zero and empty pops produce errors. A typed array keeps its length across assignments. array(n) creates n nulls. array(n, value) fills each slot with its own copy. Use array([1, 2]) for literal values.

    names = ["Asha", "Dev"]
    names.push("Noor")
    names.insert(1, "Kabir")
    names[0] = "Anaya"
    print(names.pop())
    print(names.join(", "))

    linkedlist line = ["Asha", "Noor"]
    line.push_front("Kabir")
    line.push_back("Dev")
    print(line.pop_front())
    print(line)

A linked list uses Rust's doubly linked LinkedList. End insertion and removal operate directly on the named variable. Indexing walks nodes. Prefer arrays or lists for frequent random access.

| Collection | Operations |
| --- | --- |
| list or suchi | push, append, jodo, prepend, insert, remove, pop, pop_front, clear, reverse, sort |
| array | indexed updates, reverse, sort |
| linkedlist or kadi | push_front, push_back, pop_front, pop_back, insert, remove, reverse, clear |
| stack | push, pop, peek, clear. Last in, first out |
| queue | enqueue, dequeue, peek, clear. First in, first out |
| set | add, remove, contains, clear. Unique values in insertion order |
| map or dict | put, get, keys, values, remove, contains, clear. Text keys in sorted order |

Use xs.push(x) or push(xs, x). Mutating methods require a named collection. Indexed writes support nested paths. insert and remove use an index for sequences. Popping returns the removed value. Sort accepts homogeneous numeric or string lists and arrays. Empty collections are false in conditions.

    profile = {"name": "Asha", "scores": [8, 10]}
    profile["scores"][0] += 1
    profile["total"] = sum(profile["scores"])
    print(profile.get("city", "Unknown"))
    for k in keys(profile):
        print(k, profile[k])

## Loops and helpers

    har i mein range(1, 10):
        agar i == 3: jaari
        agar i > 5: ruko
        bolo i

range(stop), range(start, stop) and range(start, stop, step) exclude stop. Negative steps count down. Use break / ruko to exit a loop and continue / jaari to skip an iteration. Iteration takes a snapshot. Maps yield keys and text yields Unicode scalar values.

- Collections support len, ginti, contains, first, last and list conversion.
- Math includes sum, min, max, abs, round and sqrt.
- Strings support upper, lower, trim, split and join.
- The interpreter limits execution to 100,000 statements, 24 nested calls and up to 100,000 items from a single range or sized array constructor. These limits do not make it a sandbox.

## Modules and standalone apps

    lao "maths.luk"
    print(square(9))

Use import or lao with a double-quoted relative .luk path on a top-level line. Modules load once before the importing file and share the global namespace. Cyclic imports fail. Runtime line numbers apply to the combined source. check validates syntax and resolves imports. It does not execute the program.

build packages the interpreter and combined UTF-8 source in one executable for the current platform. It refuses to overwrite files. The source remains readable, so never embed secrets. The bundle runs the interpreter internally. It includes the tiny educational model. See FEATURES.md for the native compiler subset and offline completions. General agent calls require a local Ollama server. Only run trusted programs.

## Examples to try

Start with variables.luk, arrays.luk, linkedlist.luk and structures.luk. Then try app.luk for modules and agent_queue.luk for an offline assistant processing a queue.

## Hinglish syntax, pipelines and local AI

See [the expanded guide](EXPANDED.md) for quote-free messages, functions, data processing, JSON and local LLM examples.
