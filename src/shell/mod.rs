mod input;
mod output;

use anyhow::{Result, bail};
use console::Key;

use crate::commands::Command;
use crate::commands::echo::Echo;
use crate::dict::Dict;

// todo: read config from JSON file
#[derive(Debug, Default)]
pub struct ShellConfig {
	pub output_latin: bool,
	pub input_numpad: bool,
}

#[derive(Debug, Clone)]
pub struct CommandLog {
	command: String,
	response: Result<String, String>,
}

impl CommandLog {
	fn welcome() -> Self {
		Self {
			command: "open".into(),
			response: Ok(
				"o kama pona tawa ilo sona ni\no sitelen e te seme to tawa kama sona a".into(),
			),
		}
	}
}

#[derive(Debug, Default)]
pub struct Editor {
	active: bool,
	path: String,
	content: String,
	line: usize,
}

#[derive(Debug, Default)]
pub struct Shell {
	// Setup
	config: ShellConfig,
	dict: Dict,

	// Input
	cursor_pos: usize,
	input: String,

	input_buffer: String,
	input_preview: String,
	input_mode: u8,
	input_mode_cycling: bool,

	// Actions
	editor: Editor,
	history: Vec<CommandLog>,
}

impl Shell {
	pub fn new(config: ShellConfig) -> Self {
		Self {
			config,
			..Default::default()
		}
	}

	pub fn eval(&mut self, key: &Key) -> String {
		use Key::*;

		match key {
			// navigation
			// todo: move cursor
			ArrowLeft => todo!(),
			ArrowRight => todo!(),
			ArrowUp => todo!(),
			ArrowDown => todo!(),
			Home => todo!(),
			End => todo!(),

			// todo: change active line
			PageUp => todo!(),
			PageDown => todo!(),

			// deletion
			Backspace => todo!(),
			Del => todo!(),

			// other
			CtrlC => std::process::exit(0),
			Char(ch) => todo!("send char"),
			Tab => todo!("send tab char"),
			Enter => todo!("submit"),

			Escape | Alt | Insert | BackTab | Shift => {}
			_ => todo!("handle unknown input"),
		}

		self.output()
	}

	pub fn run_command(&mut self, command: &str, input: &str) -> Result<String> {
		let command = match command {
			"jasima" => Echo,
			// todo: more commands
			_ => bail!("ilo li lon ala"),
		};

		command.run(input)
	}
}
