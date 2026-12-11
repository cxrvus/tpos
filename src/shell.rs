use anyhow::{Result, bail};

use crate::commands::Command;
use crate::commands::echo::Echo;
use crate::dict::Dict;
use crate::input::{Input, InputContext};

// todo: read config from JSON file
#[derive(Debug, Default)]
pub struct ShellConfig {
	pub output_sitelen: bool,
	pub input_key8: bool,
}

#[derive(Debug, Default)]
pub struct Message {
	command: String,
	response: String,
}

impl Message {
	fn start_up() -> Self {
		Self {
			command: "tomo".into(),
			response: "o kama pona tawa ilo sona ni\no sitelen e to seme te tawa jo pi pana sona a"
				.into(),
		}
	}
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
	pub fn new(config: ShellConfig) -> Self {
		Self {
			config,
			history: vec![Message::start_up()],
			..Default::default()
		}
	}

	pub fn eval(&mut self, ch: char) -> Result<String> {
		// todo: read key instead of char
		let submitted_input = self
			.input_context
			.input(&self.dict, &mut self.input_preview, ch);

		self.input += &submitted_input;
		Ok(self.output())
	}

	pub fn run_command(&mut self, command: &str, input: &str) -> Result<String> {
		let command = match command {
			"jasima" => Echo,
			// todo: more commands
			_ => bail!("ilo li lon ala"),
		};

		command.run(input)
	}

	fn output(&self) -> String {
		let msg = self.history.last();

		let mut output = format!("nanpa {:02} la", self.history.len());

		if let Some(msg) = msg {
			output += &msg.command;
			output += "\n";

			output += &msg.response;
			output += "\n";
		}

		// todo: insert proper input mode indicator
		output += &format!(">>>> {}\n", self.input);

		// todo: insert input preview indicator
		// todo: insert global state, like current dir etc
		output += &format!("nasin nena {}\n\n", self.input_preview);

		output

		// TODO: re-add sitelen features
	}
}
