# Luk 0.4 development preview

The Windows executable includes the core interpreter, collection library and miniature neural model. Run PowerShell from the extracted directory.

    .\luk.exe examples\objects.luk
    .\luk.exe examples\workers.luk
    .\luk.exe examples\offline.luk
    .\LukStudio.ps1

## Luk Studio on Windows

Open a .luk file or create one. Ctrl+O opens a file, Ctrl+S saves, F6 checks syntax and F5 runs it. The output panel displays stdout and errors when the process ends. Stop terminates a running process. Run and Check save pending changes. For programs requiring interactive keyboard input, run the script in PowerShell. Studio closes standard input. The editor requires Windows Forms and PowerShell.

## Classes and exceptions

    class Student(naam, score):
        function passed(self):
            return self.score >= 40

    s = Student("Asha", 35)
    s.score += 10
    print(s.passed())

Fields are positional constructor parameters. A method's first argument is self. Classes and methods also accept varg and kaam. Objects are values. To persist changes inside a method, return self and assign it back to the original variable. Use distinct method names from built-in mutating methods. Inheritance and access modifiers are outside this preview.

    try:
        throw "Missing name"
    catch problem:
        print(problem)

The Hindi equivalents are koshish, phenko and pakdo. The handler receives a text message. Parsing errors occur before execution.

## Trees, priority queues and graphs

    ids = tree([5, 2, 2, 8])
    ids.insert(3)
    print(list(ids))

    jobs = heap([2, 9, 1])
    print(jobs.pop())

    cities = graph()
    cities.connect("Pune", "Mumbai")
    cities.edge("Mumbai", "Delhi")
    print(cities.path("Pune", "Delhi"))

tree is an ordered integer set backed by a B-tree. Use insert, remove and contains. heap is a binary max-heap of integers with push, peek and pop. Graph vertices are text. edge adds a directed edge, connect adds both directions, neighbors reads adjacency, and path returns a shortest unweighted route using breadth-first search. An unreachable vertex returns null. An unknown vertex raises an error.

## Files and local database

    write_file("first.txt", "One")
    append_file("first.txt", " more")
    print(read_file("first.txt"))
    db_put("demo.lukdb", "name", "Asha")
    print(db_get("demo.lukdb", "name"))
    print(db_keys("demo.lukdb"))
    db_delete("demo.lukdb", "name")

write_file creates a new file and refuses to overwrite it. append_file creates or extends a file. Writes allow .txt, .log, .csv and .json. Use simple filenames in the working directory. Studio runs in the script's directory. The CLI uses the current shell directory.

The database stores text keys and text values in a JSON object. Missing keys return null. It serializes access across threads within the process and replaces the file through a temporary file. Use one process per database. It has no SQL, encryption or multi-process transaction support. Never store credentials in it. Only run trusted programs. File checks do not sandbox a script.

## Asynchronous jobs

    function total(n):
        return sum(range(n))

    a = async("total", 100)
    b = spawn("total", 50)
    print(await(a) + await(b))

spawn, async and chalao start a named function on a worker thread. await or intezar joins the worker, prints its buffered output and returns its result or raises its error. Await every job exactly once. The file runner rejects uncollected jobs. At most eight outstanding workers are allowed. Workers have separate variable scopes and receive copies of arguments and function definitions. No nested workers, interactive input or cross-thread agent handles. This is a thread-backed job API with blocking joins.

## Local packages

    .\luk.exe pkg add examples\maths.luk
    .\luk.exe pkg list

This copies a .luk module and its expanded imports to luk_packages beside your current working directory's scripts. It refuses replacement. Create a script at the project root with the following contents.

    import "luk_packages/maths.luk"
    print(square(12))

This preview uses local files only. It has no public package registry, dependency version solver or automatic updates.

## Native compilation and bundles

    .\luk.exe native examples\native.luk -o sums.exe
    .\sums.exe
    .\luk.exe build examples\offline.luk -o tutor.exe
    .\tutor.exe

native translates a scalar subset to Rust and invokes rustc. Use a configured compiler on PATH. In the development checkout with the portable compiler, use .\native.ps1 examples\native.luk sums.exe. The resulting executable runs independently. Supported constructs include untyped variable assignments, arithmetic, boolean logic, comparisons, text, single-value printing, if, while, repeat, break and continue. Native runtime errors may display Rust diagnostics. Other features require build, which bundles the interpreter and readable source. The compiler is not included in the preview ZIP.

## Tiny offline completions

    print(tiny("what is luk?"))
    print(chhota("luk kya hai"))
    print(tiny("how to repeat"))
    print(tiny("create a queue"))

A 27,264-parameter single-head neural language model uses token and position embeddings, attention and a feed-forward output layer. Greedy decoding stops at the end token or 18 tokens. It is an educational demonstration trained on 32 short prompt and completion pairs. It can reproduce familiar answers but is unreliable for unfamiliar wording. Output is text and never executes automatically. Use the Ollama agent connector for general conversation.

The training corpus and NumPy training code are in model/train.py in the source tree. The Rust binary embeds model/tiny.bin and model/vocab.json. Python is only needed to retrain the weights. The training accuracy printed by the script measures memorization, not performance on unseen prompts.
