pub mod lifetime;
pub mod status;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lifetime::Lifetime;
use status::Status;
use toast_core_announcement::description::Description;
use toast_core_announcement::title::Title;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Announcement {
    announcement: toast_core_announcement::Announcement,
}

impl Layer for Announcement {
    type Layer = ApplicationLayer;
}

impl From<(Status, String)> for Announcement {
    fn from((status, title): (Status, String)) -> Self {
        let lifetime = Lifetime::default();
        Self::from((status, title, None, lifetime))
    }
}

impl From<(Status, String, Option<String>, Lifetime)> for Announcement {
    fn from(
        (status, title, description, lifetime): (Status, String, Option<String>, Lifetime),
    ) -> Self {
        let status = toast_core_announcement::status::Status::from(status);
        let title = Title::from(title);
        let description = description.map(Description::from);
        let lifetime = toast_core_announcement::lifetime::Lifetime::from(lifetime);
        let announcement = toast_core_announcement::Announcement::from((
            status,
            title,
            description,
            lifetime,
        ));
        Self { announcement }
    }
}

impl From<Announcement> for toast_core_announcement::Announcement {
    fn from(announcement: Announcement) -> Self {
        let Announcement { announcement } = announcement;
        announcement
    }
}
