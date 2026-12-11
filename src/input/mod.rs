use crate::{
	dict::Dict,
	input::{kb::KbContext, key8::Key8Context},
};

pub mod kb;
pub mod key8;

#[derive(Debug)]
pub enum InputContext {
	Key8(Key8Context),
	KB(KbContext),
}

impl Default for InputContext {
	fn default() -> Self {
		Self::KB(Default::default())
	}
}

pub trait Input {
	fn input(&mut self, dict: &Dict, input_preview: &mut String, key: char) -> String;
}

impl Input for InputContext {
	fn input(&mut self, dict: &Dict, input_preview: &mut String, key: char) -> String {
		match self {
			InputContext::Key8(key8_context) => key8_context.input(dict, input_preview, key),
			InputContext::KB(kb_context) => kb_context.input(dict, input_preview, key),
		}
	}
}
