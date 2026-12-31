//! Standalone Windows CLI entry. Keep this binary independent of the app's DLLs.
use std::{
    env, fs, io,
    path::Path,
    process::{self, Command},
};

fn run() -> io::Result<i32> {
    let entry = env::current_exe()?;
    // The publisher owns the remaining lines (launcher hashes for safe upgrades).
    let record = fs::read_to_string(entry.with_file_name("cli-launcher.txt"))?;
    let target = Path::new(record.lines().next().unwrap_or_default());
    if !target.is_absolute()
        || !target
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
    {
        return Err(io::Error::other("invalid Ossia executable path"));
    }
    let target = target.canonicalize()?;
    if target == entry.canonicalize()?
        || target.with_file_name("cli-launcher.txt").exists()
            && target.file_name() == entry.file_name()
    {
        return Err(io::Error::other("cannot forward to another Ossia launcher"));
    }
    // No shell or pipes: preserve caller cwd, UTF-16 arguments and MCP stdio.
    let status = Command::new(target).args(env::args_os().skip(1)).status()?;
    Ok(status.code().unwrap_or(1))
}

fn main() {
    match run() {
        Ok(code) => process::exit(code),
        Err(error) => {
            eprintln!("Cannot launch Ossia: {error}");
            process::exit(1);
        }
    }
}
