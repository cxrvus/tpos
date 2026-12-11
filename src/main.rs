mod commands;
mod dict;
mod input;
mod parser;
mod shell;

use console::Term;
use shell::Shell;

use crate::shell::ShellConfig;

fn main() {
	let args: Vec<String> = std::env::args().collect();

	let config = ShellConfig {
		output_sitelen: args.contains(&"-s".to_owned()),
		input_key8: args.contains(&"-k".to_owned()),
	};

	let term = Term::stdout();
	let mut shell = Shell::new(config);

	term.clear_screen().unwrap();
	term.hide_cursor().unwrap();
	println!("{}", shell.output());

	loop {
		let ch = term.read_char().unwrap();
		let output = shell.eval(ch);

		Term::stdout().clear_screen().unwrap();
		println!("{output}");
	}
}
