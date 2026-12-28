#![no_std]

extern crate alloc;

pub mod description;
pub mod lifetime;
pub mod status;
pub mod title;

use description::Description;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use lifetime::Lifetime;
use status::Status;
use title::Title;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Announcement {
    status: Status,
    title: Title,
    description: Option<Description>,
    lifetime: Lifetime,
}

impl Layer for Announcement {
    type Layer = DomainLayer;
}

impl ValueObject for Announcement {}

impl From<(Status, Title)> for Announcement {
    fn from((status, title): (Status, Title)) -> Self {
        let lifetime = Lifetime::default();
        Self::from((status, title, None, lifetime))
    }
}

impl From<(Status, Title, Option<Description>, Lifetime)> for Announcement {
    fn from(
        (status, title, description, lifetime): (Status, Title, Option<Description>, Lifetime),
    ) -> Self {
        Self {
            status,
            title,
            description,
            lifetime,
        }
    }
}

impl Announcement {
    pub fn status(&self) -> Status {
        self.status
    }

    pub fn title(&self) -> &Title {
        &self.title
    }

    pub fn maybe_description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    pub fn lifetime(&self) -> Lifetime {
        self.lifetime
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use alloc::string::String;

    pub mod fixture {
        use crate::Announcement;
        use crate::status::Status;
        use crate::title::Title;
        use alloc::string::String;

        pub fn announcement_factory(text: &str) -> Announcement {
            let title = Title::from(String::from(text));
            Announcement::from((Status::Success, title))
        }
    }

    #[test]
    fn an_announcement_of_a_status_and_a_title_has_no_description_and_the_default_lifetime() {
        let announcement = fixture::announcement_factory("The file is saved");

        let title = Title::from(String::from("The file is saved"));
        assert_eq!(announcement.status(), Status::Success);
        assert_eq!(announcement.title(), &title);
        assert_eq!(announcement.maybe_description(), None);
        assert_eq!(announcement.lifetime(), Lifetime::default());
    }

    #[test]
    fn an_announcement_yields_the_description_and_the_lifetime_it_is_made_from() {
        let title = Title::from(String::from("The file is saved"));
        let description = Description::from(String::from("It has a new name"));
        let lifetime = Lifetime::Permanence;

        let announcement = Announcement::from((
            Status::Warning,
            title,
            Some(description.clone()),
            lifetime,
        ));

        assert_eq!(announcement.maybe_description(), Some(&description));
        assert_eq!(announcement.lifetime(), lifetime);
    }
}
