use anyhow::{Result, bail};
use console::Style;

use crate::commands::Command;
use crate::commands::echo::Echo;
use crate::dict::Dict;
use crate::input::{self, Input, InputContext};
use crate::parser::{self, Category, Token};

// todo: read config from JSON file
#[derive(Debug, Default)]
pub struct ShellConfig {
	pub output_sitelen: bool,
	pub input_key8: bool,
}

#[derive(Debug, Default, Clone)]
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

		if !submitted_input.is_empty() {
			self.input += " ";
		}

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
		let msg = self.history.last().cloned().unwrap_or_default();
		let msg_count = self.history.len();

		let normal = Style::new();
		let gray = Style::new().on_black().on_bright();
		let bright = Style::new().black().on_white();
		let white = Style::new().black().on_white().on_bright();

		// todo: insert proper input mode indicator
		let index = self.format(&format!("nanpa {msg_count:02} la | "), &white);
		let command = self.format(&msg.command, &white);
		let response = self.format(&msg.response, &normal);
		let input = self.format(&format!("$ {}", self.input), &gray);
		let input_preview = self.format(&format!("@{}", self.input_preview), &bright);
		let mode = self.format("nasin mute", &normal);

		format!("{index}{command}\n{response}\n{input}{input_preview}\n{mode}")
		// todo: insert global state, like current dir etc
		// todo: create cursor
	}

	fn format(&self, text: &str, style: &Style) -> String {
		let Self { config, dict, .. } = &self;

		let output = if config.output_sitelen {
			let tokens = parser::parse(text);
			use Category::*;
			tokens // todo: proper context-based spacing
				.iter()
				.map(|Token { category, content }| match category {
					Some(category) => match category {
						Word => dict.encode_sitelen(content).unwrap_or(content.into()),
						Punctuation => dict.encode_sitelen(content).unwrap(),
						OtherText | LineBreak => content.into(),
						Hidden => "".into(),
					},
					None => content.into(), // idea: mark as error
				})
				.collect::<Vec<_>>()
				.join(" ")
		} else {
			text.to_owned()
		};

		style.apply_to(output).to_string()
	}
}
