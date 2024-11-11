use std::fmt::Display;

pub trait Stringify<T> {
    fn stringify(self) -> Result<T, String>;
}

impl<T, E: Display> Stringify<T> for Result<T, E> {
    fn stringify(self) -> Result<T, String> {
        self.map_err(|err| format!("{}", err))
    }
}
