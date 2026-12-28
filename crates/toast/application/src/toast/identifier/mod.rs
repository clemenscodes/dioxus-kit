use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
use toast_core_queue::toast::identifier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Identifier {
    identifier: identifier::Identifier,
}

impl Layer for Identifier {
    type Layer = ApplicationLayer;
}

impl From<identifier::Identifier> for Identifier {
    fn from(identifier: identifier::Identifier) -> Self {
        Self { identifier }
    }
}

impl From<Identifier> for identifier::Identifier {
    fn from(identifier: Identifier) -> Self {
        let Identifier { identifier } = identifier;
        identifier
    }
}

impl fmt::Display for Identifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.identifier)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_identifier_reads_as_the_identifier_of_the_core() {
        let identity = identifier::Identifier::default();

        let identifier = Identifier::from(identity);

        assert_eq!(identifier.to_string(), identity.to_string());
    }
}
