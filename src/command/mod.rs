mod common;

use std::process::Command;

use crate::{command::common::find_path_executables, errors::ShellError};

type BuiltinFn = fn(&[String]) -> Result<Flow, ShellError>;

pub enum Flow {
    Continue(i32),
    Exit(i32),
}

struct Builtin {
    name: &'static str,
    run: BuiltinFn,
}

const BUILTINS: &[Builtin] = &[
    Builtin {
        name: "echo",
        run: echo,
    },
    Builtin {
        name: "type",
        run: type_of,
    },
    Builtin {
        name: "exit",
        run: exit,
    },
    Builtin {
        name: "ls",
        run: ls,
    },
];

fn exit(_args: &[String]) -> Result<Flow, ShellError> {
    Ok(Flow::Exit(0))
}

fn ls(args: &[String]) -> Result<Flow, ShellError> {
    if args.len() > 0 {
        match Command::new("eza").args(args).status() {
            Err(e) => {
                return Err(ShellError::IO {
                    cmd: "ls".into(),
                    source: e,
                });
            }
            Ok(status) => {
                let code = status.code().unwrap_or(1);
                return Ok(Flow::Continue(code));
            }
        };
    } else {
        match Command::new("eza").status() {
            Err(e) => {
                return Err(ShellError::IO {
                    cmd: "ls".into(),
                    source: e,
                });
            }
            Ok(status) => {
                let code = status.code().unwrap_or(1);
                return Ok(Flow::Continue(code));
            }
        };
    };
}

fn echo(args: &[String]) -> Result<Flow, ShellError> {
    println!("{}", args.join(" "));
    Ok(Flow::Continue(0))
}

fn type_of(args: &[String]) -> Result<Flow, ShellError> {
    for arg in args {
        match find(arg) {
            Some(_) => println!("{arg} is a shell builtin"),
            None => {
                let executables = find_path_executables()?;
                let found = executables
                    .iter()
                    .find(|path| path.file_prefix().is_some_and(|name| name == arg.as_str()));
                match found {
                    Some(path) => println!("{} is {}", arg, path.display()),
                    None => println!("{arg}: not found"),
                }
            }
        }
    }
    Ok(Flow::Continue(0))
}

fn find(name: &str) -> Option<&'static Builtin> {
    BUILTINS.iter().find(|b| b.name == name)
}

pub fn dispatch(name: &str, args: &[String]) -> Result<Flow, ShellError> {
    match find(name) {
        Some(b) => (b.run)(args),
        None => run_external(name, args), // your Command::new code
    }
}

fn run_external(name: &str, _args: &[String]) -> Result<Flow, ShellError> {
    Err(ShellError::NotFoundError(name.into()))
}
