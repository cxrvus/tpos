use std::collections::HashMap;

use crate::input::key8::Key8;

#[derive(Debug)]
pub struct Dict {
	entries_key8: HashMap<Vec<Key8>, Word>,
	entries_kb: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct Word(String, String);

impl Word {
	pub fn new(latin: &str, sitelen: &str) -> Self {
		Self(latin.to_owned(), sitelen.to_owned())
	}
	pub fn latin(&self) -> &str {
		&self.0
	}
	pub fn sitelen(&self) -> &str {
		&self.1
	}
}

impl Default for Dict {
	fn default() -> Self {
		let mut dict = Self {
			entries_key8: HashMap::new(),
			entries_kb: HashMap::new(),
		};

		let words = words();
		let alt_words = alt_words();

		let standard_words = words
			.iter()
			.filter(|w| !"0123456790".contains(w.latin().chars().last().unwrap()));

		for word in standard_words {
			dict.insert_word_key8(word.latin(), word.clone());
		}

		for (code, word) in alt_words {
			dict.insert_word_key8(code, word.clone());
		}

		for word in words {
			dict.entries_kb
				.insert(word.latin().to_owned(), word.sitelen().to_owned());
		}

		dict
	}
}

impl Dict {
	pub fn get_word(&self, latin: &str) -> Option<Word> {
		self.entries_kb
			.get(latin)
			.map(|sitelen| Word::new(latin, sitelen))
	}

