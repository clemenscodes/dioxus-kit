use alloc::string::String;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Title {
    text: String,
}

impl Layer for Title {
    type Layer = DomainLayer;
}

impl ValueObject for Title {}

impl From<String> for Title {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl Title {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl fmt::Display for Title {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_title_reads_as_its_text() {
        let text = "The file is saved";

        let title = Title::from(String::from(text));

        assert_eq!(title.text(), text);
        assert_eq!(title.to_string(), text);
    }
}
