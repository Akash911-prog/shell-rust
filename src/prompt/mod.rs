use std::io::{self, Write};

use anyhow::{Context, Result};

pub struct Prompt {
    symbol: String,
    current_dir: String,
}

impl Prompt {
    pub fn new(symbol: String, current_dir: String) -> Self {
        Self {
            symbol,
            current_dir,
        }
    }

    pub fn get_str(&self) -> String {
        let prompt_str = format!("{}{} ", self.current_dir, self.symbol);
        prompt_str
    }

    pub fn read(&self) -> Result<Option<String>> {
        // String for now. later a proper Command Struct
        let str_p = self.get_str();
        print!("{}", str_p);
        io::stdout().flush().context("flushing prompt")?;

        let mut buf: String = String::new();

        let n = std::io::stdin()
            .read_line(&mut buf)
            .context("reading input")?;

        Ok((n > 0).then_some(buf))
    }
}
