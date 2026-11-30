//! The STUN allowlist (`data/stun-servers.json`) and the project server entry
//! (`data/project-server.json`): typed loaders, entry validation and the build check
//! (alpha-connection-model design section 6).

use std::path::Path;

use serde::Deserialize;

mod date;
mod rules;
mod validate;

pub use date::Date;
pub use validate::validate;

/// STUN operators the default ICE configuration uses.
pub const ICE_STUN_OPERATORS: usize = 2;
/// An entry last vetted longer ago than this many months raises a warning (never a failure).
pub const STALE_AFTER_MONTHS: i32 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Shipped: in the generated lists and the web CSP.
    Active,
    /// Kept in the file for history and notes, but neither shipped nor counted.
    Suspended,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stun {
    pub host: String,
    pub port: u16,
    pub operator: String,
    pub country: String,
    pub privacy_policy: Option<String>,
    pub last_vetted: String,
    pub status: Status,
    // Vetting notes for people reading the file; not part of any output.
    #[allow(dead_code)]
    pub notes: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StunFile {
    servers: Vec<Stun>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    /// The owner has not published the privacy policy and imprint yet; release builds keep the
    /// project server off (design section 8).
    Pending,
    /// Both pages exist at stable https:// URLs.
    Live,
}

impl ProjectStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            ProjectStatus::Pending => "pending",
            ProjectStatus::Live => "live",
        }
    }
}

/// The project's own signaling server, default mailbox of both clients.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectServer {
    pub host: String,
    /// WebSocket path of the signaling endpoint, e.g. `/signaling`.
    pub path: String,
    pub operator: String,
    pub country: String,
    pub hoster: String,
    pub privacy_policy: Option<String>,
    pub imprint: Option<String>,
    pub last_vetted: String,
    pub status: ProjectStatus,
    // Notes for people reading the file; not part of any output.
    #[allow(dead_code)]
    pub notes: String,
}

impl ProjectServer {
    /// The mailbox entry of the default relay (`r:<host><path>`).
    pub fn mailbox(&self) -> String {
        format!("r:{}{}", self.host, self.path)
    }

    pub fn is_live(&self) -> bool {
        self.status == ProjectStatus::Live
    }
}

#[derive(Debug, Clone)]
pub struct Lists {
    pub stun: Vec<Stun>,
    pub project: ProjectServer,
}

impl Stun {
    pub fn url(&self) -> String {
        format!("stun:{}:{}", self.host, self.port)
    }
}

impl Lists {
    pub fn parse(stun_json: &str, project_json: &str) -> Result<Self, String> {
        let stun: StunFile =
            serde_json::from_str(stun_json).map_err(|e| format!("stun-servers.json: {e}"))?;
        let project: ProjectServer =
            serde_json::from_str(project_json).map_err(|e| format!("project-server.json: {e}"))?;
        Ok(Self {
            stun: stun.servers,
            project,
        })
    }

    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let read = |name: &str| {
            std::fs::read_to_string(data_dir.join(name))
                .map_err(|e| format!("{}: {e}", data_dir.join(name).display()))
        };
        Self::parse(&read("stun-servers.json")?, &read("project-server.json")?)
    }

    /// Entries that ship, in file order.
    pub fn active_stun(&self) -> impl Iterator<Item = &Stun> {
        self.stun.iter().filter(|s| s.status == Status::Active)
    }

    /// The STUN servers of the default ICE configuration: every entry of the first
    /// [`ICE_STUN_OPERATORS`] distinct operators, in file order (the allowlist holds the project
    /// server only since design section 6, so this is its STUN entry).
    pub fn default_ice_stun(&self) -> Vec<&Stun> {
        let mut operators: Vec<&str> = Vec::new();
        for s in self.active_stun() {
            if !operators.contains(&s.operator.as_str()) && operators.len() < ICE_STUN_OPERATORS {
                operators.push(&s.operator);
            }
        }
        self.active_stun()
            .filter(|s| operators.contains(&s.operator.as_str()))
            .collect()
    }
}

#[cfg(test)]
pub(crate) mod tests;
