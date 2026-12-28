pub mod identifier;

use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use identifier::Identifier;
use toast_core_announcement::Announcement;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Toast {
    identifier: Identifier,
    announcement: Announcement,
}

impl Layer for Toast {
    type Layer = DomainLayer;
}

impl Entity for Toast {
    type Identity = Identifier;

    fn identity(&self) -> &Self::Identity {
        &self.identifier
    }
}

impl From<(Identifier, Announcement)> for Toast {
    fn from((identifier, announcement): (Identifier, Announcement)) -> Self {
        Self {
            identifier,
            announcement,
        }
    }
}

impl Toast {
    pub fn announcement(&self) -> &Announcement {
        &self.announcement
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use toast_core_announcement::tests::fixture::announcement_factory;

    #[test]
    fn a_toast_yields_the_identifier_and_the_announcement_it_is_made_from() {
        let identifier = Identifier::default();
        let announcement = announcement_factory("The file is saved");

        let toast = Toast::from((identifier, announcement.clone()));

        assert_eq!(toast.identity(), &identifier);
        assert_eq!(toast.announcement(), &announcement);
    }
}
