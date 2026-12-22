//! Single-head next-token inference for the bundled educational model.
use std::sync::LazyLock;
const D: usize = 48;
static WORDS: LazyLock<Vec<String>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../model/vocab.json")).unwrap());
static WEIGHTS: LazyLock<Vec<f32>> = LazyLock::new(|| {
    include_bytes!("../model/tiny.bin")
        .chunks_exact(4)
        .map(|a| f32::from_le_bytes(a.try_into().unwrap()))
        .collect()
});
fn mat(x: &[f32], w: &[f32], out: usize) -> Vec<f32> {
    let mut y = vec![0.; out];
    for (a, row) in x.iter().zip(w.chunks_exact(out)) {
        for (b, k) in y.iter_mut().zip(row) {
            *b += a * k
        }
    }
    y
}
fn next(ids: &[usize]) -> usize {
    let n = WORDS.len();
    let len = (WEIGHTS.len() - 3 * n * D - 5 * D * D) / D;
    let (emb, w) = WEIGHTS.split_at(n * D);
    let (pos, w) = w.split_at(len * D);
    let (q, w) = w.split_at(D * D);
    let (k, w) = w.split_at(D * D);
    let (v, w) = w.split_at(D * D);
    let (b, c) = w.split_at(D * D * 2);
    let xs: Vec<Vec<f32>> = ids
        .iter()
        .rev()
        .take(len)
        .enumerate()
        .map(|(i, id)| {
            (0..D)
                .map(|j| emb[id * D + j] + pos[(len - 1 - i) * D + j])
                .collect()
        })
        .collect();
    let query = mat(&xs[0], q, D);
    let mut scores: Vec<f32> = xs
        .iter()
        .map(|x| {
            mat(x, k, D)
                .iter()
                .zip(&query)
                .map(|(a, b)| a * b)
                .sum::<f32>()
                / (D as f32).sqrt()
        })
        .collect();
    let max = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    for s in &mut scores {
        *s = (*s - max).exp()
    }
    let total = scores.iter().sum::<f32>();
    let mut h = xs[0].clone();
    for (x, s) in xs.iter().zip(scores) {
        for (a, y) in h.iter_mut().zip(mat(x, v, D)) {
            *a += y * s / total
        }
    }
    let hidden = mat(&h, b, D * 2)
        .into_iter()
        .map(f32::tanh)
        .collect::<Vec<_>>();
    mat(&hidden, c, n)
        .into_iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap()
        .0
}
pub fn complete(prompt: &str) -> String {
    let mut ids = vec![];
    for s in prompt
        .trim_end_matches(['?', '.', '!'])
        .to_lowercase()
        .split_whitespace()
    {
        if let Some(i) = WORDS.iter().position(|w| w == s) {
            ids.push(i)
        }
    }
    if ids.is_empty() {
        return "Try: how to print".into();
    }
    ids.push(WORDS.iter().position(|w| w == "|").unwrap());
    let mut out = vec![];
    for _ in 0..18 {
        let i = next(&ids);
        if i == 0 {
            break;
        }
        out.push(WORDS[i].as_str());
        ids.push(i)
    }
    out.join(" ")
        .replace(" (", "(")
        .replace("( ", "(")
        .replace(" )", ")")
        .replace(" . ", ".")
        .replace(" .", ".")
        .replace(" ,", ",")
        .replace(" :", ":")
        .replace(" !", "!")
}