	pub fn get_word_key8(&self, keys: &[Key8]) -> Option<&Word> {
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

fn alt_words() -> Vec<(&'static str, Word)> {
	vec![
		// conflict words:
		("kul", Word::new("ku", "\u{F1988}")), // conflict with 'tu'
		("tol", Word::new("to", "\u{F19B5}")), // conflict with 'ko'
		("nl", Word::new("n", "\u{F1986}")),   // conflict with 'e'
		// alternative forms:
		("nil", Word::new("ni1", "\u{F1989}")),
		("nill", Word::new("ni2", "\u{F198A}")),
		("nilll", Word::new("ni3", "\u{F198B}")),
		("sewil", Word::new("sewi1", "\u{F198C}")),
	]
}

// const WORDS: [Word; 163] = [
fn words() -> Vec<Word> {
	vec![
		Word::new("a", "\u{F1900}"),
		Word::new("akesi", "\u{F1901}"),
		Word::new("ala", "\u{F1902}"),
		Word::new("alasa", "\u{F1903}"),
		Word::new("ale", "\u{F1904}"),
		Word::new("anpa", "\u{F1905}"),
		Word::new("ante", "\u{F1906}"),
		Word::new("anu", "\u{F1907}"),
		Word::new("awen", "\u{F1908}"),
		Word::new("e", "\u{F1909}"),
		Word::new("en", "\u{F190A}"),
		Word::new("esun", "\u{F190B}"),
		Word::new("ijo", "\u{F190C}"),
		Word::new("ike", "\u{F190D}"),
		Word::new("ilo", "\u{F190E}"),
		Word::new("insa", "\u{F190F}"),
		Word::new("jaki", "\u{F1910}"),
		Word::new("jan", "\u{F1911}"),
		Word::new("jelo", "\u{F1912}"),
		Word::new("jo", "\u{F1913}"),
		Word::new("kala", "\u{F1914}"),
		Word::new("kalama", "\u{F1915}"),
		Word::new("kama", "\u{F1916}"),
		Word::new("kasi", "\u{F1917}"),
		Word::new("ken", "\u{F1918}"),
		Word::new("kepeken", "\u{F1919}"),
		Word::new("kili", "\u{F191A}"),
		Word::new("kiwen", "\u{F191B}"),
		Word::new("ko", "\u{F191C}"),
		Word::new("kon", "\u{F191D}"),
		Word::new("kule", "\u{F191E}"),
		Word::new("kulupu", "\u{F191F}"),
		Word::new("kute", "\u{F1920}"),
		Word::new("la", "\u{F1921}"),
		Word::new("lape", "\u{F1922}"),
		Word::new("laso", "\u{F1923}"),
		Word::new("lawa", "\u{F1924}"),
		Word::new("len", "\u{F1925}"),
		Word::new("lete", "\u{F1926}"),
		Word::new("li", "\u{F1927}"),
		Word::new("lili", "\u{F1928}"),
		Word::new("linja", "\u{F1929}"),
		Word::new("lipu", "\u{F192A}"),
		Word::new("loje", "\u{F192B}"),
		Word::new("lon", "\u{F192C}"),
		Word::new("luka", "\u{F192D}"),
		Word::new("lukin", "\u{F192E}"),
		Word::new("lupa", "\u{F192F}"),
		Word::new("ma", "\u{F1930}"),
		Word::new("mama", "\u{F1931}"),
		Word::new("mani", "\u{F1932}"),
		Word::new("meli", "\u{F1933}"),
		Word::new("mi", "\u{F1934}"),
		Word::new("mije", "\u{F1935}"),
		Word::new("moku", "\u{F1936}"),
		Word::new("moli", "\u{F1937}"),
		Word::new("monsi", "\u{F1938}"),
		Word::new("mu", "\u{F1939}"),
		Word::new("mun", "\u{F193A}"),
		Word::new("musi", "\u{F193B}"),
		Word::new("mute", "\u{F193C}"),
		Word::new("nanpa", "\u{F193D}"),
		Word::new("nasa", "\u{F193E}"),
		Word::new("nasin", "\u{F193F}"),
		Word::new("nena", "\u{F1940}"),
		Word::new("ni", "\u{F1941}"),
		Word::new("nimi", "\u{F1942}"),
		Word::new("noka", "\u{F1943}"),
		Word::new("o", "\u{F1944}"),
		Word::new("olin", "\u{F1945}"),
		Word::new("ona", "\u{F1946}"),
		Word::new("open", "\u{F1947}"),
		Word::new("pakala", "\u{F1948}"),
		Word::new("pali", "\u{F1949}"),
		Word::new("palisa", "\u{F194A}"),
		Word::new("pan", "\u{F194B}"),
		Word::new("pana", "\u{F194C}"),
		Word::new("pi", "\u{F194D}"),
		Word::new("pilin", "\u{F194E}"),
		Word::new("pimeja", "\u{F194F}"),
		Word::new("pini", "\u{F1950}"),
		Word::new("pipi", "\u{F1951}"),
		Word::new("poka", "\u{F1952}"),
		Word::new("poki", "\u{F1953}"),
		Word::new("pona", "\u{F1954}"),
		Word::new("pu", "\u{F1955}"),
		Word::new("sama", "\u{F1956}"),
		Word::new("seli", "\u{F1957}"),
		Word::new("selo", "\u{F1958}"),
		Word::new("seme", "\u{F1959}"),
		Word::new("sewi", "\u{F195A}"),
		Word::new("sijelo", "\u{F195B}"),
		Word::new("sike", "\u{F195C}"),
		Word::new("sin", "\u{F195D}"),
		Word::new("sina", "\u{F195E}"),
		Word::new("sinpin", "\u{F195F}"),
		Word::new("sitelen", "\u{F1960}"),
		Word::new("sona", "\u{F1961}"),
		Word::new("soweli", "\u{F1962}"),
		Word::new("suli", "\u{F1963}"),
		Word::new("suno", "\u{F1964}"),
		Word::new("supa", "\u{F1965}"),
		Word::new("suwi", "\u{F1966}"),
		Word::new("tan", "\u{F1967}"),
		Word::new("taso", "\u{F1968}"),
		Word::new("tawa", "\u{F1969}"),
		Word::new("telo", "\u{F196A}"),
		Word::new("tenpo", "\u{F196B}"),
		Word::new("toki", "\u{F196C}"),
		Word::new("tomo", "\u{F196D}"),
		Word::new("tu", "\u{F196E}"),
		Word::new("unpa", "\u{F196F}"),
		Word::new("uta", "\u{F1970}"),
		Word::new("utala", "\u{F1971}"),
		Word::new("walo", "\u{F1972}"),
		Word::new("wan", "\u{F1973}"),
		Word::new("waso", "\u{F1974}"),
		Word::new("wawa", "\u{F1975}"),
		Word::new("weka", "\u{F1976}"),
		Word::new("wile", "\u{F1977}"),
		Word::new("namako", "\u{F1978}"),
		Word::new("kin", "\u{F1979}"),
		Word::new("oko", "\u{F197A}"),
		Word::new("kipisi", "\u{F197B}"),
		Word::new("leko", "\u{F197C}"),
		Word::new("monsuta", "\u{F197D}"),
		Word::new("tonsi", "\u{F197E}"),
		Word::new("jasima", "\u{F197F}"),
		Word::new("kijetesantakalu", "\u{F1980}"),
		Word::new("soko", "\u{F1981}"),
		Word::new("meso", "\u{F1982}"),
		Word::new("epiku", "\u{F1983}"),
		Word::new("kokosila", "\u{F1984}"),
		Word::new("lanpan", "\u{F1985}"),
		Word::new("misikeke", "\u{F1987}"),
		Word::new("pake", "\u{F19A0}"),
		Word::new("apeja", "\u{F19A1}"),
		Word::new("majuna", "\u{F19A2}"),
		Word::new("powe", "\u{F19A3}"),
		Word::new("linluwi", "\u{F19A4}"),
		Word::new("kiki", "\u{F19A5}"),
		Word::new("su", "\u{F19A6}"),
		Word::new("isipin", "\u{F19A7}"),
		Word::new("kamalawala", "\u{F19A8}"),
		Word::new("kapesi", "\u{F19A9}"),
		Word::new("melome", "\u{F19AA}"),
		Word::new("mijomi", "\u{F19AB}"),
		Word::new("misa", "\u{F19AC}"),
		Word::new("nimisin", "\u{F19AD}"),
		Word::new("nja", "\u{F19AE}"),
		Word::new("omekapo", "\u{F19B0}"),
		Word::new("puwa", "\u{F19B1}"),
		Word::new("san", "\u{F19B2}"),
		Word::new("taki", "\u{F19B3}"),
		Word::new("te", "\u{F19B4}"),
		Word::new("unu", "\u{F19B6}"),
		Word::new("usawi", "\u{F19B7}"),
		Word::new("wa", "\u{F19B8}"),
		// alternate spellings:
		Word::new("ali", "\u{F1904}"),
		// alternate forms:
		Word::new("ni1", "\u{F1989}"),
		Word::new("ni2", "\u{F198A}"),
		Word::new("ni3", "\u{F198B}"),
		Word::new("sewi1", "\u{F198C}"),
	]
}
