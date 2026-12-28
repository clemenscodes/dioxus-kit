use core::time::Duration;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

const DEFAULT_DURATION: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Lifetime {
    Limit { duration: Duration },
    Permanence,
}

impl Layer for Lifetime {
    type Layer = DomainLayer;
}

impl ValueObject for Lifetime {}

impl Default for Lifetime {
    fn default() -> Self {
        Self::from(DEFAULT_DURATION)
    }
}

impl From<Duration> for Lifetime {
    fn from(duration: Duration) -> Self {
        Self::Limit { duration }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lifetime_is_five_seconds_by_default() {
        let lifetime = Lifetime::default();

        let duration = Duration::from_secs(5);
        assert_eq!(lifetime, Lifetime::Limit { duration });
    }
}
