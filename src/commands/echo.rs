use crate::commands::Command;

#[derive(Debug)]
pub struct Echo;

impl Command for Echo {
	fn run(&self, input: &str) -> anyhow::Result<String> {
		Ok(input.to_owned())
	}
}
