use super::*;
use V::*;
pub fn types(k: &str) -> bool {
    matches!(
        k,
        "any"
            | "int"
            | "float"
            | "number"
            | "bool"
            | "string"
            | "text"
            | "char"
            | "list"
            | "array"
            | "linkedlist"
            | "map"
            | "stack"
            | "queue"
            | "agent"
            | "set"
            | "null"
    )
}
fn index(x: &V, len: usize) -> R<usize> {
    let n = integer(x)?;
    let i = if n < 0 { len as i64 + n } else { n };
    if i < 0 || i >= len as i64 {
        return Err(format!("index {n} outside collection of length {len}"));
    }
    Ok(i as usize)
}
pub fn integer(x: &V) -> R<i64> {
    match x {
        N(n) if n.fract() == 0. && n.abs() <= 9007199254740991. => Ok(*n as i64),
        _ => Err("expected an exact whole number".into()),
    }
}
pub fn key(v: &V) -> R<String> {
    if let Text(s) = v {
        Ok(s.clone())
    } else {
        Err("dictionary keys must be text".into())
    }
}
fn seq<'a>(v: impl Iterator<Item = &'a V>) -> String {
    format!("[{}]", v.map(V::show).collect::<Vec<_>>().join(", "))
}
impl V {
    pub fn kind(&self) -> &'static str {
        match self {
            Object(..) => "object",
            Tree(_) => "tree",
            Graph(_) => "graph",
            Heap(_) => "heap",
            Task(_) => "task",
            N(n) if n.fract() == 0. => "int",
            N(_) => "float",
            Text(_) => "string",
            Bool(_) => "bool",
            Null => "null",
            Agent(_) => "agent",
            List(_) => "list",
            Array(_) => "array",
            Chain(_) => "linkedlist",
            Map(_) => "map",
            Stack(_) => "stack",
            Queue(_) => "queue",
            Set(_) => "set",
        }
    }
    pub fn checked(self, ty: &str) -> R<Self> {
        if ty == "any" || ty == self.kind() {
            return Ok(self);
        }
        match (ty, self) {
            ("float" | "number", v @ N(_)) => Ok(v),
            ("text", v @ Text(_)) => Ok(v),
            ("char", Text(s)) if s.chars().count() == 1 => Ok(Text(s)),
            ("array", List(v)) => Ok(Array(v)),
            ("set", List(v)) => builtin("set", &[List(v)]),
            ("linkedlist", List(v)) => Ok(Chain(v.into_iter().collect())),
            ("stack", List(v)) => Ok(Stack(v)),
            ("queue", List(v)) => Ok(Queue(v.into())),
            (_, x) => Err(format!("expected {ty}, got {}", x.kind())),
        }
    }
    pub fn display_collection(&self) -> String {
        match self {
            Object(name, fields) => format!("{name}{}", Map(fields.clone()).show()),
            Task(i) => format!("<task {i}>"),
            Tree(_) | Graph(_) | Heap(_) => List(self.clone().items().unwrap()).show(),
            Null => "null".into(),
            Map(m) => format!(
                "{{{}}}",
                m.iter()
                    .map(|(k, v)| format!("{k}: {}", v.show()))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Array(xs) | Stack(xs) | Set(xs) => seq(xs.iter()),
            Chain(xs) => seq(xs.iter()),
            Queue(xs) => seq(xs.iter()),
            _ => unreachable!(),
        }
    }
    pub fn size(&self) -> R<usize> {
        Ok(match self {
            Object(_, v) => v.len(),
            Tree(v) => v.len(),
            Graph(v) => v.len(),
            Heap(v) => v.0.len(),
            List(v) | Array(v) | Stack(v) | Set(v) => v.len(),
            Chain(v) => v.len(),
            Queue(v) => v.len(),
            Map(v) => v.len(),
            Text(t) => t.chars().count(),
            _ => return Err("expected a collection or text".into()),
        })
    }
    pub fn items(self) -> R<Vec<V>> {
        match self {
            Tree(v) => Ok(v.into_iter().map(|i| N(i as f64)).collect()),
            Heap(v) => Ok(v
                .0
                .into_sorted_vec()
                .into_iter()
                .rev()
                .map(|i| N(i as f64))
                .collect()),
            Graph(g) => Ok(g.into_keys().map(Text).collect()),
            List(v) | Array(v) | Stack(v) | Set(v) => Ok(v),
            Chain(v) => Ok(v.into_iter().collect()),
            Queue(v) => Ok(v.into_iter().collect()),
            Map(m) => Ok(m.into_keys().map(Text).collect()),
            Text(s) => Ok(s.chars().map(|c| Text(c.to_string())).collect()),
            _ => Err("expected an iterable value".into()),
        }
    }
    pub fn read(&self, k: &V) -> R<V> {
        if let Map(m) | Object(_, m) = self {
            return m
                .get(&key(k)?)
                .cloned()
                .ok_or_else(|| format!("missing key {}", k.show()));
        }
        let i = index(k, self.size()?)?;
        Ok(match self {
            List(v) | Array(v) | Stack(v) => v[i].clone(),
            Queue(v) => v[i].clone(),
            Chain(v) => v.iter().nth(i).unwrap().clone(),
            Text(t) => Text(t.chars().nth(i).unwrap().to_string()),
            _ => return Err("value cannot be indexed".into()),
        })
    }
    pub fn slot(&mut self, k: &V, create: bool) -> R<&mut V> {
        if let Map(m) | Object(_, m) = self {
            let name = key(k)?;
            return if create {
                Ok(m.entry(name).or_insert(Null))
            } else {
                m.get_mut(&name).ok_or("missing dictionary key".into())
            };
        }
        let i = index(k, self.size()?)?;
        match self {
            List(v) | Array(v) => Ok(&mut v[i]),
            Chain(v) => Ok(v.iter_mut().nth(i).unwrap()),
            _ => Err("indexed writes need a list, array, linked list or map".into()),
        }
    }
}
pub fn mutator(n: &str) -> bool {
    matches!(
        n,
        "edge"
            | "connect"
            | "push"
            | "append"
            | "jodo"
            | "prepend"
            | "push_front"
            | "push_back"
            | "pop"
            | "pop_back"
            | "pop_front"
            | "insert"
            | "remove"
            | "enqueue"
            | "dequeue"
            | "add"
            | "clear"
            | "reverse"
            | "sort"
            | "put"
    )
}
pub fn mutate(n: &str, v: &mut V, args: &[V]) -> R<V> {
    if matches!(v, Tree(_) | Graph(_) | Heap(_)) {
        return ext::change(n, v, args);
    }
    let empty = "collection is empty";
    match (n, v, args) {
        ("push" | "append" | "jodo" | "push_back", List(xs) | Stack(xs), [x]) => xs.push(x.clone()),
        ("push" | "append" | "jodo" | "push_back", Chain(xs), [x]) => xs.push_back(x.clone()),
        ("enqueue" | "push_back", Queue(xs), [x]) => xs.push_back(x.clone()),
        ("push_front" | "prepend", Chain(xs), [x]) => xs.push_front(x.clone()),
        ("push_front" | "prepend", List(xs), [x]) => xs.insert(0, x.clone()),
        ("pop" | "pop_back", List(xs) | Stack(xs), []) => return xs.pop().ok_or(empty.into()),
        ("pop" | "pop_back", Chain(xs), []) => return xs.pop_back().ok_or(empty.into()),
        ("pop_front", Chain(xs), []) => return xs.pop_front().ok_or(empty.into()),
        ("pop_front" | "dequeue", Queue(xs), []) => return xs.pop_front().ok_or(empty.into()),
        ("pop_front", List(xs), []) if !xs.is_empty() => return Ok(xs.remove(0)),
        ("insert", List(xs), [k, x]) => {
            let i = index(k, xs.len() + 1)?;
            xs.insert(i, x.clone())
        }
        ("insert", Chain(xs), [k, x]) => {
            let i = index(k, xs.len() + 1)?;
            let mut tail = xs.split_off(i);
            xs.push_back(x.clone());
            xs.append(&mut tail)
        }
        ("remove", List(xs), [k]) => return Ok(xs.remove(index(k, xs.len())?)),
        ("remove", Chain(xs), [k]) => {
            let mut tail = xs.split_off(index(k, xs.len())?);
            let x = tail.pop_front().unwrap();
            xs.append(&mut tail);
            return Ok(x);
        }
        ("put", Map(m), [k, x]) => {
            m.insert(key(k)?, x.clone());
        }
        ("remove", Map(m), [k]) => return m.remove(&key(k)?).ok_or("missing key".into()),
        ("add", Set(xs), [x]) => {
            if !xs.contains(x) {
                xs.push(x.clone())
            }
        }
        ("remove", Set(xs), [x]) => xs.retain(|a| a != x),
        ("reverse", List(xs) | Array(xs), []) => xs.reverse(),
        ("reverse", Chain(xs), []) => *xs = std::mem::take(xs).into_iter().rev().collect(),
        ("sort", List(xs) | Array(xs), []) => {
            if xs.iter().all(|v| matches!(v, N(_))) {
                xs.sort_by(|a, b| match (a, b) {
                    (N(x), N(y)) => x.total_cmp(y),
                    _ => unreachable!(),
                })
            } else if xs.iter().all(|v| matches!(v, Text(_))) {
                xs.sort_by_key(V::show)
            } else {
                return Err("sort needs all numbers or all strings".into());
            }
        }
        ("clear", List(xs) | Set(xs) | Stack(xs), []) => xs.clear(),
        ("clear", Chain(xs), []) => xs.clear(),
        ("clear", Queue(xs), []) => xs.clear(),
        ("clear", Map(m), []) => m.clear(),
        (_, x, _) => {
            return Err(format!(
                "cannot use {n} with {} and these arguments",
                x.kind()
            ))
        }
    }
    Ok(Null)
}
pub fn builtin(n: &str, a: &[V]) -> R<V> {
    Ok(match (n, a) {
        ("type" | "prakar", [x]) => Text(x.kind().into()),
        ("len" | "length" | "ginti", [x]) => N(x.size()? as f64),
        ("array", [k, v]) => {
            let count = integer(k)?;
            if !(0..=100000).contains(&count) {
                return Err("array length must be 0..100000".into());
            }
            Array(vec![v.clone(); count as usize])
        }
        ("array", [N(_)]) => return builtin(n, &[a[0].clone(), Null]),
        (
            "array" | "list" | "linkedlist" | "linked_list" | "stack" | "queue" | "set" | "suchi"
            | "kadi",
            _,
        ) => {
            let xs = match a {
                [] => vec![],
                [v] => v.clone().items()?,
                _ => a.to_vec(),
            };
            match n {
                "array" => Array(xs),
                "stack" => Stack(xs),
                "queue" => Queue(xs.into()),
                "linkedlist" | "linked_list" | "kadi" => Chain(xs.into_iter().collect()),
                "set" => {
                    let mut out = vec![];
                    for x in xs {
                        if !out.contains(&x) {
                            out.push(x)
                        }
                    }
                    Set(out)
                }
                _ => List(xs),
            }
        }
        ("dict" | "map", []) => Map(BTreeMap::new()),
        ("keys", [Map(m)]) => List(m.keys().cloned().map(Text).collect()),
        ("values", [Map(m)]) => List(m.values().cloned().collect()),
        ("get", [Map(m), k, d]) => m.get(&key(k)?).unwrap_or(d).clone(),
        ("peek", [Stack(xs)]) => xs.last().cloned().ok_or("empty stack")?,
        ("peek" | "front", [Queue(xs)]) => xs.front().cloned().ok_or("empty queue")?,
        ("front" | "first", [x]) => x.read(&N(0.))?,
        ("back" | "last", [x]) => x.read(&N(-1.))?,
        ("contains", [Map(m), k]) => Bool(m.contains_key(&key(k)?)),
        ("contains", [Text(s), Text(t)]) => Bool(s.contains(t)),
        ("contains", [x, y]) => Bool(x.clone().items()?.contains(y)),
        ("range" | "seema", _) => {
            let (mut i, stop, step) = match a {
                [b] => (0, integer(b)?, 1),
                [a, b] => (integer(a)?, integer(b)?, 1),
                [a, b, c] => (integer(a)?, integer(b)?, integer(c)?),
                _ => return Err("range needs stop, or start, stop and optional step".into()),
            };
            if step == 0 {
                return Err("range step cannot be zero".into());
            }
            let mut xs = vec![];
            while if step > 0 { i < stop } else { i > stop } {
                if xs.len() == 100000 {
                    return Err("range too large".into());
                }
                xs.push(N(i as f64));
                i += step
            }
            List(xs)
        }
        ("sum" | "min" | "max", [xs]) => {
            let mut x = xs
                .clone()
                .items()?
                .into_iter()
                .map(|v| {
                    if let N(n) = v {
                        Ok(n)
                    } else {
                        Err("expected numeric items")
                    }
                })
                .collect::<Result<Vec<_>, _>>()?;
            N(if n == "sum" {
                x.iter().sum()
            } else {
                let start = x.pop().ok_or("empty collection")?;
                x.into_iter()
                    .fold(start, if n == "min" { f64::min } else { f64::max })
            })
        }
        ("upper", [Text(s)]) => Text(s.to_uppercase()),
        ("lower", [Text(s)]) => Text(s.to_lowercase()),
        ("trim", [Text(s)]) => Text(s.trim().into()),
        ("split", [Text(s), Text(d)]) => List(s.split(d).map(|x| Text(x.into())).collect()),
        ("join", [xs, Text(d)]) => Text(
            xs.clone()
                .items()?
                .iter()
                .map(V::show)
                .collect::<Vec<_>>()
                .join(d),
        ),
        ("abs", [N(x)]) => N(x.abs()),
        ("round", [N(x)]) => N(x.round()),
        ("sqrt", [N(x)]) if *x >= 0. => N(x.sqrt()),
        ("int", [N(x)]) => N(x.trunc()),
        ("int", [Text(s)]) => N(integer(&N(s
            .trim()
            .parse::<f64>()
            .map_err(|_| "expected integer")?))? as f64),
        ("bool", [x]) => Bool(x.truth()),
        _ => return ext::extra(n, a),
    })
}
