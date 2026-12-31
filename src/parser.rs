use logos::Logos;

#[derive(Logos, Debug, PartialEq)]
#[logos(skip r"[ ]+")] // Ignore this regex pattern between tokens
pub enum Category {
	#[regex(r"[a-z]+[0-9]?")]
	Lowercase,

	#[regex(r"[A_Z]+")]
	Uppercase,

	#[regex(r"[0-9]+")]
	Number,

	#[regex(r"[\[\]|\.|:|\t]")]
	Punctuation,

	#[regex(r"[()+-]")]
	// allowed but not rendered in sitelen
	Hidden,

	#[token("\n")]
	LineBreak,
}

pub struct Token {
	pub category: Option<Category>,
	pub content: String,
}

pub fn parse(text: &str) -> Vec<Token> {
	let mut lex = Category::lexer(text);
	let mut tokens = vec![];

	while let Some(raw_token) = lex.next() {
		let category = raw_token.ok();
		let content = lex.slice().to_owned();
		tokens.push(Token { category, content });
	}

	tokens
}
