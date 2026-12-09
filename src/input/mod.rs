use anyhow::Result;

use crate::{
	dict::Dict,
	input::{kb::KBContext, key8::Key8Context},
};

pub mod kb;
pub mod key8;

#[derive(Debug)]
pub enum InputContext {
	Key8(Key8Context),
	KB(KBContext),
}

impl Default for InputContext {
	fn default() -> Self {
		Self::KB(Default::default())
	}
}

pub trait Input<K> {
	fn input(&mut self, dict: &Dict, input_preview: &mut String, key: K) -> Result<Option<String>>;
}

// TODO: impl InputContext
