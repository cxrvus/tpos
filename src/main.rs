mod commands;
mod dict;
mod input;
mod shell;

use anyhow::Result;
use shell::Shell;

fn main() -> Result<()> {
	let mut shell = Shell::default();
	shell.run()?;
	Ok(())
}
