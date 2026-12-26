#[allow(unused_imports)]
use std::io::{self, Write};

use codecrafters_shell::{
    Ctx,
    command::{self, Flow},
    parser::Parser,
    prompt::Prompt,
};

fn main() -> anyhow::Result<()> {
    let mut ctx = Ctx::default();
    let prompt = Prompt::new("$".into(), "".into());

    // Main Loop
    while let Some(cmd) = prompt.read()? {
        let cmd_info = match Parser::parse(cmd) {
            Ok(info) => info,
            Err(e) => {
                eprintln!("{e}");
                break;
            }
        };

        match command::dispatch(&cmd_info.name, &cmd_info.args) {
            Ok(Flow::Continue(status_code)) => ctx.set_status_code(status_code),
            Ok(Flow::Exit(_status_code)) => break,
            Err(e) => eprintln!("{e}"),
        }
    }
    Ok(())
}
