pub mod command;
pub mod errors;
pub mod parser;
pub mod prompt;

pub struct Ctx {
    last_status_code: i32,
}

impl Ctx {
    pub fn new(last_status_code: i32) -> Self {
        Self { last_status_code }
    }

    pub fn last_status_code(&self) -> i32 {
        self.last_status_code
    }

    pub fn set_status_code(&mut self, code: i32) {
        self.last_status_code = code;
    }
}

impl Default for Ctx {
    fn default() -> Self {
        Self::new(0)
    }
}
