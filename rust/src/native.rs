//! Compile the scalar subset through rustc. Only parsed expressions reach the emitter.
use super::*;
use std::{
    path::Path,
    process::{Command, Stdio},
};
type Symbols = BTreeMap<String, usize>;
fn expr(e: &E, sym: &Symbols) -> R<String> {
    Ok(match e {
        E::Lit(V::N(n)) if n.is_finite() => format!("N({n:?})"),
        E::Lit(V::Bool(b)) => format!("B({b})"),
        E::Lit(V::Text(t)) => format!("T({t:?}.to_string())"),
        E::Var(name) => format!(
            "v[{}].clone().expect(\"unassigned variable\")",
            sym.get(name)
                .ok_or_else(|| format!("unknown name {name}"))?
        ),
        E::Not(x) => format!("B(!truth({}))", expr(x, sym)?),
        E::Bin(op, a, b) => {
            let l = expr(a, sym)?;
            let r = expr(b, sym)?;
            match op.as_str() {
                "and" => format!("B(truth({l}) && truth({r}))"),
                "or" => format!("B(truth({l}) || truth({r}))"),
                _ => format!("binary({op:?},{l},{r})"),
            }
        }
        _ => return Err("native mode supports scalar expressions only".into()),
    })
}
fn emit(block: &Block, vars: &mut Symbols) -> R<String> {
    let mut body = String::new();
    for (line, stmt) in block {
        body.push_str("tick(&mut fuel);\n");
        body.push_str(&match stmt {
            S::Set(n, e) => {
                let rhs = expr(e, vars)?;
                let next = vars.len();
                let id = vars.entry(n.clone()).or_insert(next);
                format!("v[{id}]=Some({rhs});")
            }
            S::Update(n, k, op, e) if k.is_empty() => {
                let id = vars.get(n).ok_or("unknown variable")?;
                let lhs = expr(&E::Var(n.clone()), vars)?;
                let rhs = expr(e, vars)?;
                format!("v[{id}]=Some(binary({op:?},{lhs},{rhs}));")
            }
            S::Print(e) => format!("println!(\"{{}}\",show(&{}));", expr(e, vars)?),
            S::If(e, y, n) => format!(
                "if truth({}){{{}}}else{{{}}}",
                expr(e, vars)?,
                emit(y, vars)?,
                emit(n, vars)?
            ),
            S::While(e, b) => format!("while truth({}){{{}}}", expr(e, vars)?, emit(b, vars)?),
            S::Repeat(e, b) => format!(
                "for _ in 0..count({}){{{}}}",
                expr(e, vars)?,
                emit(b, vars)?
            ),
            S::Flow(stop) => {
                if *stop {
                    "break;".into()
                } else {
                    "continue;".into()
                }
            }
            _ => {
                return Err(format!(
                "line {line}: unsupported native statement. Use luk build for the full runtime."
            ))
            }
        });
        body.push('\n')
    }
    Ok(body)
}
const PRELUDE: &str = r#"
#![allow(unused)]
#[derive(Clone, PartialEq)] enum Scalar {N(f64),B(bool),T(String)}
use Scalar::*;
fn tick(f:&mut u32){*f=f.checked_sub(1).expect("statement limit")}
fn show(v:&Scalar)->String{match v{N(n)=>n.to_string(),B(b)=>b.to_string(),T(t)=>t.clone()}}
fn truth(v:Scalar)->bool{match v{N(n)=>n!=0.,B(b)=>b,T(t)=>!t.is_empty()}}
fn count(v:Scalar)->usize{if let N(n)=v{if n.fract()==0.&&(0.0..=100000.).contains(&n){return n as usize}}panic!("invalid repeat count")}
fn binary(op:&str,a:Scalar,b:Scalar)->Scalar{
 if op=="=="{return B(a==b)}if op=="!="{return B(a!=b)}
 if op=="+"&&(matches!(a,T(_))||matches!(b,T(_))){return T(show(&a)+&show(&b))}
 let (N(x),N(y))=(a,b) else{panic!("expected numbers")};
 match op{"+"=>N(x+y),"-"=>N(x-y),"*"=>N(x*y),"/"|"%" if y==0.=>panic!("division by zero"),"/"=>N(x/y),"%"=>N(x%y),"<"=>B(x<y),">"=>B(x>y),"<="=>B(x<=y),">="=>B(x>=y),_=>panic!("invalid operator")}
}
"#;
pub fn compile(file: &str, dest: &str) -> R<()> {
    let mut symbols = Symbols::new();
    let code = emit(&parse(&bundle::load(file)?)?, &mut symbols)?;
    let source=format!("{PRELUDE} fn main(){{let mut fuel=100000u32;let mut v:Vec<Option<Scalar>>=vec![None;{}];{code}}}",symbols.len());
    let path = Path::new(dest);
    if path.exists() || path.is_symlink() || dest.starts_with('-') || dest.starts_with('@') {
        return Err("choose a new output filename".into());
    }
    let mut child = Command::new("rustc")
        .args([
            "--crate-name",
            "luk_app",
            "--edition=2021",
            "-O",
            "-o",
            dest,
            "-",
        ])
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("rustc is required for native mode: {e}"))?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .map_err(|e| e.to_string())?;
    if !child.wait().map_err(|e| e.to_string())?.success() {
        return Err("native build failed".into());
    }
    println!("Compiled {dest}");
    Ok(())
}
