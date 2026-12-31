use crate::shell::Shell;

pub const MODES: [&str; 2] = ["sitelen", "nanpa"];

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
	pub fn numpad_input(&mut self, ch: char) {
		if ch == '*' {
			if self.input_mode_cycling {
				self.input_mode += 1;
				self.input_mode %= MODES.len() as u8;
			} else {
				self.input_mode = 0;
			}

			self.input_buffer.clear();
			self.input_mode_cycling = true;

			return;
		} else {
			self.input_mode_cycling = false;
		}

		match self.input_mode {
			// TXT
			0 => match ch {
				// TP letter
				'1'..='6' => {
					let letter = num_key_to_letter(ch).unwrap();
					self.input_buffer.push(letter);
				}

				'7'..='9' => {
					// todo: CW
				}

				// space
				'0' => {
					if self.input_buffer.is_empty() {
						self.input.push("|".into());
					} else if let Some(word) = self.dict.decode_key6(&self.input_buffer) {
						self.input.push(word);
						self.input_buffer.clear();
					}
				}

				// punctuation
				'/' => {
					self.input.push(",".into());
				}
				'-' => {
					self.input.push("]".into());
				}
				'.' => {
					let last_token = self.input.last().map(|x| x.as_str());

					if let Some(".") = last_token {
						self.input.pop();
						self.input.push(":".into());
					} else if let Some(":") = last_token {
						self.input.pop();
						self.input.extend([".".into(), ".".into(), ".".into()]);
					} else {
						self.input.push(".".into());
					}
				}
				'+' => {
					self.input.push("[".into());
				}

				_ => {}
			},

			// NUM
			// todo: handle NUM punctuation: /=\s, +=+, -=-, .=.
			1 => {
				if let '0'..='9' = ch {
					self.input.push(ch.into())
				}
			}

			// todo: SYM
			//
			_ => unreachable!(),
		}
	}
}
