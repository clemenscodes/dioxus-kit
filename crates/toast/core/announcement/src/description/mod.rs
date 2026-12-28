use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Description {
    text: String,
}

impl Layer for Description {
    type Layer = DomainLayer;
}

impl ValueObject for Description {}

impl From<String> for Description {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl Description {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl fmt::Display for Description {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_description_reads_as_its_text() {
        let text = "It has a new name";

        let description = Description::from(String::from(text));

        assert_eq!(description.text(), text);
        assert_eq!(description.to_string(), text);
    }
}
