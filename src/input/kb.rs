use crate::{
	dict::Dict,
	input::{Input, Span},
	shell::TpString,
};

#[derive(Debug, Default)]
pub struct KbContext {
	key_buffer: String,
}

impl Input for KbContext {
	fn input(&mut self, dict: &Dict, input_preview: &mut String, key: char) -> TpString {
		// fixme: alternate forms that end in numbers
		if key.is_ascii_lowercase() {
			self.key_buffer.push(key);
			input_preview.push(key);
			TpString::default()
		} else {
			let word = self.key_buffer.clone();
			self.key_buffer.clear();
			input_preview.clear();
			let mut spans = vec![];

			if !word.is_empty() && dict.is_word(&word) {
				spans.push(Span::tp(&word));
			}
			if key != ' ' {
				spans.push(Span::no_tp(&key.to_string()));
			}

			TpString::from_spans(spans)
		}
	}
}
