//! SigmaOS apt — APT package manager wrapper.
//!
//! Delegates to the system's apt-get while tracking installations
//! in the SigmaOS state database.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use thiserror::Error;

pub mod sources;

#[derive(Debug, Error)]
pub enum AptError {
    #[error("Command failed: {0}")]
    CommandFailed(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("APT not found: is this a Debian/Ubuntu system?")]
    AptNotFound,
    #[error("invalid .deb package: {0}")]
    InvalidDeb(#[from] sigmaos_dpkg::DebError),
    #[error("invalid package metadata: {0}")]
    Control(#[from] sigmaos_dpkg::ControlError),
}

/// Package information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    /// Package name.
    pub name: String,
    /// Version.
    pub version: Option<String>,
    /// Description.
    pub description: Option<String>,
    /// Architecture.
    pub architecture: Option<String>,
    /// Whether installed.
    pub installed: bool,
    /// Installation time.
    pub installed_at: Option<DateTime<Utc>>,
}

/// APT manager state.
pub struct AptManager {
    /// Tracked packages.
    pub packages: HashMap<String, Package>,
    /// State file path.
    pub state_path: PathBuf,
}

impl AptManager {
    /// Creates a new manager, loading state if present.
    pub fn new(state_path: PathBuf) -> Result<Self, AptError> {
        let mut packages = HashMap::new();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                packages: Vec<Package>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for pkg in p.packages {
                    packages.insert(pkg.name.clone(), pkg);
                }
            }
        }

