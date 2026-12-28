mod input;
mod output;

use anyhow::Result;
use console::Key;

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
	// setup
	config: ShellConfig,
	dict: Dict,

	// input
	input: String,        // before cursor
	input_end: Vec<char>, // after cursor, reversed

	// sub-input
	input_buffer: String,
	input_mode: u8,
	input_mode_cycling: bool,

	// actions
	editor: Editor,
	// todo: turn history into file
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
			// todo: when TP, apply to whole words only
			ArrowLeft => {
				if let Some(x) = self.input.pop() {
					self.input_end.push(x);
				}
			}
			ArrowRight => {
				if let Some(x) = self.input_end.pop() {
					self.input.push(x);
				}
			}

			Home => self.input_end.extend(self.input.chars().rev()),
			End => self.input += self.input_end.iter().rev().collect::<String>().as_str(),

			// deletion
			Del => _ = self.input_end.pop(),

			Backspace => {
				if !self.input_buffer.is_empty() {
					self.input_buffer.pop();
				} else {
					self.input.pop();
				}
			}

			// todo: command history
			ArrowUp => {}
			ArrowDown => {}

			// todo: change active line
			PageUp => {}
			PageDown => {}

			// other
			CtrlC => std::process::exit(0),
			Char(ch) => self.numpad_input(*ch),
			Tab => self.numpad_input('\t'),
			Enter => {} // TODO: submit

			Escape | Alt | Insert | BackTab | Shift => {}
			_ => {}
		}

		self.output()
	}
}
