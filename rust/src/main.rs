mod parser;
use parser::*;
use serde_json::{json, Value};
use std::{collections::HashMap, io::Write};
type R<T> = Result<T, String>;
#[derive(Debug, Clone, PartialEq)]
pub enum V {
    N(f64),
    Text(String),
    Bool(bool),
    Agent(usize),
    List(Vec<V>),
}
impl V {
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
        }
    }
    fn truth(&self) -> bool {
        match self {
            V::N(n) => *n != 0.,
            V::Text(t) => !t.is_empty(),
            V::Bool(b) => *b,
            V::List(xs) => !xs.is_empty(),
            V::Agent(_) => true,
        }
    }
}
fn binary(op: &str, a: V, b: V) -> R<V> {
    match op {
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
        let answer = if self.model == "demo" {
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
    remaining: usize,
    functions: HashMap<String, (Vec<String>, Block)>,
    result: Option<V>,
    depth: usize,
    globals: HashMap<String, V>,
}
impl VM<'_> {
    fn eval(&mut self, e: &E) -> R<V> {
        match e {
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
                let args = params.iter().map(|x| self.eval(x)).collect::<R<Vec<_>>>()?;
                if let Some((names, body)) = self.functions.get(n).cloned() {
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
                    self.depth += 1;
                    let status = self.run(&body);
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
                    ("agent" | "sahayak", [V::Text(model), V::Text(role)]) => {
                        let id = self.agents.len();
                        self.agents.push(Agent {
                            model: model.clone(),
                            history: vec![json!({"role":"system","content":role})],
                        });
                        Ok(V::Agent(id))
                    }
                    ("ask" | "pucho" | "poochho", [V::Agent(i), V::Text(t)]) => self.agents[*i]
                        .ask(t, "http://127.0.0.1:11434/api/chat")
                        .map(V::Text),
                    ("input" | "padho", [V::Text(msg)]) => {
                        write!(self.out, "{msg}")
                            .and_then(|_| self.out.flush())
                            .map_err(|e| e.to_string())?;
                        let mut s = String::new();
                        std::io::stdin()
                            .read_line(&mut s)
                            .map_err(|e| e.to_string())?;
                        Ok(V::Text(s.trim_end_matches(['\r', '\n']).to_string()))
                    }
                    _ => Err(format!("unknown function or wrong arguments for {n}")),
                }
            }
        }
    }
    fn run(&mut self, b: &Block) -> R<()> {
        for (n, s) in b {
            if self.result.is_some() {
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
                    self.run(b)?;
                    if self.result.is_some() {
                        break;
                    }
                }
            }
            S::Each(name, e, b) => {
                let V::List(items) = self.eval(e)? else {
                    return Err("use a list like [1, 2, 3] after in / mein".into());
                };
                for item in items {
                    self.vars.insert(name.clone(), item);
                    self.run(b)?;
                    if self.result.is_some() {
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
                self.vars.insert(n.clone(), v);
            }
            S::If(e, y, n) => {
                let test = self.eval(e)?.truth();
                self.run(if test { y } else { n })?
            }
            S::While(e, b) => {
                while self.result.is_none() && self.eval(e)?.truth() {
                    self.run(b)?
                }
            }
        }
        Ok(())
    }
}
fn execute(src: &str, out: &mut dyn Write) -> R<()> {
    VM {
        vars: HashMap::new(),
        agents: vec![],
        out,
        remaining: 100000,
        functions: HashMap::new(),
        result: None,
        depth: 0,
        globals: HashMap::new(),
    }
    .run(&parse(src)?)
}
fn cli() -> R<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let file = match args.as_slice() {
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
    let src = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    if args.len() == 2 && args[0] == "check" {
        parse(&src)?;
        println!("Syntax OK");
        Ok(())
    } else {
        execute(&src, &mut std::io::stdout())
    }
}
fn cli_help() -> R<()> {
    println!("LUK   /   Apni Boli. Apna Code.\n\n  luk examples/start.luk     Meet Luk\n  luk examples/friends.luk   Lists and functions\n  luk examples/demo.luk      Offline agent demo\n  luk check file.luk         Check syntax\n  luk file.luk               Run your program\n\nTry writing:  3 baar: bolo - Namaste!");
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
