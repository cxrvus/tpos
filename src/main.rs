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

	let mut shell = Shell::new(config);
	let term = Term::stdout();
	term.hide_cursor().unwrap();

	loop {
		let ch = term.read_char().unwrap();
		let output = shell.eval(ch);

		// todo: print shell contents

		match output {
			Err(e) => {
				eprint!("{e}");
				break;
			}
			Ok(output) => {
				Term::stdout().clear_screen().unwrap();
				println!("{output}");
			}
		}
	}
}
