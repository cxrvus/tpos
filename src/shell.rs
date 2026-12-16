use anyhow::{Result, bail};
use console::Style;

use crate::commands::Command;
use crate::commands::echo::Echo;
use crate::dict::Dict;
use crate::input::{Input, InputContext};
use crate::parser::{self, Category, Token};

// todo: read config from JSON file
#[derive(Debug, Default)]
pub struct ShellConfig {
	pub output_latin: bool,
	pub input_key8: bool,
}

#[derive(Debug, Default, Clone)]
pub struct Message {
	command: String,
	response: Option<String>,
}

impl Message {
	fn start_up() -> Self {
		Self {
			command: "tomo".into(),
			response: Some(
				"o kama pona tawa ilo sona ni\no sitelen e te seme to tawa jo pi pana sona a"
					.into(),
			),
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
	input: Vec<String>,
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

	pub fn eval(&mut self, ch: char) -> String {
		// todo: read key instead of char
		let submitted_input = self
			.input_context
			.input(&self.dict, &mut self.input_preview, ch);

		if !submitted_input.is_empty() {
			self.input.push(submitted_input);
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

	pub fn output(&self) -> String {
		let msg = self.history.last().cloned().unwrap_or_default();

		let response = self
			.history
			.iter()
			.rev()
			.find_map(|x| x.response.clone())
			.unwrap_or("ala".into());

		let normal = Style::new();
		let gray = Style::new().black().bright();
		let on_gray = Style::new().on_black().on_bright();
		let white = Style::new().black().on_white().on_bright();

		let input = self.input.join(" ");

		// todo: insert proper input mode indicator
		let command = self.format(&format!("{}|", msg.command), &white);
		let response = self.format(&response, &normal);
		let input = self.format(&format!("${input}|"), &on_gray);
		let input_preview = self.format(&format!("_{}", self.input_preview), &gray);

		format!("{command}\n{response}\n{input}{input_preview}")
		// todo: insert global state, like current dir etc
		// todo: create cursor
	}

	fn format(&self, text: &str, style: &Style) -> String {
		let Self { config, dict, .. } = &self;

		use Category::*;
		// todo: proper context-based spacing
		let output = if !config.output_latin {
			text.lines()
				.map(|line| {
					let tokens = parser::parse(line);

					tokens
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
				})
				.collect::<Vec<_>>()
				.join("\n")
		} else {
			text.to_owned()
		};

		style.apply_to(output).to_string()
	}
}
