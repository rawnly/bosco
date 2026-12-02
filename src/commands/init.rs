use std::{fs::OpenOptions, io::Write, path::Path};

use crate::{git, shell};
use anyhow::{bail, Context, Result};

pub fn exec(target: Option<String>) -> Result<()> {
    if target.as_deref() == Some("config") {
        let path = Path::new(&git::worktree_root()?).join("bosco_config.yml");
        let result = OpenOptions::new().write(true).create_new(true).open(&path).and_then(|mut file| file.write_all(b"# Files to copy from the bare repository into each new worktree.\ncopy:\n  - .env\n  - .npmrc\n"));
        match result {
            Ok(()) => println!("Created {}", path.display()),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                bail!("{} already exists; leaving it unchanged", path.display())
            }
            Err(error) => {
                return Err(error).with_context(|| format!("creating {}", path.display()))
            }
        }
        return Ok(());
    }

    let shell = match target {
        Some(value) => Some(
            value
                .parse::<shell::Shell>()
                .map_err(|_| anyhow::anyhow!("unsupported shell: {value}"))?,
        ),
        None => shell::detect(),
    };
    let hook = shell::generate_hook(shell.unwrap_or_default());
    println!("{hook}");
    Ok(())
}