        Ok(Self {
            packages,
            state_path,
        })
    }

    /// Persists state to disk.
    pub fn save(&self) -> Result<(), AptError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            packages: Vec<&'a Package>,
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            packages: self.packages.values().collect(),
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    /// Checks if apt-get is available.
    pub fn check_apt_available(&self) -> Result<(), AptError> {
        let result = Command::new("which").arg("apt-get").output()?;
        if !result.status.success() {
            return Err(AptError::AptNotFound);
        }
        Ok(())
    }

    /// Installs packages.
    pub fn install(&mut self, packages: &[String]) -> Result<(), AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-get")
            .arg("install")
            .arg("-y")
            .args(packages)
            .output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get install failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        for pkg in packages {
            // apt accepts pkg=version, pkg/suite, pkg* — track the bare name.
            let name = pkg.split(['=', '/']).next().unwrap_or(pkg);
            self.packages.insert(
                name.to_string(),
                Package {
                    name: name.to_string(),
                    version: None,
                    description: None,
                    architecture: None,
                    installed: true,
                    installed_at: Some(Utc::now()),
                },
            );
        }
        Ok(())
    }

    /// Installs a local `.deb` file via `apt-get install <path>`, resolving
    /// its dependencies through the configured APT sources. Package metadata
    /// is read from the archive's control stanza before install.
    pub fn install_local(&mut self, deb_path: &str) -> Result<Package, AptError> {
        self.check_apt_available()?;
        let bytes = fs::read(deb_path)?;
        let archive = sigmaos_dpkg::DebArchive::parse(&bytes)?;
        let control = archive.control()?;
        let name = control.package()?.to_string();
        let version = control.get("Version").map(str::to_string);
        let architecture = control.get("Architecture").map(str::to_string);

        let result = Command::new("apt-get")
            .arg("install")
            .arg("-y")
            .arg("--")
            .arg(deb_path)
            .output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get install {deb_path} failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }

        let pkg = Package {
            name: name.clone(),
            version,
            description: control.get("Description").map(str::to_string),
            architecture,
            installed: true,
            installed_at: Some(Utc::now()),
        };
        self.packages.insert(name, pkg.clone());
        Ok(pkg)
    }

    /// Reads the control stanza of a local `.deb` without installing it.
    pub fn inspect_local(&self, deb_path: &str) -> Result<sigmaos_dpkg::Control, AptError> {
        let bytes = fs::read(deb_path)?;
        Ok(sigmaos_dpkg::read_control(&bytes)?)
    }

    /// Removes packages.
    pub fn remove(&mut self, packages: &[String]) -> Result<(), AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-get")
            .arg("remove")
            .arg("-y")
            .args(packages)
            .output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get remove failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        for pkg in packages {
            let name = pkg.split(['=', '/']).next().unwrap_or(pkg);
            if let Some(p) = self.packages.get_mut(name) {
                p.installed = false;
                p.installed_at = None;
            }
        }
        Ok(())
    }

    /// Updates package lists.
    pub fn update(&self) -> Result<(), AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-get").arg("update").output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get update failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(())
    }

    /// Upgrades packages.
    pub fn upgrade(&self) -> Result<(), AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-get").arg("upgrade").arg("-y").output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get upgrade failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(())
    }

    /// Searches for packages.
    pub fn search(&self, query: &str) -> Result<String, AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-cache")
            .arg("search")
            .arg(query)
            .output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-cache search failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    /// Shows package info.
    pub fn info(&self, package: &str) -> Result<String, AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-cache")
            .arg("show")
            .arg(package)
            .output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-cache show failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    /// Lists installed packages.
    pub fn list(&self, query: Option<&str>) -> Result<String, AptError> {
        self.check_apt_available()?;
        let result = Command::new("dpkg").arg("-l").output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "dpkg -l failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        let output = String::from_utf8_lossy(&result.stdout);
        let filtered = if let Some(q) = query {
            output
                .lines()
                .filter(|line| line.starts_with("ii") && line.contains(q))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            output
                .lines()
                .filter(|line| line.starts_with("ii"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        Ok(filtered)
    }

    /// Lists files in a package.
    pub fn files(&self, package: &str) -> Result<String, AptError> {
        self.check_apt_available()?;
        let result = Command::new("dpkg").arg("-L").arg(package).output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "dpkg -L failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    /// Cleans package cache.
    pub fn clean(&self) -> Result<(), AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-get").arg("clean").output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get clean failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(())
    }

    /// Autoremoves unused dependencies.
    pub fn autoremove(&self) -> Result<(), AptError> {
        self.check_apt_available()?;
        let result = Command::new("apt-get")
            .arg("autoremove")
            .arg("-y")
            .output()?;
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "apt-get autoremove failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(())
    }

    /// Checks system consistency.
    pub fn check(&self, package: Option<&str>) -> Result<String, AptError> {
        self.check_apt_available()?;
        let result = if let Some(pkg) = package {
            Command::new("dpkg").arg("-V").arg(pkg).output()?
        } else {
            Command::new("dpkg").arg("--audit").output()?
        };
        if !result.status.success() {
            return Err(AptError::CommandFailed(format!(
                "dpkg check failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    /// Gets a tracked package.
    pub fn get_package(&self, name: &str) -> Option<&Package> {
        self.packages.get(name)
    }

    /// Lists tracked packages.
    pub fn list_tracked(&self) -> Vec<&Package> {
        self.packages.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apt.json");
        let mgr = AptManager::new(path).unwrap();
        assert_eq!(mgr.packages.len(), 0);
    }

    #[test]
    fn test_package_creation() {
        let pkg = Package {
            name: "test".to_string(),
            version: Some("1.0".to_string()),
            description: None,
            architecture: None,
            installed: true,
            installed_at: Some(Utc::now()),
        };
        assert_eq!(pkg.name, "test");
        assert!(pkg.installed);
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apt.json");
        let mut mgr = AptManager::new(path.clone()).unwrap();
        mgr.packages.insert(
            "test".to_string(),
            Package {
                name: "test".to_string(),
                version: None,
                description: None,
                architecture: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );
        mgr.save().unwrap();

        let loaded = AptManager::new(path).unwrap();
        assert_eq!(loaded.packages.len(), 1);
    }

    #[test]
    fn test_remove_tracking() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apt.json");
        let mut mgr = AptManager::new(path).unwrap();
        mgr.packages.insert(
            "test".to_string(),
            Package {
                name: "test".to_string(),
                version: None,
                description: None,
                architecture: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );

        mgr.packages.get_mut("test").unwrap().installed = false;
        assert!(!mgr.packages.get("test").unwrap().installed);
    }

    #[test]
    fn test_package_not_installed() {
        let pkg = Package {
            name: "test".to_string(),
            version: None,
            description: None,
            architecture: None,
            installed: false,
            installed_at: None,
        };
        assert!(!pkg.installed);
        assert!(pkg.installed_at.is_none());
    }

    #[test]
    fn test_error_display() {
        let err = AptError::AptNotFound;
        assert!(err.to_string().contains("APT not found"));
    }

    #[test]
    fn test_save_creates_directories() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("nested/dir/apt.json");
        let mgr = AptManager::new(path.clone()).unwrap();
        mgr.save().unwrap();
        assert!(path.exists());
    }

    #[test]
    fn test_load_nonexistent_file() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("nonexistent.json");
        let mgr = AptManager::new(path).unwrap();
        assert_eq!(mgr.packages.len(), 0);
    }

    #[test]
    fn test_get_package() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apt.json");
        let mut mgr = AptManager::new(path).unwrap();
        mgr.packages.insert(
            "test".to_string(),
            Package {
                name: "test".to_string(),
                version: None,
                description: None,
                architecture: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );

        assert!(mgr.get_package("test").is_some());
        assert!(mgr.get_package("nonexistent").is_none());
    }

    #[test]
    fn test_list_tracked() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("apt.json");
        let mut mgr = AptManager::new(path).unwrap();
        mgr.packages.insert(
            "test1".to_string(),
            Package {
                name: "test1".to_string(),
                version: None,
                description: None,
                architecture: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );
        mgr.packages.insert(
            "test2".to_string(),
            Package {
                name: "test2".to_string(),
                version: None,
                description: None,
                architecture: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );

        let tracked = mgr.list_tracked();
        assert_eq!(tracked.len(), 2);
    }
}
