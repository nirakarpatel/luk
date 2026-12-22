use super::*;
use std::{fs, path::Path};
pub fn package(args: &[String]) -> R<()> {
    let dir = Path::new("luk_packages");
    if dir.is_symlink() {
        return Err("package directory cannot be a symlink".into());
    }
    match args {
        [cmd] if cmd == "list" => {
            if dir.exists() {
                let mut files = fs::read_dir(dir)
                    .map_err(|e| e.to_string())?
                    .filter_map(|e| e.ok())
                    .map(|e| e.file_name())
                    .collect::<Vec<_>>();
                files.sort();
                for f in files {
                    println!("{}", f.to_string_lossy())
                }
            }
        }
        [cmd, file] if cmd == "add" => {
            let name = Path::new(file)
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or("invalid module name")?;
            if !name.ends_with(".luk")
                || !name
                    .trim_end_matches(".luk")
                    .chars()
                    .all(|x| x.is_alphanumeric() || x == '_')
            {
                return Err("use a simple module name like maths.luk".into());
            }
            let src = bundle::load(file)?;
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            let mut dest = fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(dir.join(name))
                .map_err(|e| e.to_string())?;
            dest.write_all(src.as_bytes()).map_err(|e| e.to_string())?;
            println!("Installed {name}. Use import \"luk_packages/{name}\"");
        }
        _ => return Err("usage: luk pkg add file.luk | luk pkg list".into()),
    }
    Ok(())
}
