use super::*;
#[derive(Clone, Debug, PartialEq)]
enum T {
    Word(String),
    Text(String),
    Num(f64),
    Op(String),
    End,
}
#[derive(Debug, Clone)]
pub enum E {
    Lit(V),
    List(Vec<E>),
    Var(String),
    Call(String, Vec<E>),
    Bin(String, Box<E>, Box<E>),
}
#[derive(Clone, Debug)]
pub enum S {
    Define(String, Vec<String>, Block),
    Return(E),
    Repeat(E, Block),
    Each(String, E, Block),
    Call(E),
    Print(E),
    Set(String, E),
    If(E, Block, Block),
    While(E, Block),
}
pub type Block = Vec<(usize, S)>;

fn lex(s: &str) -> R<Vec<T>> {
    let mut it = s.chars().peekable();
    let mut out = vec![];
    while let Some(c) = it.next() {
        if c.is_whitespace() {
            continue;
        }
        let mut w = c.to_string();
        out.push(if c == '"' || c == '\'' {
            let mut t = String::new();
            loop {
                let a = it.next().ok_or("missing closing quote")?;
                if a == c {
                    break;
                }
                t.push(if a == '\\' {
                    match it.next().ok_or("missing escape")? {
                        'n' => '\n',
                        't' => '\t',
                        x => x,
                    }
                } else {
                    a
                })
            }
            T::Text(t)
        } else if c.is_ascii_digit() {
            while it.peek().is_some_and(|x| x.is_ascii_digit() || *x == '.') {
                w.push(it.next().unwrap())
            }
            T::Num(w.parse().map_err(|_| "invalid number")?)
        } else if c.is_alphabetic() || c == '_' {
            while it.peek().is_some_and(|x| x.is_alphanumeric() || *x == '_') {
                w.push(it.next().unwrap())
            }
            T::Word(w)
        } else {
            if "=!<>".contains(c) && it.peek() == Some(&'=') {
                w.push(it.next().unwrap())
            }
            T::Op(w)
        })
    }
    out.push(T::End);
    Ok(out)
}
struct Parser(std::collections::VecDeque<T>);
impl Parser {
    fn take(&mut self, s: &str) -> bool {
        if matches!(self.0.front(),Some(T::Op(x)) if x==s) {
            self.0.pop_front();
            true
        } else {
            false
        }
    }
    fn expr(&mut self, min: u8) -> R<E> {
        let mut left = match self.0.pop_front() {
            Some(T::Op(o)) if o == "[" => {
                let mut items = vec![];
                if !self.take("]") {
                    loop {
                        items.push(self.expr(0)?);
                        if self.take("]") {
                            break;
                        }
                        if !self.take(",") {
                            return Err("expected comma or ] in list".into());
                        }
                    }
                }
                E::List(items)
            }
            Some(T::Num(n)) => E::Lit(V::N(n)),
            Some(T::Text(t)) => E::Lit(V::Text(t)),
            Some(T::Word(n)) if self.take("(") => {
                let mut args = vec![];
                if !self.take(")") {
                    loop {
                        args.push(self.expr(0)?);
                        if self.take(")") {
                            break;
                        }
                        if !self.take(",") {
                            return Err("expected comma or )".into());
                        }
                    }
                }
                E::Call(n, args)
            }
            Some(T::Word(n)) => match n.as_str() {
                "true" | "sach" => E::Lit(V::Bool(true)),
                "false" | "jhooth" => E::Lit(V::Bool(false)),
                _ => E::Var(n),
            },
            Some(T::Op(o)) if o == "(" => {
                let x = self.expr(0)?;
                if !self.take(")") {
                    return Err("missing )".into());
                }
                x
            }
            Some(T::Op(o)) if o == "-" => {
                E::Bin(o, Box::new(E::Lit(V::N(0.))), Box::new(self.expr(6)?))
            }
            _ => return Err("expected a value".into()),
        };
        loop {
            let (op, prec) = match self.0.front() {
                Some(T::Word(w)) => match w.as_str() {
                    "and" | "aur" => ("and".to_owned(), 2),
                    "or" | "ya" => ("or".to_owned(), 1),
                    "is" | "barabar" => ("==".to_owned(), 3),
                    _ => break,
                },
                Some(T::Op(o)) => (
                    o.clone(),
                    match o.as_str() {
                        "==" | "!=" | "<" | ">" | "<=" | ">=" => 3,
                        "+" | "-" => 4,
                        "*" | "/" | "%" => 5,
                        _ => break,
                    },
                ),
                _ => break,
            };
            if prec < min {
                break;
            }
            self.0.pop_front();
            left = E::Bin(op, Box::new(left), Box::new(self.expr(prec + 1)?))
        }
        Ok(left)
    }
}
fn expression(s: &str) -> R<E> {
    let mut p = Parser(lex(s)?.into());
    let e = p.expr(0)?;
    if p.0.front() != Some(&T::End) {
        return Err(
            "unexpected text after expression. Put words in quotes or use dikha - message".into(),
        );
    }
    Ok(e)
}
fn keyword<'a>(s: &'a str, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|k| {
        s.strip_prefix(k)
            .filter(|r| r.is_empty() || r.starts_with([' ', '(', ':', '\t']))
            .map(str::trim_start)
    })
}
fn valid(n: &str) -> bool {
    matches!(lex(n).as_deref(), Ok([T::Word(_), T::End]))
        && !matches!(n, "true" | "false" | "sach" | "jhooth")
}
fn simple(s: &str) -> R<S> {
    if let Some(v) = keyword(s, &["return", "wapas", "lautaao"]) {
        return Ok(S::Return(expression(v)?));
    }
    if let Some(q) = keyword(s, &["ask me", "mujhse pucho"]) {
        let (msg, name) = q
            .rsplit_once(" -> ")
            .ok_or("try: ask me \"Your name? \" -> name")?;
        if !valid(name.trim()) {
            return Err("expected a name after ->".into());
        }
        return Ok(S::Set(
            name.trim().into(),
            E::Call("input".into(), vec![expression(msg)?]),
        ));
    }
    if let Some(t) = keyword(
        s,
        &[
            "dikha", "dikhaa", "dekhao", "print", "bolo", "say", "show", "dikhao",
        ],
    ) {
        return Ok(S::Print(if let Some(msg) = t.strip_prefix('-') {
            E::Lit(V::Text(msg.trim().into()))
        } else {
            expression(t)?
        }));
    }
    let t = keyword(s, &["let", "rakh", "maan lo", "set"]).unwrap_or(s);
    if t == s && t.contains('(') {
        if let Ok(e @ E::Call(..)) = expression(t) {
            return Ok(S::Call(e));
        }
    }
    let (n, v) = if let Some((name, rest)) = t.split_once(char::is_whitespace) {
        if let Some(value) = keyword(rest.trim(), &["is", "to", "hai"]) {
            (name, value)
        } else {
            t.split_once('=')
                .ok_or("try: naam = \"Asha\" or bolo - Namaste")?
        }
    } else {
        t.split_once('=')
            .ok_or("try: naam = \"Asha\" or bolo - Namaste")?
    };
    let n = n.trim();
    if !valid(n) {
        return Err("invalid variable name".into());
    }
    Ok(S::Set(n.into(), expression(v)?))
}
// Delimiters inside quoted strings belong to the string.
fn outside(s: &str, mark: char) -> Option<usize> {
    let mut q = None;
    let mut esc = false;
    for (i, c) in s.char_indices() {
        if esc {
            esc = false;
            continue;
        }
        if q.is_some() {
            if c == '\\' {
                esc = true
            } else if Some(c) == q {
                q = None
            }
        } else if c == mark {
            return Some(i);
        } else if c == '"' || c == '\'' {
            q = Some(c)
        }
    }
    None
}
const ELSE: &[&str] = &[
    "else",
    "nahi toh",
    "nahin toh",
    "nahi to",
    "nahin_to",
    "nahi_toh",
    "warna",
];
type Lines<'a> = std::collections::VecDeque<(usize, usize, &'a str)>;
fn body(lines: &mut Lines, indent: usize, inline: &str, n: usize) -> R<Block> {
    if !inline.is_empty() {
        return Ok(vec![(n, simple(inline)?)]);
    }
    let d = lines.front().ok_or("missing indented block")?.1;
    if d <= indent {
        return Err("indent the next line".into());
    }
    block(lines, d)
}
fn statement(lines: &mut Lines, d: usize, s: &str, n: usize) -> R<S> {
    let (head, tail) = outside(s, ':')
        .map(|i| (s[..i].trim(), s[i + 1..].trim()))
        .unwrap_or((s, ""));
    if let Some(h) = keyword(head, &["function", "kaam", "def"]) {
        if d != 0 {
            return Err("define functions at the top level".into());
        }
        let (name, params) = h
            .strip_suffix(')')
            .and_then(|x| x.split_once('('))
            .ok_or("try: kaam greet(naam):")?;
        if !valid(name.trim()) {
            return Err("invalid function name".into());
        }
        let mut names = vec![];
        if !params.trim().is_empty() {
            for x in params.split(',').map(str::trim) {
                if !valid(x) || names.iter().any(|y| y == x) {
                    return Err("invalid or duplicate parameter".into());
                }
                names.push(x.to_string())
            }
        }
        return Ok(S::Define(
            name.trim().into(),
            names,
            body(lines, d, tail, n)?,
        ));
    }
    if let Some(h) = keyword(head, &["for each", "for", "har"]) {
        let (name, rest) = h
            .split_once(char::is_whitespace)
            .ok_or("try: har naam in names:")?;
        let list =
            keyword(rest.trim(), &["in", "mein", "me"]).ok_or("use in or mein before the list")?;
        if !valid(name) {
            return Err("invalid loop variable".into());
        }
        return Ok(S::Each(
            name.into(),
            expression(list)?,
            body(lines, d, tail, n)?,
        ));
    }
    let repeat = keyword(head, &["repeat", "dohrao"]);
    if repeat.is_some() || (head.ends_with(" baar") && head.split_whitespace().count() == 2) {
        let h = repeat.unwrap_or(head);
        let count = h
            .strip_suffix(" times")
            .or_else(|| h.strip_suffix(" baar"))
            .unwrap_or(h);
        return Ok(S::Repeat(expression(count)?, body(lines, d, tail, n)?));
    }
    let cond = keyword(s, &["if", "agar"]);
    if let Some(t) = cond.or_else(|| keyword(s, &["while", "jabtak", "jab tak"])) {
        let (test, tail) = outside(t, ':')
            .map(|i| (&t[..i], t[i + 1..].trim()))
            .unwrap_or((t, ""));
        let test = test.trim();
        let test = test
            .strip_suffix(" then")
            .or_else(|| test.strip_suffix(" toh"))
            .unwrap_or(test);
        let test = test.strip_suffix(" hai").unwrap_or(test);
        let e = expression(test)?;
        let mut inline = tail;
        let mut other = None;
        if cond.is_some() {
            if let Some(i) = outside(tail, ',') {
                if let Some(rest) = keyword(tail[i + 1..].trim(), ELSE) {
                    inline = tail[..i].trim();
                    other = Some((n, rest))
                }
            }
        }
        let yes = body(lines, d, inline, n)?;
        if cond.is_none() {
            return Ok(S::While(e, yes));
        }
        if other.is_none() {
            if let Some(&(m, j, u)) = lines.front() {
                if d == j {
                    if let Some(r) = keyword(u, ELSE) {
                        lines.pop_front();
                        other = Some((m, r))
                    }
                }
            }
        }
        let no = if let Some((m, r)) = other {
            if keyword(r, &["if", "agar"]).is_some() {
                vec![(m, statement(lines, d, r, m)?)]
            } else {
                body(lines, d, r.trim_start_matches(':').trim(), m)?
            }
        } else {
            vec![]
        };
        Ok(S::If(e, yes, no))
    } else {
        simple(s)
    }
}
fn block(lines: &mut Lines, d: usize) -> R<Block> {
    let mut b = vec![];
    while let Some(&(n, j, t)) = lines.front() {
        if j < d {
            break;
        }
        if j > d {
            return Err(format!("line {n}: unexpected indentation"));
        }
        lines.pop_front();
        let x = statement(lines, d, t, n).map_err(|e| {
            if e.starts_with("line ") {
                e
            } else {
                format!("line {n}: {e}")
            }
        })?;
        b.push((n, x))
    }
    Ok(b)
}
pub fn parse(src: &str) -> R<Block> {
    let mut lines = Lines::new();
    for (i, s) in src.trim_start_matches('\u{feff}').lines().enumerate() {
        let t = s[..outside(s, '#').unwrap_or(s.len())].trim_end();
        if t.is_empty() {
            continue;
        }
        let d = t.len() - t.trim_start().len();
        if t[..d].contains('\t') {
            return Err(format!("line {}: indent with spaces", i + 1));
        }
        lines.push_back((i + 1, d, t.trim_start()))
    }
    block(&mut lines, 0)
}
