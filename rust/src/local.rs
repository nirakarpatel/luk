//! Optional CPU-only Qwen backend. The model lives beside the installed interpreter.
use super::*;
pub fn generate(turns: &[Value]) -> R<String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let tools = exe
        .parent()
        .ok_or("missing interpreter folder")?
        .join(".tools");
    let weights = tools.join("qwen.gguf");
    let runner = tools.join("lukllama/llama-completion.exe");
    if !weights.is_file() || !runner.is_file() {
        return Err("local model missing: install the Luk CPU model pack beside luk.exe".into());
    }
    let mut prompt = String::new();
    for turn in turns {
        let role = turn["role"].as_str().unwrap_or("user");
        let content = turn["content"]
            .as_str()
            .unwrap_or_default()
            .replace("<|", "< |");
        prompt.push_str(&format!("<|im_start|>{role}\n{content}<|im_end|>\n"));
    }
    prompt.push_str("<|im_start|>assistant\n");
    if prompt.len() > 12000 {
        return Err("local conversation too long, create a new llm".into());
    }
    let mut cmd = std::process::Command::new(runner);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let output = cmd
        .current_dir(&tools)
        .arg("-m")
        .arg(weights)
        .args([
            "-c",
            "4096",
            "-t",
            "4",
            "-n",
            "224",
            "--temp",
            "0.25",
            "--seed",
            "42",
            "--no-warmup",
            "--no-display-prompt",
            "--no-conversation",
            "--no-escape",
            "--simple-io",
            "-p",
            &prompt,
        ])
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err("local model failed to start or exceeded its context".into());
    }
    let raw = String::from_utf8_lossy(&output.stdout);
    let s = raw
        .split("<|im_end|>")
        .next()
        .unwrap_or("")
        .trim()
        .trim_end_matches("[end of text]")
        .trim();
    if s.is_empty() {
        return Err("empty response from local model".into());
    }
    Ok(s.into())
}
