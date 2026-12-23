mod ext;
mod local;
mod native;
mod packages;
mod standard;
mod tiny;
#[derive(Clone, Debug)]
pub struct MaxHeap(std::collections::BinaryHeap<i64>);
impl PartialEq for MaxHeap {
    fn eq(&self, other: &Self) -> bool {
        self.0.clone().into_sorted_vec() == other.0.clone().into_sorted_vec()
    }
}
mod bundle;
mod collections;
use collections::*;
use std::collections::{BTreeMap, LinkedList, VecDeque};
mod parser;
use parser::*;
use serde_json::{json, Value};
use std::{collections::HashMap, io::Write};
type R<T> = Result<T, String>;
#[derive(Debug, Clone, PartialEq)]
pub enum V {
    Object(String, BTreeMap<String, V>),
    Tree(std::collections::BTreeSet<i64>),
    Graph(ext::Edges),
    Heap(MaxHeap),
    Task(usize),
    N(f64),
    Text(String),
    Bool(bool),
    Agent(usize),
    List(Vec<V>),
    Null,
    Array(Vec<V>),
    Chain(LinkedList<V>),
    Map(BTreeMap<String, V>),
    Stack(Vec<V>),
    Queue(VecDeque<V>),
    Set(Vec<V>),
}
impl V {
    fn transferable(&self) -> bool {
        match self {
            V::Agent(_) | V::Task(_) => false,
            V::List(xs) | V::Stack(xs) | V::Set(xs) | V::Array(xs) => {
                xs.iter().all(V::transferable)
            }
            V::Map(m) | V::Object(_, m) => m.values().all(V::transferable),
            V::Chain(xs) => xs.iter().all(V::transferable),
            V::Queue(xs) => xs.iter().all(V::transferable),
            _ => true,
        }
    }
    fn show(&self) -> String {
        match self {
            V::N(n) => n.to_string(),
            V::Text(s) => s.clone(),
            V::Bool(b) => b.to_string(),
            V::List(xs) => format!(
                "[{}]",
                xs.iter().map(V::show).collect::<Vec<_>>().join(", ")
            ),
            V::Agent(i) => format!("<agent {}>", i + 1),
            _ => self.display_collection(),
        }
    }
    fn truth(&self) -> bool {
        match self {
            V::N(n) => *n != 0.,
            V::Text(t) => !t.is_empty(),
            V::Bool(b) => *b,
            V::List(xs) => !xs.is_empty(),
            V::Agent(_) | V::Object(..) | V::Task(_) => true,
            _ => self.size().unwrap_or(0) > 0,
        }
    }
}
fn binary(op: &str, a: V, b: V) -> R<V> {
    match op {
        "+" if matches!((&a, &b), (V::List(_), V::List(_))) => {
            if let (V::List(mut x), V::List(y)) = (a, b) {
                x.extend(y);
                return Ok(V::List(x));
            }
            unreachable!()
        }
        "==" => return Ok(V::Bool(a == b)),
        "!=" => return Ok(V::Bool(a != b)),
        "+" if matches!(a, V::Text(_)) || matches!(b, V::Text(_)) => {
            return Ok(V::Text(a.show() + &b.show()))
        }
        _ => (),
    }
    let (V::N(x), V::N(y)) = (a, b) else {
        return Err(format!("{op} needs numbers"));
    };
    Ok(match op {
        "+" => V::N(x + y),
        "-" => V::N(x - y),
        "*" => V::N(x * y),
        "/" | "%" if y == 0. => return Err("division by zero".into()),
        "/" => V::N(x / y),
        "%" => V::N(x % y),
        "<" => V::Bool(x < y),
        ">" => V::Bool(x > y),
        "<=" => V::Bool(x <= y),
        ">=" => V::Bool(x >= y),
        _ => return Err("unknown operator".into()),
    })
}
struct Agent {
    model: String,
    history: Vec<Value>,
}
impl Agent {
    fn ask(&mut self, prompt: &str, endpoint: &str) -> R<String> {
        let mut turns = self.history.clone();
        turns.push(json!({"role":"user","content":prompt}));
        let answer = if self.model == "local" {
            local::generate(&turns)?
        } else if self.model == "demo" {
            format!("[demo {}] {}", turns.len() / 2, prompt)
        } else {
            let body = json!({"model":self.model,"messages":turns,"stream":false}).to_string();
            let config = ureq::Agent::config_builder()
                .proxy(None)
                .max_redirects(0)
                .timeout_global(Some(std::time::Duration::from_secs(90)))
                .build();
            let raw = ureq::Agent::new_with_config(config)
                .post(endpoint)
                .header("Content-Type", "application/json")
                .send(body.as_str())
                .map_err(|e| format!("Ollama: {e}. Check the server and model '{}'", self.model))?
                .body_mut()
                .read_to_string()
                .map_err(|e| e.to_string())?;
            let v: Value = serde_json::from_str(&raw).map_err(|_| "invalid model response")?;
            v["message"]["content"]
                .as_str()
                .ok_or("missing model answer")?
                .to_string()
        };
        turns.push(json!({"role":"assistant","content":answer}));
        self.history = turns;
        Ok(answer)
    }
}
struct VM<'a> {
    vars: HashMap<String, V>,
    agents: Vec<Agent>,
    out: &'a mut dyn Write,
    classes: HashMap<String, Vec<String>>,
    tasks: Vec<Option<std::thread::JoinHandle<(R<V>, Vec<u8>)>>>,
    worker: bool,
    remaining: usize,
    rules: HashMap<String, (String, bool)>,
    flow: Option<bool>,
    loops: usize,
    functions: HashMap<String, (Vec<String>, Block)>,
    result: Option<V>,
    depth: usize,
    globals: HashMap<String, V>,
}
impl VM<'_> {
    fn writable(&self, n: &str) -> R<()> {
        if self.rules.get(n).is_some_and(|r| r.1) {
            return Err(format!("cannot change constant {n}"));
        }
        Ok(())
    }
    fn store(&mut self, n: &str, v: V) -> R<()> {
        self.writable(n)?;
        let result = if let Some((ty, _)) = self.rules.get(n) {
            let val = v.checked(ty)?;
            if let (Some(V::Array(old)), V::Array(new)) = (self.vars.get(n), &val) {
                if old.len() != new.len() {
                    return Err("array has fixed length".into());
                }
            }
            val
        } else {
            v
        };
        self.vars.insert(n.to_owned(), result);
        Ok(())
    }
    fn iteration(&mut self, b: &Block) -> R<bool> {
        self.loops += 1;
        let status = self.run(b);
        self.loops -= 1;
        status?;
        Ok(self.flow.take() == Some(true) || self.result.is_some())
    }
    fn eval(&mut self, e: &E) -> R<V> {
        match e {
            E::Not(x) => Ok(V::Bool(!self.eval(x)?.truth())),
            E::Map(pairs) => {
                let mut m = BTreeMap::new();
                for (k, v) in pairs {
                    let k = key(&self.eval(k)?)?;
                    m.insert(k, self.eval(v)?);
                }
                Ok(V::Map(m))
            }
            E::Index(base, k) => {
                if let E::Var(n) = base.as_ref() {
                    let i = self.eval(k)?;
                    return self
                        .vars
                        .get(n)
                        .or_else(|| self.globals.get(n))
                        .ok_or_else(|| format!("unknown name {n}"))?
                        .read(&i);
                }
                self.eval(base)?.read(&self.eval(k)?)
            }
            E::List(xs) => xs
                .iter()
                .map(|x| self.eval(x))
                .collect::<R<Vec<_>>>()
                .map(V::List),
            E::Bin(o, a, b) if o == "and" || o == "or" => {
                let first = self.eval(a)?.truth();
                Ok(V::Bool(if o == "and" {
                    first && self.eval(b)?.truth()
                } else {
                    first || self.eval(b)?.truth()
                }))
            }
            E::Lit(x) => Ok(x.clone()),
            E::Var(n) => self
                .vars
                .get(n)
                .or_else(|| self.globals.get(n))
                .cloned()
                .ok_or_else(|| {
                    format!("unknown name '{n}'. Define it first or put text in quotes.")
                }),
            E::Bin(o, a, b) => binary(o, self.eval(a)?, self.eval(b)?),
            E::Call(n, params) => {
                if !self.functions.contains_key(n) {
                    if matches!(
                        n.as_str(),
                        "badlo" | "chuno" | "sameto" | "filter" | "reduce" | "any" | "all"
                    ) || (n == "map" && params.len() == 2)
                    {
                        return self.pipeline(n, params);
                    }
                    if mutator(n) {
                        let Some(E::Var(target)) = params.first() else {
                            return Err(format!("{n} requires a named collection"));
                        };
                        self.writable(target)?;
                        let args = params[1..]
                            .iter()
                            .map(|x| self.eval(x))
                            .collect::<R<Vec<_>>>()?;
                        let v = self
                            .vars
                            .get_mut(target)
                            .ok_or_else(|| format!("unknown local collection {target}"))?;
                        return mutate(n, v, &args);
                    }
                    if matches!(n.as_str(), "len" | "length" | "ginti") {
                        if let [E::Var(x)] = params.as_slice() {
                            if let Some(v) = self.vars.get(x).or_else(|| self.globals.get(x)) {
                                return Ok(V::N(v.size()? as f64));
                            }
                        }
                    }
                }
                let args = params.iter().map(|x| self.eval(x)).collect::<R<Vec<_>>>()?;
                if let Some(fields) = self.classes.get(n) {
                    if fields.len() != args.len() {
                        return Err(format!("{n} requires {} fields", fields.len()));
                    }
                    return Ok(V::Object(
                        n.clone(),
                        fields.iter().cloned().zip(args).collect(),
                    ));
                }
                let method = if let Some(V::Object(class, _)) = args.first() {
                    format!("{class}.{n}")
                } else {
                    String::new()
                };
                if let Some((names, body)) = self
                    .functions
                    .get(&method)
                    .or_else(|| self.functions.get(n))
                    .cloned()
                {
                    if names.len() != args.len() {
                        return Err(format!(
                            "{n} expects {} arguments, got {}",
                            names.len(),
                            args.len()
                        ));
                    }
                    if self.depth >= 24 {
                        return Err("too many nested function calls".into());
                    }
                    if self.depth == 0 {
                        self.globals = self.vars.clone()
                    }
                    let old =
                        std::mem::replace(&mut self.vars, names.into_iter().zip(args).collect());
                    let rules = std::mem::take(&mut self.rules);
                    let loops = std::mem::take(&mut self.loops);
                    self.depth += 1;
                    let status = self.run(&body);
                    self.rules = rules;
                    self.loops = loops;
                    self.depth -= 1;
                    self.vars = old;
                    if self.depth == 0 {
                        self.globals.clear()
                    }
                    let value = self.result.take();
                    status?;
                    return Ok(value.unwrap_or_else(|| V::Text(String::new())));
                }
                match (n.as_str(), args.as_slice()) {
                    ("spawn" | "async" | "chalao", [V::Text(name), rest @ ..]) => {
                        if self.worker || self.tasks.iter().flatten().count() >= 8 {
                            return Err("worker limit reached".into());
                        }
                        if !self.functions.contains_key(name) {
                            return Err("spawn needs a defined function name".into());
                        }
                        if !rest.iter().all(V::transferable) {
                            return Err("agents and tasks cannot move to workers".into());
                        }
                        let job = E::Call(name.clone(), rest.iter().cloned().map(E::Lit).collect());
                        let functions = self.functions.clone();
                        let classes = self.classes.clone();
                        let id = self.tasks.len();
                        let handle = std::thread::Builder::new()
                            .stack_size(8 * 1024 * 1024)
                            .spawn(move || {
                                let mut out = vec![];
                                let mut worker = machine(&mut out);
                                worker.worker = true;
                                worker.functions = functions;
                                worker.classes = classes;
                                let value = worker.eval(&job).and_then(|v| {
                                    if v.transferable() {
                                        Ok(v)
                                    } else {
                                        Err("agents and tasks cannot leave workers".into())
                                    }
                                });
                                drop(worker);
                                (value, out)
                            })
                            .map_err(|e| e.to_string())?;
                        self.tasks.push(Some(handle));
                        Ok(V::Task(id))
                    }
                    ("await" | "intezar", [V::Task(i)]) => {
                        let h = self
                            .tasks
                            .get_mut(*i)
                            .and_then(Option::take)
                            .ok_or("unknown or already awaited task")?;
                        let (result, out) = h.join().map_err(|_| "worker failed")?;
                        self.out.write_all(&out).map_err(|e| e.to_string())?;
                        result
                    }
                    ("length" | "len" | "ginti", [V::List(l)]) => Ok(V::N(l.len() as f64)),
                    ("length" | "len" | "ginti", [V::Text(t)]) => {
                        Ok(V::N(t.chars().count() as f64))
                    }
                    ("number" | "sankhya", [V::Text(t)]) => t
                        .trim()
                        .parse::<f64>()
                        .ok()
                        .filter(|n| n.is_finite())
                        .map(V::N)
                        .ok_or("enter a number like 42".into()),
                    ("number" | "sankhya", [V::N(v)]) => Ok(V::N(*v)),
                    ("text" | "shabd", [x]) => Ok(V::Text(x.show())),
                    ("agent" | "sahayak" | "llm", [V::Text(model), V::Text(role)]) => {
                        let id = self.agents.len();
                        self.agents.push(Agent {
                            model: model.clone(),
                            history: vec![json!({"role":"system","content":role})],
                        });
                        Ok(V::Agent(id))
                    }
                    ("ask" | "pucho" | "poochho" | "prompt", [V::Agent(i), V::Text(t)]) => self
                        .agents
                        .get_mut(*i)
                        .ok_or("agent belongs to another worker")?
                        .ask(t, "http://127.0.0.1:11434/api/chat")
                        .map(V::Text),
                    ("input" | "padho", [V::Text(msg)]) => {
                        if self.worker {
                            return Err("input requires the main thread".into());
                        }
                        write!(self.out, "{msg}")
                            .and_then(|_| self.out.flush())
                            .map_err(|e| e.to_string())?;
                        let mut s = String::new();
                        std::io::stdin()
                            .read_line(&mut s)
                            .map_err(|e| e.to_string())?;
                        Ok(V::Text(s.trim_end_matches(['\r', '\n']).to_string()))
                    }
                    _ => builtin(n, &args),
                }
            }
        }
    }
    fn run(&mut self, b: &Block) -> R<()> {
        for (n, s) in b {
            if self.result.is_some() || self.flow.is_some() {
                break;
            }
            self.remaining = self
                .remaining
                .checked_sub(1)
                .ok_or("statement limit reached")?;
            self.step(s).map_err(|e| {
                if e.starts_with("line ") {
                    e
                } else {
                    format!("line {n}: {e}")
                }
            })?
        }
        Ok(())
    }
    fn step(&mut self, s: &S) -> R<()> {
        match s {
            S::Throw(x) => return Err(self.eval(x)?.show()),
            S::Try(first, name, handler) => {
                if let Err(e) = self.run(first) {
                    self.store(name, V::Text(e))?;
                    self.run(handler)?
                }
            }
            S::Class(name, fields, methods) => {
                self.classes.insert(name.clone(), fields.clone());
                for (_, method) in methods {
                    if let S::Define(m, args, body) = method {
                        self.functions
                            .insert(format!("{name}.{m}"), (args.clone(), body.clone()));
                    }
                }
            }
            S::Flow(stop) => {
                if self.loops == 0 {
                    return Err("break / continue requires a loop".into());
                }
                self.flow = Some(*stop)
            }
            S::Declare(name, ty, c, e) => {
                if self.vars.contains_key(name) {
                    return Err(format!("{name} is already declared"));
                }
                let v = self.eval(e)?.checked(ty)?;
                self.rules.insert(name.clone(), (ty.clone(), *c));
                self.vars.insert(name.clone(), v);
            }
            S::Update(n, keys, op, e) => {
                self.writable(n)?;
                let path = keys.iter().map(|k| self.eval(k)).collect::<R<Vec<_>>>()?;
                let rhs = self.eval(e)?;
                let mut dest = self
                    .vars
                    .get_mut(n)
                    .ok_or_else(|| format!("unknown variable {n}"))?;
                if path.is_empty() {
                    let v = binary(op, dest.clone(), rhs)?;
                    return self.store(n, v);
                }
                for (i, k) in path.iter().enumerate() {
                    dest = dest.slot(k, i + 1 == path.len() && op.is_empty())?
                }
                *dest = if op.is_empty() {
                    rhs
                } else {
                    binary(op, dest.clone(), rhs)?
                }
            }
            S::Define(name, args, b) => {
                self.functions
                    .insert(name.clone(), (args.clone(), b.clone()));
            }
            S::Call(e) => {
                self.eval(e)?;
            }
            S::Return(e) => {
                if self.depth == 0 {
                    return Err("return / wapas belongs inside a function".into());
                }
                self.result = Some(self.eval(e)?);
            }
            S::Repeat(e, b) => {
                let V::N(count) = self.eval(e)? else {
                    return Err("repeat needs a number".into());
                };
                if count.fract() != 0. || !(0.0..=100000.).contains(&count) {
                    return Err("repeat needs a whole number from 0 to 100000".into());
                }
                for _ in 0..count as usize {
                    if self.iteration(b)? {
                        break;
                    }
                }
            }
            S::Each(name, e, b) => {
                let items = self.eval(e)?.items()?;
                for item in items {
                    self.store(name, item)?;
                    if self.iteration(b)? {
                        break;
                    }
                }
            }
            S::Print(e) => {
                let t = self.eval(e)?.show();
                writeln!(self.out, "{t}").map_err(|e| e.to_string())?
            }
            S::Set(n, e) => {
                let v = self.eval(e)?;
                self.store(n, v)?;
            }
            S::If(e, y, n) => {
                let test = self.eval(e)?.truth();
                self.run(if test { y } else { n })?
            }
            S::While(e, b) => {
                while self.result.is_none() && self.eval(e)?.truth() {
                    if self.iteration(b)? {
                        break;
                    }
                }
            }
        }
        Ok(())
    }
}
fn machine(out: &mut dyn Write) -> VM<'_> {
    VM {
        vars: HashMap::new(),
        agents: vec![],
        out,
        classes: HashMap::new(),
        tasks: vec![],
        worker: false,
        remaining: 100000,
        rules: HashMap::new(),
        flow: None,
        loops: 0,
        functions: HashMap::new(),
        result: None,
        depth: 0,
        globals: HashMap::new(),
    }
}
fn execute(src: &str, out: &mut dyn Write) -> R<()> {
    let mut vm = machine(out);
    let result = vm.run(&parse(src)?);
    let mut pending = 0;
    for job in vm.tasks.drain(..).flatten() {
        let _ = job.join();
        pending += 1
    }
    result?;
    if pending > 0 {
        return Err(format!(
            "{pending} uncollected task(s). Use await(task) to collect each result."
        ));
    }
    Ok(())
}
fn repl() -> R<()> {
    let mut stdout = std::io::stdout();
    let mut vm = machine(&mut stdout);
    let mut buf = String::new();
    println!("Luk | :quit exits. Finish blocks with a blank line.");
    loop {
        print!("{}", if buf.is_empty() { "luk> " } else { "... " });
        std::io::stdout().flush().map_err(|e| e.to_string())?;
        let mut line = String::new();
        if std::io::stdin()
            .read_line(&mut line)
            .map_err(|e| e.to_string())?
            == 0
        {
            break;
        }
        if line.trim() == ":quit" {
            break;
        }
        let head = line.trim();
        let natural = !head.contains(':')
            && ([
                "kaam ", "agar ", "har ", "jabtak ", "dohrao ", "jab tak ", "varg ",
            ]
            .iter()
            .any(|k| head.starts_with(k))
                || head == "koshish"
                || head.ends_with(" baar") && head.split_whitespace().count() == 2);
        let block = !buf.is_empty() || head.ends_with(':') || natural;
        buf.push_str(&line);
        if block && !line.trim().is_empty() {
            continue;
        }
        vm.remaining = 100000;
        let result = parse(&buf).or_else(|e| {
            if !block {
                parse(&format!("print({})", buf.trim())).map_err(|_| e)
            } else {
                Err(e)
            }
        });
        if let Err(e) = result.and_then(|b| {
            if let [(_, S::Call(e))] = b.as_slice() {
                let v = vm.eval(e)?;
                if v != V::Null {
                    println!("{}", v.show())
                }
                Ok(())
            } else {
                vm.run(&b)
            }
        }) {
            eprintln!("Luk: {e}")
        }
        buf.clear()
    }
    Ok(())
}
fn cli() -> R<()> {
    if let Some(script) = bundle::embedded().map_err(|e| e.to_string())? {
        return execute(&script, &mut std::io::stdout());
    }
    let args: Vec<_> = std::env::args().skip(1).collect();
    let file = match args.as_slice() {
        [cmd, file, flag, dest] if cmd == "native" && flag == "-o" => {
            return native::compile(file, dest)
        }
        [cmd, rest @ ..] if cmd == "pkg" => return packages::package(rest),
        [cmd, name] if cmd == "build" => return bundle::build(name, None),
        [cmd, name, flag, dest] if cmd == "build" && flag == "-o" => {
            return bundle::build(name, Some(dest))
        }
        [v] if v == "repl" => return repl(),
        [cmd, s] if cmd == "-e" => return execute(s, &mut std::io::stdout()),
        [v] if v == "--version" => {
            println!("luk {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        [] => return cli_help(),
        [v] if v == "--help" => return cli_help(),
        [v] => v,
        [cmd, v] if cmd == "run" || cmd == "check" => v,
        _ => return Err("usage: luk [run|check] file.luk".into()),
    };
    let src = bundle::load(file)?;
    if args.len() == 2 && args[0] == "check" {
        parse(&src)?;
        println!("Syntax OK");
        Ok(())
    } else {
        execute(&src, &mut std::io::stdout())
    }
}
fn cli_help() -> R<()> {
    println!("LUK   /   Apni Boli. Apna Code.\n\n  luk pkg add lib.luk        Install a local module\n  luk pkg list               Show installed files\n  luk native x.luk -o x.exe  Compile scalar code with rustc\n  luk build app.luk          Bundle with the runtime\n  luk repl                   Interactive shell\n  luk -e 'bolo 2 + 3'        Run a line\n  luk examples/start.luk     Meet Luk\n  luk examples/friends.luk   Lists and functions\n  luk examples/demo.luk      Offline agent demo\n  luk check file.luk         Check syntax\n  luk file.luk               Run your program\n\nTry writing:  3 baar: bolo - Namaste!");
    Ok(())
}
fn main() {
    if let Err(e) = cli() {
        eprintln!("Luk: {e}");
        std::process::exit(1)
    }
}
#[cfg(test)]
mod tests;
