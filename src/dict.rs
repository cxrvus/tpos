use std::collections::HashMap;

const KEY_6: &str = "aeioul";
const KEY_DICT: [&str; 6] = ["ap", "ens", "ijm", "okt", "uw", "l"];

#[derive(Debug)]
pub struct Dict {
	entries_key6: HashMap<String, String>,
	entries_sitelen: HashMap<String, String>,
}

impl Default for Dict {
	fn default() -> Self {
		let mut dict = Self {
			entries_key6: HashMap::new(),
			entries_sitelen: HashMap::new(),
		};

		let standard_words = WORDS
			.iter()
			.filter(|w| !"0123456790".contains(w.0.chars().last().unwrap()));

		for (latin, _sitelen) in standard_words {
			dict.insert_word_key6(latin, latin);
		}

		for (code, (latin, _sitelen)) in ALT_WORDS {
			dict.insert_word_key6(code, latin);
		}

		for (latin, sitelen) in PUNCTUATION {
			dict.insert_word_sitelen(latin, sitelen);
		}

		for (latin, sitelen) in WORDS {
			dict.insert_word_sitelen(latin, sitelen);
		}

		for (_code, (latin, sitelen)) in ALT_WORDS {
			dict.insert_word_sitelen(latin, sitelen);
		}

		dict
	}
}

impl Dict {
	pub fn encode_sitelen(&self, latin: &str) -> Option<String> {
		self.entries_sitelen.get(latin).cloned()
	}

	pub fn decode_key6(&self, keys: &String) -> Option<String> {
		self.entries_key6.get(keys).cloned()
	}

	pub fn is_word(&self, word: &str) -> bool {
		self.entries_sitelen.contains_key(word)
	}

	fn insert_word_key6(&mut self, code: &str, latin: &str) {
		let keys = code
			.chars()
			.map(|ch| {
				KEY_DICT
					.iter()
					.find(|chars| chars.contains(ch))
					.and_then(|x| x.chars().next())
					.unwrap_or_else(|| panic!("invalid character found in word code: '{}'", code))
			})
			.collect::<String>();

		if let Some(dupe) = self.entries_key6.insert(keys, latin.into()) {
			panic!("duplicate dictionary entry for word: '{}'", dupe);
		}
	}

	fn insert_word_sitelen(&mut self, latin: &str, sitelen: &str) {
		if let Some(dupe) = self.entries_sitelen.insert(latin.into(), sitelen.into()) {
			panic!("duplicate dictionary entry for word: '{}'", dupe);
		}
	}
}

const ALT_WORDS: [(&str, (&str, &str)); 8] = [
	// conflict words:
	("kul", ("ku", "\u{F1988}")),   // conflict with 'tu'
	("tol", ("to", "\u{F19B5}")),   // conflict with 'ko'
	("nl", ("n", "\u{F1986}")),     // conflict with 'e'
	("okel", ("oke", "\u{F19AF}")), // conflict with 'e'
	// alternative forms:
	("nil", ("ni1", "\u{F1989}")),
	("nill", ("ni2", "\u{F198A}")),
	("nilll", ("ni3", "\u{F198B}")),
	("sewil", ("sewi1", "\u{F198C}")),
];

const PUNCTUATION: [(&str, &str); 6] = [
	("[", "\u{F1990}"),
	("]", "\u{F1991}"),
	(".", "\u{F199C}"),
	(":", "\u{F199D}"),
	("|", " "),
	("\t", "   "),
];

