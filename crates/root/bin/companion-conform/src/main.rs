//! `companion-conform`: holds the loadout on stdin to the companion standard.
//!
//!     <tool> loadout --format yaml | companion-conform <tool> <program>
//!
//! `<tool>` is the name every fragment's title carries, `<program>` the
//! command its hooks run. Exit 0 when it conforms, 1 with each violation
//! printed, 2 when the arguments are wrong or the contract cannot read it.

use std::io::{Read, Write};
use std::process::ExitCode;

use companion_contract::{check_conformance, Diagnostic, Tool};
use presentation::Catalog;

const USAGE: &str = "usage: companion-conform <tool> <program>  (the loadout on stdin)";

/// What the program does for `args`, its loadout `stdin`: the exit code.
fn run(args: &[String], stdin: &str, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let [name, program] = args else {
        let _ = writeln!(err, "{USAGE}");
        return 2;
    };
    let tool = Tool { name, program };
    let violations = match check_conformance(&tool, stdin) {
        Ok(violations) => violations,
        Err(unreadable) => {
            let _ = writeln!(err, "{unreadable}");
            return 2;
        }
    };
    if violations.is_empty() {
        let _ = writeln!(out, "ok   conforms ({name})");
        return 0;
    }
    let catalog = Catalog::en_us(&[companion_contract::EN_US]).expect("the catalog loads");
    let _ = writeln!(
        out,
        "FAIL conforms ({name}): {} violation{}",
        violations.len(),
        if violations.len() == 1 { "" } else { "s" }
    );
    for violation in &violations {
        let said = catalog
            .render(violation)
            .unwrap_or_else(|_| violation.to_string());
        let _ = writeln!(out, "  {}: {said}", violation.code());
    }
    1
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut stdin = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut stdin) {
        let _ = writeln!(std::io::stderr(), "reading the loadout: {e}");
        return ExitCode::from(2);
    }
    ExitCode::from(run(
        &args,
        &stdin,
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    ))
}

#[cfg(test)]
#[path = "main.test.rs"]
mod tests;
