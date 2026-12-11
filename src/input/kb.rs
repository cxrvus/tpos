use crate::{dict::Dict, input::Input};

#[derive(Debug, Default)]
pub struct KbContext {
	key_buffer: String,
}

impl Input for KbContext {
	fn input(&mut self, dict: &Dict, input_preview: &mut String, key: char) -> String {
		// fixme: alternate forms that end in numbers
		if key.is_ascii_lowercase() {
			self.key_buffer.push(key);
			input_preview.push(key);
			"".into()
		} else {
			let word = self.key_buffer.clone();
			self.key_buffer.clear();
			input_preview.clear();
			let mut input = String::new();

			if !word.is_empty() && dict.is_word(&word) {
				input += &word;
			}
			if key != ' ' {
				input += &key.to_string();
			}

			input
		}
	}
}
