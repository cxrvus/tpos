use std::ops::{Deref, DerefMut};

use anyhow::{Result, bail};

use crate::commands::Command;
use crate::commands::echo::Echo;
use crate::dict::Dict;
use crate::input::{Input, InputContext, Span};

// todo: read config from JSON file
#[derive(Debug, Default)]
pub struct ShellConfig {
	pub output_sitelen: bool,
	pub input_key8: bool,
}

#[derive(Debug, Default)]
pub struct Message {
	command: TpString,
	response: TpString,
}

impl Message {
	fn start_up() -> Self {
		Self {
			command: TpString::from_tp("tomo"),
			response: TpString::from_spans(vec![
				Span::tp("o kama pona tawa ilo sona ni"),
				Span::linebreak(),
				Span::tp("o sitelen e to seme te tawa jo pi pana sona a"),
			]),
		}
	}
}

// todo: extract types to different module
#[derive(Debug, Default, Clone)]
pub struct TpString(Vec<Span>);

impl TpString {
	// todo: implement parsing strings to tp_strings to make these obsolete...
	pub fn from_span(span: Span) -> Self {
		Self(vec![span])
	}
	pub fn from_spans(spans: Vec<Span>) -> Self {
		Self(spans)
	}
	pub fn from_tp(content: &str) -> Self {
		Self::from_span(Span::tp(content))
	}
	pub fn from_no_tp(content: &str) -> Self {
		Self::from_span(Span::no_tp(content))
	}
}

impl Deref for TpString {
	type Target = Vec<Span>;

	fn deref(&self) -> &Self::Target {
		&self.0
	}
}

impl DerefMut for TpString {
	fn deref_mut(&mut self) -> &mut Self::Target {
		&mut self.0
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
	input: TpString,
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

		self.input.extend(submitted_input.0);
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

		let mut spans = vec![
			Span::tp("nanpa"),
			Span::no_tp(&format!("{:02}", self.history.len())),
			Span::tp("la"),
		];

		if let Some(msg) = msg {
			spans.extend(msg.command.0.clone());
			spans.push(Span::linebreak());

			spans.extend(msg.response.0.clone());
			spans.push(Span::linebreak());
		}

		// todo: insert proper input mode indicator
		spans.push(Span::no_tp(">>>>"));
		spans.extend(self.input.0.clone());
		spans.push(Span::linebreak());

		// todo: insert input preview indicator
		// todo: insert global state, like current dir etc
		spans.push(Span::tp("nasin nena"));
		spans.push(Span::no_tp(&self.input_preview));
		spans.push(Span::linebreak());
		spans.push(Span::linebreak());

		self.tp_to_string(&TpString::from_spans(spans))
	}

	pub fn tp_to_string(&self, string: &TpString) -> String {
		string
			.iter()
			.map(|span| {
				if span.is_tp() && self.config.output_sitelen {
					// todo: also split linebreak
					span.content()
						.split(' ')
						.map(|word| {
							self.dict
								.encode_sitelen(word)
								.unwrap_or_else(|| panic!("no sitelen encoding for word '{word}'"))
						})
						.collect::<Vec<_>>()
						.join(" ")
				} else {
					span.content()
				}
			})
			.collect::<Vec<_>>()
			.join(" ")
		// fixme: spacing before punctuation etc
	}
}
