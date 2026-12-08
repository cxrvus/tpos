use std::ops::Deref;

#[rustfmt::skip]
pub enum InputMode {
	TP, SYM, NUM, ABC, ABC_U,
}

#[rustfmt::skip]
#[derive(PartialEq, Eq, Hash)]
pub struct Key8(u8);

impl Deref for Key8 {
	type Target = u8;

	fn deref(&self) -> &Self::Target {
		&self.0
	}
}

impl From<u8> for Key8 {
	fn from(value: u8) -> Self {
		match value {
			0..=7 => Self(value),
			_ => panic!("Key8 value must be between 0 and 7"),
		}
	}
}

// todo: add as_str

struct InputContext {
	mode: InputMode,
	buffer_keys: Vec<Key8>,
	buffer_text: String,
	text: String,
}
