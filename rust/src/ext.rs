use super::*;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};
use V::*;
pub type Edges = BTreeMap<String, BTreeSet<String>>;
pub fn change(name: &str, v: &mut V, args: &[V]) -> R<V> {
    match (name, v, args) {
        ("insert" | "add", Tree(xs), [x]) => Ok(Bool(xs.insert(integer(x)?))),
        ("remove", Tree(xs), [x]) => Ok(Bool(xs.remove(&integer(x)?))),
        ("push", Heap(MaxHeap(xs)), [x]) => {
            xs.push(integer(x)?);
            Ok(Null)
        }
        ("pop", Heap(xs), []) => xs.0.pop().map(|x| N(x as f64)).ok_or("empty heap".into()),
        ("connect" | "edge", Graph(g), [Text(a), Text(b)]) => {
            g.entry(a.clone()).or_default().insert(b.clone());
            let dest = g.entry(b.clone()).or_default();
            if name == "connect" {
                dest.insert(a.clone());
            }
            Ok(Null)
        }
        _ => Err(format!("wrong arguments for {name}")),
    }
}
fn bfs(g: &Edges, start: &str, end: &str) -> R<V> {
    if !g.contains_key(start) || !g.contains_key(end) {
        return Err("unknown vertex".into());
    }
    let mut prev = BTreeMap::from([(start, None)]);
    let mut pending = VecDeque::from([start]);
    while let Some(node) = pending.pop_front() {
        if node == end {
            let mut cur = Some(node);
            let mut path = vec![];
            while let Some(x) = cur {
                path.push(Text(x.into()));
                cur = prev[x]
            }
            path.reverse();
            return Ok(List(path));
        }
        for to in &g[node] {
            if !prev.contains_key(to.as_str()) {
                prev.insert(to, Some(node));
                pending.push_back(to)
            }
        }
    }
    Ok(Null)
}
// File builtins keep data under the process working directory.
fn local(name: &str) -> R<PathBuf> {
    let p = Path::new(name);
    if p.components().count() != 1
        || !matches!(p.components().next(), Some(std::path::Component::Normal(_)))
        || name.contains([':', '/', '\\'])
        || p.is_symlink()
    {
        return Err("use a plain local filename".into());
    }
    Ok(p.to_owned())
}
static DB: Mutex<()> = Mutex::new(());
fn db(op: &str, a: &[V]) -> R<V> {
    let _guard = DB.lock().map_err(|_| "database lock failed")?;
    let Some(Text(file)) = a.first() else {
        return Err("expected database name".into());
    };
    if !file.ends_with(".lukdb") {
        return Err("database filename must end in .lukdb".into());
    }
    let p = local(file)?;
    let mut records: BTreeMap<String, String> = match fs::read(&p) {
        Ok(data) => serde_json::from_slice(&data).map_err(|_| "invalid Luk database")?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
        Err(e) => return Err(e.to_string()),
    };
    match (op, &a[1..]) {
        ("db_get", [Text(k)]) => return Ok(records.get(k).cloned().map(Text).unwrap_or(Null)),
        ("db_keys", []) => return Ok(List(records.into_keys().map(Text).collect())),
        ("db_put", [Text(k), Text(v)]) => {
            records.insert(k.clone(), v.clone());
        }
        ("db_delete", [Text(k)]) => {
            records.remove(k);
        }
        _ => {
            return Err(
                "expected db_put(file, text_key, text_value), db_get, db_keys or db_delete".into(),
            )
        }
    }
    let tmp = p.with_extension(format!("lukdb.{}.tmp", std::process::id()));
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| e.to_string())?;
    serde_json::to_writer(&mut f, &records).map_err(|e| e.to_string())?;
    f.sync_all().map_err(|e| e.to_string())?;
    drop(f);
    fs::rename(tmp, p).map_err(|e| e.to_string())?;
    Ok(Null)
}
pub fn extra(n: &str, a: &[V]) -> R<V> {
    match (n, a) {
        ("tiny" | "chhota", [Text(prompt)]) => Ok(Text(tiny::complete(prompt))),
        ("tree" | "heap", []) => extra(n, &[List(vec![])]),
        ("tree" | "heap", [List(xs)]) => {
            let v = xs.iter().map(integer).collect::<R<Vec<_>>>()?;
            Ok(if n == "tree" {
                Tree(v.into_iter().collect())
            } else {
                Heap(MaxHeap(v.into()))
            })
        }
        ("contains", [Tree(xs), x]) => Ok(Bool(xs.contains(&integer(x)?))),
        ("peek", [Heap(MaxHeap(h))]) => h.peek().map(|x| N(*x as f64)).ok_or("empty heap".into()),
        ("graph", []) => Ok(Graph(Edges::new())),
        ("neighbors", [Graph(g), Text(x)]) => Ok(List(
            g.get(x)
                .ok_or("unknown vertex")?
                .iter()
                .cloned()
                .map(Text)
                .collect(),
        )),
        ("path", [Graph(g), Text(x), Text(y)]) => bfs(g, x, y),
        ("db_get" | "db_put" | "db_keys" | "db_delete", _) => db(n, a),
        ("read_file" | "padho_file", [Text(file)]) => fs::read_to_string(local(file)?)
            .map(Text)
            .map_err(|e| e.to_string()),
        ("write_file" | "append_file", [Text(file), Text(content)]) => {
            let p = local(file)?;
            if !matches!(
                p.extension().and_then(|x| x.to_str()),
                Some("txt" | "csv" | "json" | "log")
            ) {
                return Err("use .txt, .csv, .log or .json".into());
            }
            let mut options = fs::OpenOptions::new();
            if n == "write_file" {
                options.write(true).create_new(true);
            } else {
                options.append(true).create(true);
            }
            options
                .open(p)
                .and_then(|mut f| f.write_all(content.as_bytes()))
                .map_err(|e| e.to_string())?;
            Ok(Null)
        }
        _ => standard::standard(n,a),
    }
}