const WORDS: [(&str, &str); 159] = [
	("a", "\u{F1900}"),
	("akesi", "\u{F1901}"),
	("ala", "\u{F1902}"),
	("alasa", "\u{F1903}"),
	("ale", "\u{F1904}"),
	("anpa", "\u{F1905}"),
	("ante", "\u{F1906}"),
	("anu", "\u{F1907}"),
	("awen", "\u{F1908}"),
	("e", "\u{F1909}"),
	("en", "\u{F190A}"),
	("esun", "\u{F190B}"),
	("ijo", "\u{F190C}"),
	("ike", "\u{F190D}"),
	("ilo", "\u{F190E}"),
	("insa", "\u{F190F}"),
	("jaki", "\u{F1910}"),
	("jan", "\u{F1911}"),
	("jelo", "\u{F1912}"),
	("jo", "\u{F1913}"),
	("kala", "\u{F1914}"),
	("kalama", "\u{F1915}"),
	("kama", "\u{F1916}"),
	("kasi", "\u{F1917}"),
	("ken", "\u{F1918}"),
	("kepeken", "\u{F1919}"),
	("kili", "\u{F191A}"),
	("kiwen", "\u{F191B}"),
	("ko", "\u{F191C}"),
	("kon", "\u{F191D}"),
	("kule", "\u{F191E}"),
	("kulupu", "\u{F191F}"),
	("kute", "\u{F1920}"),
	("la", "\u{F1921}"),
	("lape", "\u{F1922}"),
	("laso", "\u{F1923}"),
	("lawa", "\u{F1924}"),
	("len", "\u{F1925}"),
	("lete", "\u{F1926}"),
	("li", "\u{F1927}"),
	("lili", "\u{F1928}"),
	("linja", "\u{F1929}"),
	("lipu", "\u{F192A}"),
	("loje", "\u{F192B}"),
	("lon", "\u{F192C}"),
	("luka", "\u{F192D}"),
	("lukin", "\u{F192E}"),
	("lupa", "\u{F192F}"),
	("ma", "\u{F1930}"),
	("mama", "\u{F1931}"),
	("mani", "\u{F1932}"),
	("meli", "\u{F1933}"),
	("mi", "\u{F1934}"),
	("mije", "\u{F1935}"),
	("moku", "\u{F1936}"),
	("moli", "\u{F1937}"),
	("monsi", "\u{F1938}"),
	("mu", "\u{F1939}"),
	("mun", "\u{F193A}"),
	("musi", "\u{F193B}"),
	("mute", "\u{F193C}"),
	("nanpa", "\u{F193D}"),
	("nasa", "\u{F193E}"),
	("nasin", "\u{F193F}"),
	("nena", "\u{F1940}"),
	("ni", "\u{F1941}"),
	("nimi", "\u{F1942}"),
	("noka", "\u{F1943}"),
	("o", "\u{F1944}"),
	("olin", "\u{F1945}"),
	("ona", "\u{F1946}"),
	("open", "\u{F1947}"),
	("pakala", "\u{F1948}"),
	("pali", "\u{F1949}"),
	("palisa", "\u{F194A}"),
	("pan", "\u{F194B}"),
	("pana", "\u{F194C}"),
	("pi", "\u{F194D}"),
	("pilin", "\u{F194E}"),
	("pimeja", "\u{F194F}"),
	("pini", "\u{F1950}"),
	("pipi", "\u{F1951}"),
	("poka", "\u{F1952}"),
	("poki", "\u{F1953}"),
	("pona", "\u{F1954}"),
	("pu", "\u{F1955}"),
	("sama", "\u{F1956}"),
	("seli", "\u{F1957}"),
	("selo", "\u{F1958}"),
	("seme", "\u{F1959}"),
	("sewi", "\u{F195A}"),
	("sijelo", "\u{F195B}"),
	("sike", "\u{F195C}"),
	("sin", "\u{F195D}"),
	("sina", "\u{F195E}"),
	("sinpin", "\u{F195F}"),
	("sitelen", "\u{F1960}"),
	("sona", "\u{F1961}"),
	("soweli", "\u{F1962}"),
	("suli", "\u{F1963}"),
	("suno", "\u{F1964}"),
	("supa", "\u{F1965}"),
	("suwi", "\u{F1966}"),
	("tan", "\u{F1967}"),
	("taso", "\u{F1968}"),
	("tawa", "\u{F1969}"),
	("telo", "\u{F196A}"),
	("tenpo", "\u{F196B}"),
	("toki", "\u{F196C}"),
	("tomo", "\u{F196D}"),
	("tu", "\u{F196E}"),
	("unpa", "\u{F196F}"),
	("uta", "\u{F1970}"),
	("utala", "\u{F1971}"),
	("walo", "\u{F1972}"),
	("wan", "\u{F1973}"),
	("waso", "\u{F1974}"),
	("wawa", "\u{F1975}"),
	("weka", "\u{F1976}"),
	("wile", "\u{F1977}"),
	("namako", "\u{F1978}"),
	("kin", "\u{F1979}"),
	("oko", "\u{F197A}"),
	("kipisi", "\u{F197B}"),
	("leko", "\u{F197C}"),
	("monsuta", "\u{F197D}"),
	("tonsi", "\u{F197E}"),
	("jasima", "\u{F197F}"),
	("kijetesantakalu", "\u{F1980}"),
	("soko", "\u{F1981}"),
	("meso", "\u{F1982}"),
	("epiku", "\u{F1983}"),
	("kokosila", "\u{F1984}"),
	("lanpan", "\u{F1985}"),
	("misikeke", "\u{F1987}"),
	("pake", "\u{F19A0}"),
	("apeja", "\u{F19A1}"),
	("majuna", "\u{F19A2}"),
	("powe", "\u{F19A3}"),
	("linluwi", "\u{F19A4}"),
	("kiki", "\u{F19A5}"),
	("su", "\u{F19A6}"),
	("isipin", "\u{F19A7}"),
	("kamalawala", "\u{F19A8}"),
	("kapesi", "\u{F19A9}"),
	("melome", "\u{F19AA}"),
	("mijomi", "\u{F19AB}"),
	("misa", "\u{F19AC}"),
	("nimisin", "\u{F19AD}"),
	("nja", "\u{F19AE}"),
	("omekapo", "\u{F19B0}"),
	("puwa", "\u{F19B1}"),
	("san", "\u{F19B2}"),
	("taki", "\u{F19B3}"),
	("te", "\u{F19B4}"),
	("unu", "\u{F19B6}"),
	("usawi", "\u{F19B7}"),
	("wa", "\u{F19B8}"),
	// alternate spellings:
	("ali", "\u{F1904}"),
];
