mod commands;
mod dict;
mod input;
mod shell;

use console::Term;
use shell::Shell;

fn main() {
	let mut shell = Shell::default();
	loop {
		let result = shell.eval(|| {
			Term::stdout()
				.read_char()
				.expect("failed to read character")
		});

		// todo: print shell contents

		if let Err(e) = result {
			eprint!("{e}");
			break;
		}
	}
}
