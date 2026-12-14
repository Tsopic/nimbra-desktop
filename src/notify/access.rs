//! Notification Center's authorization, separate from Nimbra's new-mail switch.
//! A denied app can still have an enabled alert style in its saved settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Access {
    #[default]
    Checking,
    NotAsked,
    Denied,
    Quiet,
    Ready,
    Unbundled,
    Failed,
}

impl Access {
    pub fn from_settings(status: isize, alerts: isize, style: Option<isize>) -> Self {
        match status {
            0 => Self::NotAsked,
            1 => Self::Denied,
            3 => Self::Quiet, // provisional authorization delivers quietly
            2 | 4 if alerts == 1 || style == Some(0) => Self::Quiet,
            2 | 4 => Self::Ready,
            _ => Self::Failed,
        }
    }

    pub fn needs_setup(self) -> bool {
        matches!(self, Self::NotAsked | Self::Denied | Self::Quiet)
    }
}

/// A settings read started before the user answered the prompt may finish last.
#[derive(Default)]
pub(super) struct Snapshot {
    revision: u64,
    pub access: Access,
}

impl Snapshot {
    pub const fn new() -> Self {
        Self {
            revision: 0,
            access: Access::Checking,
        }
    }

    pub fn begin(&mut self) -> u64 {
        self.revision += 1;
        self.revision
    }

    pub fn accept(&mut self, revision: u64, access: Access) -> bool {
        if self.revision != revision {
            return false;
        }
        self.access = access;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denial_takes_priority_over_saved_banner_preferences() {
        assert_eq!(Access::from_settings(1, 2, Some(1)), Access::Denied);
        assert_eq!(Access::from_settings(0, 1, None), Access::NotAsked);
        assert_eq!(Access::from_settings(2, 1, None), Access::Quiet);
        assert_eq!(Access::from_settings(2, 2, Some(0)), Access::Quiet);
        assert_eq!(Access::from_settings(3, 2, Some(1)), Access::Quiet);
        assert_eq!(Access::from_settings(2, 2, Some(1)), Access::Ready);
        assert_eq!(Access::from_settings(4, 2, None), Access::Ready);
        assert_eq!(Access::from_settings(99, 2, None), Access::Failed);
    }

    #[test]
    fn an_old_read_cannot_undo_a_change_in_system_settings() {
        let mut current = Snapshot::new();
        let before = current.begin();
        let after = current.begin();
        assert!(current.accept(after, Access::Ready));
        assert!(!current.accept(before, Access::Denied));
        assert_eq!(current.access, Access::Ready);
    }

    #[test]
    fn only_actionable_permissions_offer_setup_in_the_sidebar() {
        for status in [Access::NotAsked, Access::Denied, Access::Quiet] {
            assert!(status.needs_setup());
        }
        for status in [
            Access::Ready,
            Access::Failed,
            Access::Checking,
            Access::Unbundled,
        ] {
            assert!(!status.needs_setup());
        }
    }
}
