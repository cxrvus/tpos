use crate::{
	dict::Dict,
	input::{kb::KbContext, key8::Key8Context},
	shell::TpString,
};

pub mod kb;
pub mod key8;

#[derive(Debug, Default, Clone)]
pub struct Span {
	content: String,
	tp: bool,
	// todo: add style property
}

impl Span {
	pub fn tp(content: &str) -> Self {
		Self {
			content: content.to_owned(),
			tp: true,
		}
	}
	pub fn no_tp(content: &str) -> Self {
		Self {
			content: content.to_owned(),
			tp: false,
		}
	}
	pub fn linebreak() -> Self {
		Self::no_tp("\n")
	}
	pub fn content(&self) -> String {
		self.content.clone()
	}
	pub fn is_tp(&self) -> bool {
		self.tp
	}
}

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
	fn input(&mut self, dict: &Dict, input_preview: &mut String, key: char) -> TpString;
}

impl Input for InputContext {
	fn input(&mut self, dict: &Dict, input_preview: &mut String, key: char) -> TpString {
		match self {
			InputContext::Key8(key8_context) => key8_context.input(dict, input_preview, key),
			InputContext::KB(kb_context) => kb_context.input(dict, input_preview, key),
		}
	}
}
