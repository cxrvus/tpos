use std::fmt::{Display, Formatter, Write};

use crate::{dict::Dict, input::Input};

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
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

const MODES: [Key8Mode; 4] = [Key8Mode::Tp, Key8Mode::Sym, Key8Mode::Num, Key8Mode::Abc];

impl Display for Key8Mode {
	fn fmt(&self, fmt: &mut Formatter<'_>) -> std::fmt::Result {
		fmt.write_str(match self {
			Key8Mode::Tp => "pona",
			Key8Mode::Sym => "namako",
			Key8Mode::Num => "nanpa",
			Key8Mode::Abc => "suli",
		})
	}
}

#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Key8(u8);

impl From<u8> for Key8 {
	fn from(value: u8) -> Self {
		match value {
			0..=7 => Self(value),
			_ => panic!("Key8 value must be between 0 and 7"),
		}
	}
}

impl From<char> for Key8 {
	fn from(ch: char) -> Self {
		if let Ok(index) = ch.to_string().parse::<u8>() {
			Key8::from(index)
		} else {
			panic!("Key8 char must be a number");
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

fn select(values: Vec<String>, index: usize) -> String {
	values
		.iter()
		.enumerate()
		.map(|(i, x)| {
			let prefix = if i == index { "ni" } else { "" };
			format!("{prefix} {x}")
		})
		.collect()
}

impl Input for Key8Context {
	fn input(&mut self, dict: &Dict, input_preview: &mut String, key: char) -> String {
		let key = Key8::from(key);

		if key.is_switch() {
			if self.mode_cycling {
				self.mode = self.mode.next();
			} else {
				self.mode = Default::default();
				self.mode_cycling = true;
			}

			let mode_names = MODES.iter().map(|x| x.to_string()).collect();
			let mode_index = MODES.iter().position(|&x| x == self.mode).unwrap();
			*input_preview = select(mode_names, mode_index);

			return "".into();
		} else {
			self.mode_cycling = false;
		}

		match self.mode {
			Key8Mode::Tp => {
				if key.is_char() {
					self.key_buffer.push(key);
					input_preview.push('*');
				} else if key.is_space() {
					let keys = self.key_buffer.clone();

					*input_preview = format!("nasin {}", self.mode);
					self.key_buffer.clear();

					if let Some(word) = dict.decode_key8(&keys) {
						return word;
					}
				}
			}

			Key8Mode::Sym => todo!(),
			Key8Mode::Num => todo!(),
			Key8Mode::Abc => todo!(),
		}

		"".into()
	}
}
