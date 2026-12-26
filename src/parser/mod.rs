use anyhow::Result;

use crate::errors::ShellError;

pub struct Parser {}

pub struct CmdInfo {
    pub name: String,
    pub args: Vec<String>,
}

impl Parser {
    pub fn parse(input: String) -> Result<CmdInfo, ShellError> {
        let mut cleaned_input: Vec<String> = input
            .trim()
            .to_string()
            .split(" ")
            .map(|s| s.to_owned())
            .collect();

        let name = match cleaned_input.get(0) {
            Some(name) => name.to_owned(),
            None => {
                return Err(ShellError::NoInput);
            }
        };

        cleaned_input.remove(0);

        Ok(CmdInfo {
            name,
            args: cleaned_input,
        })
    }
}
