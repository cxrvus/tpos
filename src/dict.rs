use std::collections::HashMap;

use crate::input::key8::Key8;

#[derive(Debug)]
pub struct Dict {
	entries_key8: HashMap<Vec<Key8>, Word>,
	entries_kb: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct Word(&'static str, &'static str);

impl Word {
	pub fn latin(&self) -> &str {
		self.0
	}
	pub fn sitelen(&self) -> &str {
		self.1
	}
}

impl Default for Dict {
	fn default() -> Self {
		let mut dict = Self {
			entries_key8: HashMap::new(),
			entries_kb: HashMap::new(),
		};

		let standard_words = WORDS
			.iter()
			.filter(|w| !"0123456790".contains(w.latin().chars().last().unwrap()));

		for word in standard_words {
			dict.insert_word_key8(word.latin(), word.clone());
		}

		for (code, word) in ALT_WORDS {
			dict.insert_word_key8(code, word.clone());
		}

		for word in WORDS {
			dict.entries_kb
				.insert(word.latin().to_owned(), word.sitelen().to_owned());
		}

		dict
	}
}

impl Dict {
	pub fn decode_key8(&self, keys: &[Key8]) -> Option<&Word> {
		self.entries_key8.get(keys)
	}

	fn insert_word_key8(&mut self, code: &str, word: Word) {
		let keys = code
			.chars()
			.map(|ch| {
				KEYS.iter()
					.position(|chars| chars.contains(ch))
					.map(|x| Key8::from(x as u8))
					.unwrap_or_else(|| panic!("invalid character found in word code: '{}'", code))
			})
			.collect::<Vec<_>>();

		if let Some(word) = self.entries_key8.insert(keys, word) {
			panic!("duplicate dictionary entry for word: '{}'", word.latin());
		}
	}
}

const KEYS: [&str; 6] = ["ap", "ens", "ijm", "okt", "uw", "l"];

// todo: implement conflict words using alternative codes

// CONFLICT_WORDS:

const ALT_WORDS: [(&str, Word); 7] = [
	// conflict words:
	("kul", Word("ku", "\u{F1988}")), // conflict with 'tu'
	("tol", Word("to", "\u{F19B5}")), // conflict with 'ko'
	("nl", Word("n", "\u{F1986}")),   // conflict with 'e'
	// alternative forms:
	("nil", Word("ni1", "\u{F1989}")),
	("nill", Word("ni2", "\u{F198A}")),
	("nilll", Word("ni3", "\u{F198B}")),
	("sewil", Word("sewi1", "\u{F198C}")),
];

const WORDS: [Word; 163] = [
	Word("a", "\u{F1900}"),
	Word("akesi", "\u{F1901}"),
	Word("ala", "\u{F1902}"),
	Word("alasa", "\u{F1903}"),
	Word("ale", "\u{F1904}"),
	Word("anpa", "\u{F1905}"),
	Word("ante", "\u{F1906}"),
	Word("anu", "\u{F1907}"),
	Word("awen", "\u{F1908}"),
	Word("e", "\u{F1909}"),
	Word("en", "\u{F190A}"),
	Word("esun", "\u{F190B}"),
	Word("ijo", "\u{F190C}"),
	Word("ike", "\u{F190D}"),
	Word("ilo", "\u{F190E}"),
	Word("insa", "\u{F190F}"),
	Word("jaki", "\u{F1910}"),
	Word("jan", "\u{F1911}"),
	Word("jelo", "\u{F1912}"),
	Word("jo", "\u{F1913}"),
	Word("kala", "\u{F1914}"),
	Word("kalama", "\u{F1915}"),
	Word("kama", "\u{F1916}"),
	Word("kasi", "\u{F1917}"),
	Word("ken", "\u{F1918}"),
	Word("kepeken", "\u{F1919}"),
	Word("kili", "\u{F191A}"),
	Word("kiwen", "\u{F191B}"),
	Word("ko", "\u{F191C}"),
	Word("kon", "\u{F191D}"),
	Word("kule", "\u{F191E}"),
	Word("kulupu", "\u{F191F}"),
	Word("kute", "\u{F1920}"),
	Word("la", "\u{F1921}"),
	Word("lape", "\u{F1922}"),
	Word("laso", "\u{F1923}"),
	Word("lawa", "\u{F1924}"),
	Word("len", "\u{F1925}"),
	Word("lete", "\u{F1926}"),
	Word("li", "\u{F1927}"),
	Word("lili", "\u{F1928}"),
	Word("linja", "\u{F1929}"),
	Word("lipu", "\u{F192A}"),
	Word("loje", "\u{F192B}"),
	Word("lon", "\u{F192C}"),
	Word("luka", "\u{F192D}"),
	Word("lukin", "\u{F192E}"),
	Word("lupa", "\u{F192F}"),
	Word("ma", "\u{F1930}"),
	Word("mama", "\u{F1931}"),
	Word("mani", "\u{F1932}"),
	Word("meli", "\u{F1933}"),
	Word("mi", "\u{F1934}"),
	Word("mije", "\u{F1935}"),
	Word("moku", "\u{F1936}"),
	Word("moli", "\u{F1937}"),
	Word("monsi", "\u{F1938}"),
	Word("mu", "\u{F1939}"),
	Word("mun", "\u{F193A}"),
	Word("musi", "\u{F193B}"),
	Word("mute", "\u{F193C}"),
	Word("nanpa", "\u{F193D}"),
	Word("nasa", "\u{F193E}"),
	Word("nasin", "\u{F193F}"),
	Word("nena", "\u{F1940}"),
	Word("ni", "\u{F1941}"),
	Word("nimi", "\u{F1942}"),
	Word("noka", "\u{F1943}"),
	Word("o", "\u{F1944}"),
	Word("olin", "\u{F1945}"),
	Word("ona", "\u{F1946}"),
	Word("open", "\u{F1947}"),
	Word("pakala", "\u{F1948}"),
	Word("pali", "\u{F1949}"),
	Word("palisa", "\u{F194A}"),
	Word("pan", "\u{F194B}"),
	Word("pana", "\u{F194C}"),
	Word("pi", "\u{F194D}"),
	Word("pilin", "\u{F194E}"),
	Word("pimeja", "\u{F194F}"),
	Word("pini", "\u{F1950}"),
	Word("pipi", "\u{F1951}"),
	Word("poka", "\u{F1952}"),
	Word("poki", "\u{F1953}"),
	Word("pona", "\u{F1954}"),
	Word("pu", "\u{F1955}"),
	Word("sama", "\u{F1956}"),
	Word("seli", "\u{F1957}"),
	Word("selo", "\u{F1958}"),
	Word("seme", "\u{F1959}"),
	Word("sewi", "\u{F195A}"),
	Word("sijelo", "\u{F195B}"),
	Word("sike", "\u{F195C}"),
	Word("sin", "\u{F195D}"),
	Word("sina", "\u{F195E}"),
	Word("sinpin", "\u{F195F}"),
	Word("sitelen", "\u{F1960}"),
	Word("sona", "\u{F1961}"),
	Word("soweli", "\u{F1962}"),
	Word("suli", "\u{F1963}"),
	Word("suno", "\u{F1964}"),
	Word("supa", "\u{F1965}"),
	Word("suwi", "\u{F1966}"),
	Word("tan", "\u{F1967}"),
	Word("taso", "\u{F1968}"),
	Word("tawa", "\u{F1969}"),
	Word("telo", "\u{F196A}"),
	Word("tenpo", "\u{F196B}"),
	Word("toki", "\u{F196C}"),
	Word("tomo", "\u{F196D}"),
	Word("tu", "\u{F196E}"),
	Word("unpa", "\u{F196F}"),
	Word("uta", "\u{F1970}"),
	Word("utala", "\u{F1971}"),
	Word("walo", "\u{F1972}"),
	Word("wan", "\u{F1973}"),
	Word("waso", "\u{F1974}"),
	Word("wawa", "\u{F1975}"),
	Word("weka", "\u{F1976}"),
	Word("wile", "\u{F1977}"),
	Word("namako", "\u{F1978}"),
	Word("kin", "\u{F1979}"),
	Word("oko", "\u{F197A}"),
	Word("kipisi", "\u{F197B}"),
	Word("leko", "\u{F197C}"),
	Word("monsuta", "\u{F197D}"),
	Word("tonsi", "\u{F197E}"),
	Word("jasima", "\u{F197F}"),
	Word("kijetesantakalu", "\u{F1980}"),
	Word("soko", "\u{F1981}"),
	Word("meso", "\u{F1982}"),
	Word("epiku", "\u{F1983}"),
	Word("kokosila", "\u{F1984}"),
	Word("lanpan", "\u{F1985}"),
	Word("misikeke", "\u{F1987}"),
	Word("pake", "\u{F19A0}"),
	Word("apeja", "\u{F19A1}"),
	Word("majuna", "\u{F19A2}"),
	Word("powe", "\u{F19A3}"),
	Word("linluwi", "\u{F19A4}"),
	Word("kiki", "\u{F19A5}"),
	Word("su", "\u{F19A6}"),
	Word("isipin", "\u{F19A7}"),
	Word("kamalawala", "\u{F19A8}"),
	Word("kapesi", "\u{F19A9}"),
	Word("melome", "\u{F19AA}"),
	Word("mijomi", "\u{F19AB}"),
	Word("misa", "\u{F19AC}"),
	Word("nimisin", "\u{F19AD}"),
	Word("nja", "\u{F19AE}"),
	Word("omekapo", "\u{F19B0}"),
	Word("puwa", "\u{F19B1}"),
	Word("san", "\u{F19B2}"),
	Word("taki", "\u{F19B3}"),
	Word("te", "\u{F19B4}"),
	Word("unu", "\u{F19B6}"),
	Word("usawi", "\u{F19B7}"),
	Word("wa", "\u{F19B8}"),
	// alternate spellings:
	Word("ali", "\u{F1904}"),
	// alternate forms:
	Word("ni1", "\u{F1989}"),
	Word("ni2", "\u{F198A}"),
	Word("ni3", "\u{F198B}"),
	Word("sewi1", "\u{F198C}"),
];
