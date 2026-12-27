use crate::shell::Shell;

const MODES: [&str; 2] = ["sitelen", "nanpa"];

fn select(values: Vec<String>, index: usize) -> String {
	values
		.iter()
		.enumerate()
		.map(|(i, x)| {
			let prefix = if i == index { "ni" } else { "" };
			format!("{prefix} {x}")
		})
		.collect()
}

fn num_key_to_letter(value: char) -> Option<char> {
	Some(match value {
		'4' => 'a',
		'5' => 'e',
		'6' => 'i',
		'1' => 'o',
		'2' => 'u',
		'3' => 'l',
		_ => return None,
	})
}

impl Shell {
	pub fn input(&mut self, ch: char) {
		if ch == '*' {
			if self.input_mode_cycling {
				self.input_mode += 1;
				self.input_mode %= MODES.len() as u8;
			} else {
				self.input_mode = 0;
			}

			self.input_buffer.clear();
			self.input_preview = format!("nasin {}", MODES[self.input_mode as usize]);

			self.input_mode_cycling = true;

			return;
		} else {
			self.input_mode_cycling = false;
			self.input_preview.clear();
		}

		match self.input_mode {
			// TXT
			0 => match ch {
				// TP letter
				'1'..='6' => {
					let letter = num_key_to_letter(ch).unwrap();
					self.input_buffer.push(letter);

					self.input_preview =
						if let Some(word) = self.dict.decode_key6(&self.input_buffer) {
							word
						} else {
							self.input_buffer.clone()
						}
				}

				'7'..='9' => {
					// todo: CW
				}

				// space
				'0' => {
					if self.input_buffer.is_empty() {
						let last_char = self.input.chars().last().unwrap_or_default();

						if matches!(last_char, ' ' | '|') {
							self.input += "|";
						}
					} else {
						if let Some(word) = self.dict.decode_key6(&self.input_buffer) {
							self.input += &word;
							self.input += " ";

							self.input_buffer.clear();
							self.input_preview.clear();
						}
					}
				}

				// punctuation
				'/' => {
					self.input = self.input.trim_end_matches(' ').to_owned();
					self.input += ", ";
				}
				'-' => {
					self.input = self.input.trim_end_matches(' ').to_owned();
					self.input += "] ";
				}
				'.' => {
					self.input = self.input.trim_end_matches(' ').to_owned();

					if self.input.ends_with(":") {
						self.input.pop();
						self.input += "... ";
					} else if self.input.ends_with(".") && !self.input.ends_with("...") {
						self.input += ": ";
					} else {
						self.input += ". ";
					}
				}
				'+' => {
					self.input = self.input.trim_end_matches(' ').to_owned();
					self.input += " [";
				}

				_ => {}
			},

			// NUM
			1 => match ch {
				'0'..='9' => self.input.push(ch),
				// todo: handle NUM punctuation: /=\s, +=+, -=-, .=.
				_ => {}
			},

			_ => unreachable!(),
		}
	}
}
