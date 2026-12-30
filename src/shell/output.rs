use console::Style;

use crate::parser::{self, Category, Token};
use crate::shell::input::numpad::MODES;
use crate::shell::{CommandLog, Shell};

impl Shell {
	pub fn output(&self) -> String {
		let gray = Style::new().black().bright();
		let on_gray = Style::new().on_black().on_bright();
		// todo: create style for selected line

		let print = if self.editor.active {
			todo!("implement editor!")
		} else if let Some(log) = self.history.last() {
			self.format_log(log)
		} else {
			self.format_log(&CommandLog::welcome())
		};

		let input = self.input.join(" ");

		let input_end: String = self
			.input_end
			.clone()
			.into_iter()
			.rev()
			.collect::<Vec<_>>()
			.join(" ");

		let input_preview = if let Some(word) = self.dict.decode_key6(&self.input_buffer) {
			word
		} else if self.input_mode_cycling {
			format!("nasin {}", MODES[self.input_mode as usize])
		} else {
			self.input_buffer.clone()
		};

		let input = self.format(&input, &on_gray);
		let input_end = self.format(&input_end, &on_gray);
		let cursor = self.format(&format!("_{}", input_preview), &gray);

		let read = format!("{input}{cursor}{input_end}");
		// todo: insert global state, like current dir etc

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

						let append_space = matches!(category, Some(Word | Punctuation | Other));

						let token = match category {
							Some(ref category) => match category {
								Word => dict.encode_sitelen(&content).unwrap_or(content),
								Punctuation => dict.encode_sitelen(&content).unwrap(),
								Other => content,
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
