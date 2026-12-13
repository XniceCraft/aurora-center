use gpui_kit::SharedString;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepositoryKind {
    Apt,
    Flatpak,
}

impl RepositoryKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Apt => "apt",
            Self::Flatpak => "Flatpak",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repository {
    pub name: SharedString,
    pub address: SharedString,
    pub kind: RepositoryKind,
    pub enabled: bool,
    pub system: bool,
}

impl Repository {
    pub fn can_delete(&self) -> bool {
        !self.system
    }
}

pub fn sample() -> Vec<Repository> {
    vec![
        Repository {
            name: "Ubuntu Main".into(),
            address: "http://archive.ubuntu.com/ubuntu noble main".into(),
            kind: RepositoryKind::Apt,
            enabled: true,
            system: true,
        },
        Repository {
            name: "Ubuntu Security".into(),
            address: "http://security.ubuntu.com/ubuntu noble-security main".into(),
            kind: RepositoryKind::Apt,
            enabled: true,
            system: true,
        },
        Repository {
            name: "Mozilla PPA".into(),
            address: "ppa:mozillateam/ppa".into(),
            kind: RepositoryKind::Apt,
            enabled: true,
            system: false,
        },
        Repository {
            name: "Flathub".into(),
            address: "https://dl.flathub.org/repo/flathub.flatpakrepo".into(),
            kind: RepositoryKind::Flatpak,
            enabled: true,
            system: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::sample;

    #[test]
    fn system_repositories_cannot_be_deleted() {
        let repositories = sample();
        assert!(repositories.iter().any(|repository| repository.system));
        assert!(repositories
            .iter()
            .filter(|repository| repository.system)
            .all(|repository| !repository.can_delete()));
        assert!(repositories
            .iter()
            .filter(|repository| !repository.system)
            .all(super::Repository::can_delete));
    }
}
