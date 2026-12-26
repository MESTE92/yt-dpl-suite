//! Betriebssystem und Prozessortyp, für die Programme geladen werden.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatingSystem {
    Windows,
    MacOs,
    Linux,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Architecture {
    X64,
    Arm64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Platform {
    pub system: OperatingSystem,
    pub architecture: Architecture,
}

impl Platform {
    /// Die Plattform, für die diese App gebaut wurde.
    pub const fn current() -> Self {
        Self {
            system: if cfg!(windows) {
                OperatingSystem::Windows
            } else if cfg!(target_os = "macos") {
                OperatingSystem::MacOs
            } else {
                OperatingSystem::Linux
            },
            architecture: if cfg!(target_arch = "aarch64") {
                Architecture::Arm64
            } else {
                Architecture::X64
            },
        }
    }

    /// Dateiname eines Programms, unter Windows mit `.exe`.
    pub fn program_file_name(self, program: &str) -> String {
        match self.system {
            OperatingSystem::Windows => format!("{program}.exe"),
            _ => program.to_owned(),
        }
    }
}
