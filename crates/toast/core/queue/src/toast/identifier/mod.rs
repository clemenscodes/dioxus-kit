use core::fmt;
use domain_driven_design_application::identifier;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Identifier {
    index: u64,
}

impl Layer for Identifier {
    type Layer = DomainLayer;
}

impl ValueObject for Identifier {}

impl identifier::Identifier for Identifier {}

impl Identifier {
    pub fn increment_index(self) -> Self {
        let Self { index } = self;
        let index = index + 1;
        Self { index }
    }
}

impl fmt::Display for Identifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn an_identifier_reads_as_its_index_and_increments_by_a_single_step() {
        let identifier = Identifier::default();

        let next_identifier = identifier.increment_index();

        assert_eq!(identifier.to_string(), "0");
        assert_eq!(next_identifier.to_string(), "1");
    }
}
