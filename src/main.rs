mod commands;
mod dict;
mod parser;
mod shell;

use console::Term;
use shell::Shell;

use crate::shell::ShellConfig;

fn main() {
	let args: Vec<String> = std::env::args().collect();

	let config = ShellConfig {
		output_latin: args.contains(&"-l".to_owned()),
		input_numpad: args.contains(&"-k".to_owned()),
	};

	let term = Term::stdout();
	let mut shell = Shell::new(config);

	term.clear_screen().unwrap();
	term.hide_cursor().unwrap();
	println!("{}", shell.output());

	loop {
		let key = term.read_key().unwrap();
		let output = shell.eval(&key);

		Term::stdout().clear_screen().unwrap();
		println!("{output}");
	}
}
