#![windows_subsystem="windows"]
use std::{env,fs,process::Command};
fn main() -> std::io::Result<()> {
    let root=env::current_exe()?.parent().unwrap().to_owned();
    let ide=root.join("ide");
    let temp=ide.join("cache");
    fs::create_dir_all(&temp)?;
    let mut child=Command::new(ide.join("runtime/pythonw.exe"));
    child.current_dir(&root).arg("-B").arg(ide.join("studio.py"));
    for k in ["TEMP","TMP","HOME","APPDATA","LOCALAPPDATA","USERPROFILE"] {child.env(k,&temp);}
    let log=fs::File::create(temp.join("startup.log"))?;
    child.stderr(log);
    if env::args().nth(1).as_deref()==Some("--self-test") {
        let s=child.env("QT_QPA_PLATFORM","offscreen").arg("--self-test").status()?;
        std::process::exit(s.code().unwrap_or(1))
    }
    child.spawn()?;
    Ok(())
}
