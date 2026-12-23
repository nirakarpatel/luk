use super::*;
use V::*;

fn decode(x: Value) -> R<V> {
    Ok(match x {
        Value::Null => Null,
        Value::Bool(b) => Bool(b),
        Value::String(s) => Text(s),
        Value::Number(n) => N(n.as_f64().ok_or("number out of range")?),
        Value::Array(a) => List(a.into_iter().map(decode).collect::<R<_>>()?),
        Value::Object(m) => Map(m
            .into_iter()
            .map(|(k, v)| Ok((k, decode(v)?)))
            .collect::<R<_>>()?),
    })
}
fn encode(x: &V) -> R<Value> {
    Ok(match x {
        Null => Value::Null,
        Bool(b) => json!(b),
        Text(s) => json!(s),
        N(n) if n.is_finite() => json!(n),
        List(a) | Array(a) => Value::Array(a.iter().map(encode).collect::<R<_>>()?),
        Map(m) => Value::Object(
            m.iter()
                .map(|(k, v)| Ok((k.clone(), encode(v)?)))
                .collect::<R<_>>()?,
        ),
        _ => {
            return Err("JSON requires finite numbers, text, booleans, null, lists or maps".into())
        }
    })
}
pub fn standard(n: &str, a: &[V]) -> R<V> {
    let v = match (n, a) {
        ("from_json", [Text(s)]) => decode(serde_json::from_str(s).map_err(|e| e.to_string())?)?,
        ("to_json", [x]) => Text(encode(x)?.to_string()),
        ("pow", [N(x), N(y)]) => N(x.powf(*y)),
        ("floor", [N(x)]) => N(x.floor()),
        ("ceil", [N(x)]) => N(x.ceil()),
        ("sin", [N(x)]) => N(x.sin()),
        ("cos", [N(x)]) => N(x.cos()),
        ("tan", [N(x)]) => N(x.tan()),
        ("log", [N(x)]) => N(x.ln()),
        ("pi", []) => N(std::f64::consts::PI),
        ("clamp", [N(x), N(lo), N(hi)]) if lo <= hi => N(x.clamp(*lo, *hi)),
        ("mean" | "average" | "ausat" | "median" | "variance" | "stdev", [xs]) => {
            let mut nums = xs
                .clone()
                .items()?
                .into_iter()
                .map(|x| match x {
                    N(v) if v.is_finite() => Ok(v),
                    _ => Err("expected finite numbers"),
                })
                .collect::<Result<Vec<_>, _>>()?;
            let len = nums.len();
            if len == 0 {
                return Err("empty data".into());
            }
            let mean = nums.iter().sum::<f64>() / len as f64;
            N(match n {
                "median" => {
                    nums.sort_by(f64::total_cmp);
                    nums[(len - 1) / 2] * 0.5 + nums[len / 2] * 0.5
                }
                "variance" | "stdev" => {
                    let v = nums.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / len as f64;
                    if n == "variance" {
                        v
                    } else {
                        v.sqrt()
                    }
                }
                _ => mean,
            })
        }
        ("replace", [Text(s), Text(old), Text(new)]) => {
            let count = s.matches(old).count();
            if count.saturating_mul(new.len()) > 16_000_000 {
                return Err("replacement too large".into());
            }
            Text(s.replace(old, new))
        }
        ("starts_with", [Text(s), Text(p)]) => Bool(s.starts_with(p)),
        ("ends_with", [Text(s), Text(p)]) => Bool(s.ends_with(p)),
        ("words", [Text(s)]) => List(s.split_whitespace().map(|x| Text(x.into())).collect()),
        ("count", [Text(s), Text(p)]) => N(s.matches(p).count() as f64),
        ("count", [xs, x]) => N(xs.clone().items()?.iter().filter(|v| *v == x).count() as f64),
        ("slice", [xs, i, j]) => {
            let v = xs.clone().items()?;
            let len = v.len() as i64;
            let index = |x: i64| {
                if x < 0 {
                    (len + x).max(0) as usize
                } else {
                    x.min(len) as usize
                }
            };
            let start = index(integer(i)?);
            let end = index(integer(j)?).max(start);
            if matches!(xs, Text(_)) {
                Text(v[start..end].iter().map(V::show).collect())
            } else {
                List(v[start..end].to_vec())
            }
        }
        ("enumerate", [xs]) => List(
            xs.clone()
                .items()?
                .into_iter()
                .enumerate()
                .map(|(i, x)| List(vec![N(i as f64), x]))
                .collect(),
        ),
        ("zip", [a, b]) => List(
            a.clone()
                .items()?
                .into_iter()
                .zip(b.clone().items()?)
                .map(|(x, y)| List(vec![x, y]))
                .collect(),
        ),
        ("flatten", [a]) => {
            let mut out = vec![];
            for x in a.clone().items()? {
                out.extend(x.items()?)
            }
            List(out)
        }
        ("reversed", [xs]) => List(xs.clone().items()?.into_iter().rev().collect()),
        ("sorted", [xs]) => {
            let mut x = List(xs.clone().items()?);
            mutate("sort", &mut x, &[])?;
            x
        }
        ("frequencies", [xs]) => {
            let mut m = BTreeMap::new();
            for x in xs.clone().items()? {
                if let N(v) = m.entry(key(&x)?).or_insert(N(0.)) {
                    *v += 1.
                }
            }
            Map(m)
        }
        _ => return Err(format!("unknown function or wrong arguments for {n}")),
    };
    if matches!(v,N(x) if !x.is_finite()) {
        return Err(format!("{n} result outside numeric domain"));
    }
    Ok(v)
}
impl VM<'_> {
    pub fn pipeline(&mut self, n: &str, params: &[E]) -> R<V> {
        let expected = if matches!(n, "reduce" | "sameto") {
            3
        } else {
            2
        };
        if params.len() != expected {
            return Err(format!("{n} expects {expected} arguments"));
        }
        let xs = self.eval(&params[0])?.items()?;
        let name = match &params[1] {
            E::Var(k) if self.functions.contains_key(k) => k.clone(),
            e => match self.eval(e)? {
                Text(k) => k,
                _ => return Err("expected a function name".into()),
            },
        };
        if !self.functions.contains_key(&name) {
            return Err(format!("define function {name} first"));
        }
        if self.functions[&name].0.len() != expected - 1 {
            return Err(format!("wrong parameter count for {name}"));
        }
        let mut acc = if expected == 3 {
            self.eval(&params[2])?
        } else {
            Null
        };
        let mut result = vec![];
        for x in xs {
            let mut args = vec![E::Lit(x.clone())];
            if expected == 3 {
                args.insert(0, E::Lit(std::mem::replace(&mut acc, Null)))
            }
            let y = self.eval(&E::Call(name.clone(), args))?;
            match n {
                "map" | "badlo" => result.push(y),
                "filter" | "chuno" => {
                    if y.truth() {
                        result.push(x)
                    }
                }
                "any" => {
                    if y.truth() {
                        return Ok(Bool(true));
                    }
                }
                "all" => {
                    if !y.truth() {
                        return Ok(Bool(false));
                    }
                }
                _ => acc = y,
            }
        }
        Ok(match n {
            "any" => Bool(false),
            "all" => Bool(true),
            "reduce" | "sameto" => acc,
            _ => List(result),
        })
    }
}
