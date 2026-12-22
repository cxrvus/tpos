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
	input_context: InputContext,
	dict: Dict,

	// Input
	cursor_pos: usize,
	input: Vec<String>,
	input_preview: String,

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
		let gray = Style::new().black().bright();
		let on_gray = Style::new().on_black().on_bright();

		let print = if self.editor.active {
			todo!("implement editor!")
		} else if let Some(log) = self.history.last() {
			self.format_log(log)
		} else {
			self.format_log(&CommandLog::welcome())
		};

		// todo: insert proper input mode indicator
		let input = self.input.join(" ");
		let input = self.format(&format!("${input}|"), &on_gray);
		let input_preview = self.format(&format!("_{}", self.input_preview), &gray);

		let read = format!("{input}{input_preview}");
		// todo: insert global state, like current dir etc
		// todo: create cursor

		format!("{print}\n{read}")
	}

	fn format(&self, text: &str, style: &Style) -> String {
		let Self { config, dict, .. } = &self;

		use Category::*;
		let output = if !config.output_latin {
			text.lines()
				.map(|line| {
					let mut fmt_line = String::new();

					for Token { category, content } in parser::parse(line) {
						let prepend_space = match fmt_line.chars().count().is_multiple_of(2) {
							true => false,
							false => matches!(category, Some(Word)),
						};

						let append_space = matches!(category, Some(Word | Punctuation | OtherText));

						let token = match category {
							Some(ref category) => match category {
								Word => dict.encode_sitelen(&content).unwrap_or(content),
								Punctuation => dict.encode_sitelen(&content).unwrap(),
								OtherText => content,
								Hidden => "".into(),
								LineBreak => unreachable!(),
							},
							None => content, // idea: mark as error
						};

						if prepend_space {
							fmt_line += " ";
						}

						fmt_line += &token;

						if append_space {
							fmt_line += " ";
						}
					}

					fmt_line
				})
				.collect::<Vec<_>>()
				.join("\n")
		} else {
			text.to_owned()
		};

		style.apply_to(output).to_string()
	}

	fn format_log(&self, log: &CommandLog) -> String {
		let white = Style::new().black().on_white().on_bright();
		let red = Style::new().red();

		let response = match &log.response {
			Ok(msg) => msg,
			Err(msg) => msg,
		};

		let error_indicator = if log.response.is_err() {
			let text = "ilo ni li pakala tan ni:\n";
			let fmt = self.format(text, &red);
			fmt + "\n"
		} else {
			"".into()
		};

		let command = self.format(
			&format!("toki nanpa {} : {}", self.history.len(), log.command),
			&white,
		);
		let response = self.format(response, &Style::new());
		format!("{command}\n{error_indicator}{response}")
	}
}
