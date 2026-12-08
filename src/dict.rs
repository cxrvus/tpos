use std::collections::HashMap;

use crate::input::Key8;

pub struct Dict {
	entries: HashMap<Vec<Key8>, String>,
}

impl Default for Dict {
	fn default() -> Self {
		let mut entries = HashMap::new();

		for word in ALL_WORDS {
			let keys = word
				.chars()
				.map(|ch| {
					KEYS.iter()
						.position(|chars| chars.contains(ch))
						.map(|x| Key8::from(x as u8))
						.unwrap_or_else(|| panic!("invalid character found in word: {word}"))
				})
				.collect::<Vec<_>>();

			entries.insert(keys, word.to_owned());
		}

		Self { entries }
	}
}

impl Dict {
	pub fn translate(self, keys: Vec<Key8>, last_char: &char) -> Option<String> {
		self.entries.get(&keys).cloned().map(|word| {
			if !"_-([ ".contains(*last_char) {
				word
			} else {
				format!(" {word}")
			}
		})
	}
}

const KEYS: [&str; 6] = ["ap", "ens", "ijm", "okt", "uw", "l"];

// todo: implement conflict words using alternative codes
const ALL_WORDS: [&str; 172] = [
	"a",
	"akesi",
	"ala",
	"alasa",
	"ale",
	"ali",
	"anpa",
	"ante",
	"anu",
	"apeja",
	"awen",
	"e",
	"en",
	"epiku",
	"esun",
	"ijo",
	"ike",
	"ilo",
	"insa",
	"isipin",
	"jaki",
	"jami",
	"jan",
	"jasima",
	"jelo",
	"jo",
	"kala",
	"kalama",
	"kama",
	"kamalawala",
	"kapesi",
	"kasi",
	"ken",
	"kepeken",
	"kijetesantakalu",
	"kiki",
	"kili",
	"kin",
	"kipisi",
	"kiwen",
	"ko",
	"kokosila",
	"kon",
	"konwe",
	// "ku",
	"kule",
	"kulijo",
	"kulupu",
	"kute",
	"la",
	"lanpan",
	"lape",
	"laso",
	"lawa",
	"leko",
	"len",
	"lete",
	"li",
	"lili",
	"linja",
	"linluwi",
	"lipu",
	"loje",
	"lon",
	"luka",
	"lukin",
	"lupa",
	"ma",
	"majuna",
	"mama",
	"mani",
	"meli",
	"melome",
	"meso",
	"mi",
	"mije",
	"mijomi",
	"misa",
	"misikeke",
	"moku",
	"moli",
	"monsi",
	"monsuta",
	"mu",
	"mun",
	"musi",
	"mute",
	// "n",
	"namako",
	"nanpa",
	"nasa",
	"nasin",
	"nena",
	"ni",
	"nimi",
	"nimisin",
	"nja",
	"noka",
	"o",
	"ojuta",
	// "oke",
	"oko",
	"olin",
	"omekapo",
	"ona",
	"open",
	"owe",
	"pakala",
	"pake",
	"pali",
	"palisa",
	"pan",
	"pana",
	"penpo",
	"pi",
	"pika",
	"pilin",
	"pimeja",
	"pini",
	"pipi",
	"po",
	"poka",
	"poki",
	"pona",
	"powe",
	"pu",
	"puwa",
	"sama",
	"san",
	"seli",
	"selo",
	"seme",
	"sewi",
	"sijelo",
	"sike",
	"sin",
	"sina",
	"sinpin",
	"sitelen",
	"soko",
	"sona",
	// "soto",
	"soweli",
	"su",
	"suli",
	"suno",
	"supa",
	"sutopatikuna",
	"suwi",
	"taki",
	"tan",
	"taso",
	"tawa",
	"te",
	"teje",
	"telo",
	"tenpo",
	// "to",
	"toki",
	"tomo",
	"tonsi",
	"tu",
	"unpa",
	"unu",
	"usawi",
	"uta",
	"utala",
	"wa",
	"walo",
	"wan",
	"waso",
	"wasoweli",
	"wawa",
	"weka",
	"wekama",
	"wile",
	"wuwojiti",
];
