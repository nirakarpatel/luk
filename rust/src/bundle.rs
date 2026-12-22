//! Source modules and standalone interpreter bundles.
use super::*;
use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

fn visit(
    p: &Path,
    done: &mut HashSet<PathBuf>,
    active: &mut HashSet<PathBuf>,
    out: &mut String,
) -> R<()> {
    let path = p
        .canonicalize()
        .map_err(|e| format!("{}: {e}", p.display()))?;
    if done.contains(&path) {
        return Ok(());
    }
    if active.len() >= 64 || !active.insert(path.clone()) {
        return Err(format!("cyclic or too deep import: {}", p.display()));
    }
    let s = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", p.display()))?;
    let mut own = String::new();
    for (i, line) in s.trim_start_matches('\u{feff}').lines().enumerate() {
        if let Some(r) = line
            .strip_prefix("import ")
            .or_else(|| line.strip_prefix("lao "))
        {
            let literal = r.trim().trim_end_matches(';').trim();
            let file = literal
                .strip_prefix('"')
                .and_then(|x| x.strip_suffix('"'))
                .ok_or_else(|| {
                    format!("{} line {}: use import \"name.luk\"", p.display(), i + 1)
                })?;
            let sub = Path::new(file);
            if sub.is_absolute() || sub.extension().and_then(|x| x.to_str()) != Some("luk") {
                return Err("imports require relative .luk paths".into());
            }
            visit(
                &path.parent().ok_or("missing module directory")?.join(sub),
                done,
                active,
                out,
            )?;
        } else {
            own.push_str(line)
        }
        own.push('\n');
    }
    parse(&own).map_err(|e| format!("{}: {e}", p.display()))?;
    out.push_str(&own);
    active.remove(&path);
    done.insert(path);
    Ok(())
}
pub fn load(name: &str) -> R<String> {
    let mut out = String::new();
    visit(
        Path::new(name),
        &mut HashSet::new(),
        &mut HashSet::new(),
        &mut out,
    )?;
    Ok(out)
}
// The last eight length bytes and marker identify a source bundle.
const MAGIC: &[u8; 12] = b"LUK-SCRIPT03";
pub fn embedded() -> std::io::Result<Option<String>> {
    let mut f = File::open(std::env::current_exe()?)?;
    let pos = f.seek(SeekFrom::End(-20))?;
    let mut tail = [0; 20];
    f.read_exact(&mut tail)?;
    if &tail[8..] != MAGIC {
        return Ok(None);
    }
    let len = u64::from_le_bytes(tail[..8].try_into().unwrap());
    let start = pos
        .checked_sub(len)
        .ok_or_else(|| std::io::Error::other("invalid Luk bundle"))?;
    f.seek(SeekFrom::Start(start))?;
    let mut src = String::new();
    f.take(len).read_to_string(&mut src)?;
    Ok(Some(src))
}
pub fn build(name: &str, dest: Option<&str>) -> R<()> {
    let src = load(name)?;
    parse(&src)?;
    let path = dest
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(name).with_extension(std::env::consts::EXE_EXTENSION));
    let mut runtime = File::open(std::env::current_exe().map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let save = || -> std::io::Result<()> {
        std::io::copy(&mut runtime, &mut file)?;
        file.write_all(src.as_bytes())?;
        file.write_all(&(src.len() as u64).to_le_bytes())?;
        file.write_all(MAGIC)?;
        file.sync_all()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(fs::Permissions::from_mode(0o755))?
        }
        Ok(())
    };
    let mut save = save;
    save().map_err(|e| e.to_string())?;
    println!("Built {}", path.display());
    Ok(())
}
