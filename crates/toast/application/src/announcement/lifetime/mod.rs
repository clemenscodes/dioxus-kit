use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Lifetime {
    Limit { duration: Duration },
    Permanence,
}

impl Layer for Lifetime {
    type Layer = ApplicationLayer;
}

impl From<toast_core_announcement::lifetime::Lifetime> for Lifetime {
    fn from(lifetime: toast_core_announcement::lifetime::Lifetime) -> Self {
        match lifetime {
            toast_core_announcement::lifetime::Lifetime::Limit { duration } => {
                Self::Limit { duration }
            }
            toast_core_announcement::lifetime::Lifetime::Permanence => Self::Permanence,
        }
    }
}

impl From<Lifetime> for toast_core_announcement::lifetime::Lifetime {
    fn from(lifetime: Lifetime) -> Self {
        match lifetime {
            Lifetime::Limit { duration } => Self::Limit { duration },
            Lifetime::Permanence => Self::Permanence,
        }
    }
}

impl From<Duration> for Lifetime {
    fn from(duration: Duration) -> Self {
        Self::Limit { duration }
    }
}

impl Default for Lifetime {
    fn default() -> Self {
        let lifetime = toast_core_announcement::lifetime::Lifetime::default();
        Self::from(lifetime)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lifetime_translates_to_the_core_and_back() {
        let limit = Lifetime::from(Duration::from_secs(2));
        let lifetimes = [limit, Lifetime::Permanence];

        let announcement_lifetimes = lifetimes
            .map(toast_core_announcement::lifetime::Lifetime::from);

        assert_eq!(announcement_lifetimes.map(Lifetime::from), lifetimes);
    }

    #[test]
    fn the_default_lifetime_is_the_default_of_the_core() {
        let lifetime = Lifetime::default();

        let expectation = toast_core_announcement::lifetime::Lifetime::default();
        assert_eq!(lifetime, Lifetime::from(expectation));
    }
}
