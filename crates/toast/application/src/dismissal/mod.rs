use crate::toast::identifier::Identifier;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Dismissal {
    identifier: Identifier,
}

impl Layer for Dismissal {
    type Layer = ApplicationLayer;
}

impl From<Identifier> for Dismissal {
    fn from(identifier: Identifier) -> Self {
        Self { identifier }
    }
}

impl Dismissal {
    pub(crate) fn identifier(&self) -> Identifier {
        self.identifier
    }
}
