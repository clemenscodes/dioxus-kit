pub mod identifier;
pub mod list;
pub mod query;

use crate::announcement::lifetime::Lifetime;
use crate::announcement::status::Status;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use identifier::Identifier;
use toast_core_announcement::description::Description;
use toast_core_queue::toast;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Toast {
    toast: toast::Toast,
}

impl Layer for Toast {
    type Layer = ApplicationLayer;
}

impl From<&toast::Toast> for Toast {
    fn from(toast: &toast::Toast) -> Self {
        let toast = toast.clone();
        Self { toast }
    }
}

impl Toast {
    pub fn identifier(&self) -> Identifier {
        let identity = *self.toast.identity();
        Identifier::from(identity)
    }

    pub fn status(&self) -> Status {
        let status = self.toast.announcement().status();
        Status::from(status)
    }

    pub fn title(&self) -> &str {
        self.toast.announcement().title().text()
    }

    pub fn maybe_description(&self) -> Option<&str> {
        let description = self.toast.announcement().maybe_description();
        description.map(Description::text)
    }

    pub fn lifetime(&self) -> Lifetime {
        let lifetime = self.toast.announcement().lifetime();
        Lifetime::from(lifetime)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::announcement::Announcement;
    use toast_core_queue::toast::identifier;

    #[test]
    fn a_toast_yields_everything_its_announcement_states() {
        let title = String::from("The file is saved");
        let description = String::from("It has a new name");
        let announcement = Announcement::from((
            Status::Warning,
            title,
            Some(description),
            Lifetime::Permanence,
        ));
        let identity = identifier::Identifier::default();
        let toast = toast::Toast::from((identity, announcement.into()));

        let toast = Toast::from(&toast);

        assert_eq!(toast.identifier(), Identifier::from(identity));
        assert_eq!(toast.status(), Status::Warning);
        assert_eq!(toast.title(), "The file is saved");
        assert_eq!(toast.maybe_description(), Some("It has a new name"));
        assert_eq!(toast.lifetime(), Lifetime::Permanence);
    }
}
