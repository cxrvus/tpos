use crate::{dict::Dict, input::Input};
use anyhow::{Result, anyhow};

#[derive(Debug, Default, PartialEq, Eq)]
#[rustfmt::skip]
pub enum Key8Mode {
	#[default]
	Tp,
	Sym, Num, Abc
}

impl Key8Mode {
	fn next(&self) -> Self {
		match self {
			Key8Mode::Tp => Key8Mode::Sym,
			Key8Mode::Sym => Key8Mode::Num,
			Key8Mode::Num => Key8Mode::Abc,
			Key8Mode::Abc => Default::default(),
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
pub struct Key8Context {
	mode: Key8Mode,
	mode_cycling: bool,
	key_buffer: Vec<Key8>,
}

impl Input<Key8> for Key8Context {
	fn input(
		&mut self,
		dict: &Dict,
		input_preview: &mut String,
		key: Key8,
	) -> Result<Option<String>> {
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
			Key8Mode::Tp => {
				if key.is_char() {
					self.key_buffer.push(key);
					input_preview.push('*');
				} else if key.is_space() {
					let word = dict
						.get_word_key8(&self.key_buffer)
						.ok_or_else(|| anyhow!("nimi ala"))?
						.latin()
						.to_owned();

					input_preview.clear();
					self.key_buffer.clear();

					return Ok(Some(word));
				}
			}

			Key8Mode::Sym => todo!(),
			Key8Mode::Num => todo!(),
			Key8Mode::Abc => todo!(),
		}

		Ok(None)
	}
}
