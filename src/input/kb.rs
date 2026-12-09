use crate::{
	dict::Dict,
	input::{Input, Span},
};

#[derive(Debug, Default)]
pub struct KbContext {
	key_buffer: String,
}

impl Input for KbContext {
	fn input(&mut self, dict: &Dict, input_preview: &mut String, key: char) -> Option<Span> {
		if key.is_ascii_lowercase() {
			self.key_buffer.push(key);
			input_preview.push(key);

			None
		} else {
			let content = self.key_buffer.clone();

			self.key_buffer = key.to_string().to_owned();
			*input_preview = key.to_string().to_owned();

			if content.is_empty() || content == " " {
				return None;
			};

			let tp = dict.is_word(&content);

			Some(Span { content, tp })
		}
	}
}
