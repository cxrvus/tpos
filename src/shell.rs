use anyhow::{Result, bail};

use crate::commands::Command;
use crate::commands::echo::Echo;
use crate::dict::Dict;
use crate::input::InputContext;

#[derive(Debug, Default)]
pub struct ShellConfig {
	output_sitelen: bool,
	input_key8: bool,
}

pub enum OutputMethod {
	Latin,
	Sitelen,
}

#[derive(Debug, Default)]
pub struct Message {
	command: String,
	response: String,
}

#[derive(Debug, Default)]
pub struct Shell {
	// Setup
	config: ShellConfig,
	input_context: InputContext,
	dict: Dict,

	// Display
	cursor_pos: usize,
	input: String,
	input_preview: String,

	history: Vec<Message>,
}

impl Shell {
	pub fn eval(&mut self, read_char: fn() -> char) -> Result<()> {
		loop {
			let c = read_char();
			println!("pressed: {c:?}");
			// todo: send key to current input context
			// todo: read key instead of char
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
