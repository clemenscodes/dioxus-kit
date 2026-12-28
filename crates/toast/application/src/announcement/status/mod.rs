use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Status {
    Success,
    Error,
    Warning,
    Information,
}

impl Layer for Status {
    type Layer = ApplicationLayer;
}

impl From<toast_core_announcement::status::Status> for Status {
    fn from(status: toast_core_announcement::status::Status) -> Self {
        match status {
            toast_core_announcement::status::Status::Success => Self::Success,
            toast_core_announcement::status::Status::Error => Self::Error,
            toast_core_announcement::status::Status::Warning => Self::Warning,
            toast_core_announcement::status::Status::Information => Self::Information,
        }
    }
}

impl From<Status> for toast_core_announcement::status::Status {
    fn from(status: Status) -> Self {
        match status {
            Status::Success => Self::Success,
            Status::Error => Self::Error,
            Status::Warning => Self::Warning,
            Status::Information => Self::Information,
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Success => "success",
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Information => "information",
        };
        formatter.write_str(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_status_reads_as_its_name_and_translates_to_the_core_and_back() {
        let statuses = [
            Status::Success,
            Status::Error,
            Status::Warning,
            Status::Information,
        ];

        let announcement_statuses = statuses.map(toast_core_announcement::status::Status::from);

        assert_eq!(announcement_statuses.map(Status::from), statuses);
        assert_eq!(
            statuses.map(|status| status.to_string()),
            ["success", "error", "warning", "information"]
        );
    }
}
