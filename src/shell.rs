use anyhow::{Result, bail};
use console::Term;

use crate::commands::Command;
use crate::commands::echo::Echo;
use crate::input::InputContext;

#[derive(Debug, Default)]
pub struct Shell {
	input_context: InputContext,
	content: String,
	index: u8,
}

impl Shell {
	pub fn run(&mut self) -> Result<()> {
		let term = Term::stdout();

		loop {
			let c = term.read_char()?;
			println!("pressed: {c:?}");
			// todo: parse keys to Key8 and discard others
			// todo: send key to current command
		}
	}

	pub fn run_command(&mut self, command: &str, input: &str) -> Result<String> {
		let command = match command {
			"jasima" => Echo,
			// todo: more commands
			_ => bail!("ilo li lon ala"),
		};

		command.run(input)
	}

	pub fn print_frame() {
		println!("<lon tomo | nasin toki-pona>")
		// todo: fill in values
	}
}
