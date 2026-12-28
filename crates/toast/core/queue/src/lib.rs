#![no_std]

extern crate alloc;

pub mod toast;

use alloc::vec::Vec;
use core::slice;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use toast::Toast;
use toast::identifier::Identifier;
use toast_core_announcement::Announcement;

const TOAST_LIMIT: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Queue {
    toasts: Vec<Toast>,
    next_identifier: Identifier,
}

impl Layer for Queue {
    type Layer = DomainLayer;
}

impl ValueObject for Queue {}

impl Queue {
    pub fn append_announcement(self, announcement: Announcement) -> Self {
        let Self {
            toasts,
            next_identifier,
        } = self;
        let toast = Toast::from((next_identifier, announcement));
        let toast_count = toasts.len() + 1;
        let excess_count = toast_count.saturating_sub(TOAST_LIMIT);
        let toasts = toasts
            .into_iter()
            .chain([toast])
            .skip(excess_count)
            .collect();
        let next_identifier = next_identifier.increment_index();
        Self {
            toasts,
            next_identifier,
        }
    }

    pub fn remove_toast(self, identifier: Identifier) -> Self {
        let Self {
            toasts,
            next_identifier,
        } = self;
        let toasts = toasts
            .into_iter()
            .filter(|toast| *toast.identity() != identifier)
            .collect();
        Self {
            toasts,
            next_identifier,
        }
    }
}

impl<'queue> IntoIterator for &'queue Queue {
    type Item = &'queue Toast;
    type IntoIter = slice::Iter<'queue, Toast>;

    fn into_iter(self) -> Self::IntoIter {
        self.toasts.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::{String, ToString};
    use toast_core_announcement::tests::fixture::announcement_factory;

    mod helper {
        use super::*;

        pub(super) fn append_announcements(toast_count: usize) -> Queue {
            (0..toast_count).fold(Queue::default(), |queue, index| {
                let announcement = announcement_factory(&index.to_string());
                queue.append_announcement(announcement)
            })
        }

        pub(super) fn title_texts(queue: &Queue) -> Vec<String> {
            let toasts = queue.into_iter();
            toasts
                .map(|toast| toast.announcement().title().to_string())
                .collect()
        }
    }

    #[test]
    fn a_queue_lists_its_toasts_in_the_order_of_their_announcements() {
        let queue = helper::append_announcements(3);

        let titles = helper::title_texts(&queue);

        assert_eq!(titles, ["0", "1", "2"]);
    }

    #[test]
    fn a_toast_past_the_limit_removes_the_oldest_toast() {
        let queue = helper::append_announcements(TOAST_LIMIT + 1);

        let titles = helper::title_texts(&queue);

        assert_eq!(titles.len(), TOAST_LIMIT);
        assert_eq!(titles.first().map(String::as_str), Some("1"));
        assert_eq!(titles.last().map(String::as_str), Some("10"));
    }

    #[test]
    fn a_queue_removes_only_the_toast_of_the_identifier() {
        let queue = helper::append_announcements(3);
        let identifier = Identifier::default().increment_index();

        let queue = queue.remove_toast(identifier);

        let titles = helper::title_texts(&queue);
        assert_eq!(titles, ["0", "2"]);
    }

    #[test]
    fn the_identifier_of_a_removed_toast_is_never_used_again() {
        let queue = helper::append_announcements(1);
        let identifier = Identifier::default();
        let announcement = announcement_factory("The file is saved");

        let queue = queue
            .remove_toast(identifier)
            .append_announcement(announcement);

        let toast = queue.into_iter().next();
        assert_eq!(
            toast.map(Toast::identity),
            Some(&identifier.increment_index())
        );
    }
}
