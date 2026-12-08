use anyhow::Result;

pub mod echo;

pub trait Command {
	fn run(&self, input: &str) -> Result<String>;
}

// todo: implement more commands
