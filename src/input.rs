use crate::dict::Dict;
use anyhow::{Result, anyhow};

#[derive(Debug, Default, PartialEq, Eq)]
#[rustfmt::skip]
pub enum InputMode {
	#[default]
	Tp,
	Sym, Num, Abc, AbcU,
}

impl InputMode {
	fn next(&self) -> Self {
		match self {
			InputMode::Tp => InputMode::Sym,
			InputMode::Sym => InputMode::Num,
			InputMode::Num => InputMode::Abc,
			InputMode::Abc => InputMode::AbcU,
			InputMode::AbcU => Default::default(),
		}
	}
}

#[rustfmt::skip]
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Key8(u8);

impl From<u8> for Key8 {
	fn from(value: u8) -> Self {
		match value {
			0..=7 => Self(value),
			_ => panic!("Key8 value must be between 0 and 7"),
		}
	}
}

impl Key8 {
	#[inline]
	pub fn value(&self) -> u8 {
		self.0
	}

	#[inline]
	pub fn is_space(&self) -> bool {
		self.0 == 7
	}

	#[inline]
	pub fn is_switch(&self) -> bool {
		self.0 == 0
	}

	#[inline]
	pub fn is_char(&self) -> bool {
		!self.is_space() && !self.is_switch()
	}
}

// todo: add as_str

#[derive(Debug, Default)]
pub struct InputContext {
	mode: InputMode,
	mode_cycling: bool,
	display_buffer: String,
	key_buffer: Vec<Key8>,
	dict: Dict,
}

impl InputContext {
	pub fn input(mut self, last_char: char, key: Key8) -> Result<Option<String>> {
		if key.is_switch() {
			if self.mode_cycling || self.mode == Default::default() {
				self.mode = self.mode.next();
				self.mode_cycling = true;
			} else {
				self.mode = Default::default();
			}

			return Ok(None);
		} else {
			self.mode_cycling = false;
		}

		match self.mode {
			InputMode::Tp => {
				if key.is_char() {
					self.key_buffer.push(key);
					self.display_buffer.push('*');
				} else if key.is_space() {
					let mut word = self
						.dict
						.decode_keys(&self.key_buffer)
						.ok_or_else(|| anyhow!("nimi ala"))?
						.latin()
						.to_owned();

					if !"_-([ \n".contains(last_char) {
						word = format!(" {word}");
					}

					self.clear_buffers();
					return Ok(Some(word));
				}
			}

			InputMode::Sym => todo!(),
			InputMode::Num => todo!(),
			InputMode::Abc => todo!(),
			InputMode::AbcU => todo!(),
		}

		Ok(None)
	}

	fn clear_buffers(&mut self) {
		self.display_buffer.clear();
		self.key_buffer.clear();
	}
}
