//! Maps externally authenticated identities to internal user IDs.
//!
//! This dependency-free library is independent of REST, MCP, and OAuth
//! providers. The caller must authenticate the identity before resolving it.
//! The current registry is in memory: IDs are local to one registry instance
//! and must not be used as persistent financial record identifiers yet.
//!
//! Snapshots can be written to a file as a learning step, but cannot yet be
//! loaded or used as durable storage.
//!
//! # Examples
//!
//! ```
//! use aledgers_users::Users;
//!
//! let mut users = Users::new();
//! let alice = users.get_or_create("https://accounts.google.com", "12345");
//! assert_eq!(alice, users.get_or_create("https://accounts.google.com", "12345"));
//! assert_ne!(alice, users.get_or_create("https://accounts.google.com", "67890"));
//! ```

use std::{
    fs::File,
    io::{self, Write},
    path::Path,
};

/// An internal user identifier, distinct from other domain identifier types.
///
/// A value is meaningful only within the registry that issued it. It is not
/// an authentication credential or proof of ownership.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserId(u64);

impl UserId {
    /// Returns the underlying numeric identifier.
    pub fn as_u64(self) -> u64 {
        self.0
    }
}

/// A registered identity and its assigned internal identifier.
struct User {
    id: UserId,
    issuer: String,
    subject: String,
}

/// An in-memory registry of external user identities.
///
/// Repeated resolution of an identical issuer and subject returns the same ID.
/// The registry does not authenticate callers or persist data across restarts.
pub struct Users {
    users: Vec<User>,
    next_id: u64,
}

impl Users {
    /// Creates an empty registry whose first user receives ID 1.
    pub fn new() -> Self {
        Self {
            users: Vec::new(),
            next_id: 1,
        }
    }

    /// Resolves an existing identity or registers it with a new internal ID.
    ///
    /// `issuer` and `subject` are compared exactly as supplied. Callers must
    /// obtain these values from a trusted authentication context; this method
    /// performs no token or identity validation. Email addresses are not used
    /// as identity keys because they can change.
    ///
    /// # Panics
    ///
    /// Panics if the numeric ID counter is exhausted.
    pub fn get_or_create(&mut self, issuer: &str, subject: &str) -> UserId {
        for user in &self.users {
            if user.issuer == issuer && user.subject == subject {
                return user.id;
            }
        }

        let id = UserId(self.next_id);
        self.next_id = self
            .next_id
            .checked_add(1)
            .expect("user ID counter exhausted");
        self.users.push(User {
            id,
            issuer: issuer.to_owned(),
            subject: subject.to_owned(),
        });
        id
    }

    /// Writes a text snapshot of the registered users to `path`.
    ///
    /// Each line contains the ID, issuer, and subject, separated by tabs.
    /// Creates the file or truncates it if it already exists. Tabs and
    /// newlines in identity strings are not escaped. This experimental format
    /// is write-only and does not provide durable or atomic persistence.
    /// Treat the exported identity data as private.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if the file cannot be created or a write fails.
    /// A failed write may leave an incomplete file.
    pub fn write_snapshot(&self, path: &Path) -> io::Result<()> {
        let mut file = File::create(path)?;

        for user in &self.users {
            writeln!(
                file,
                "{}\t{}\t{}",
                user.id.as_u64(),
                user.issuer,
                user.subject
            )?;
        }
        Ok(())
    }
}

impl Default for Users {
    /// Creates an empty registry, equivalent to [`Users::new`].
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_contains_registered_users() {
        let mut users = Users::new();
        users.get_or_create("google", "123");
        users.get_or_create("google", "456");
        let dir = std::env::temp_dir().join(format!(
            "aledgers-users-snapshot-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("users.tsv");

        users.write_snapshot(&path).unwrap();

        let contents = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(contents, "1\tgoogle\t123\n2\tgoogle\t456\n");
    }

    #[test]
    fn snapshot_returns_error_when_path_is_a_directory() {
        let users = Users::new();
        assert!(users.write_snapshot(&std::env::temp_dir()).is_err());
    }

    #[test]
    fn same_identity_returns_same_user() {
        let mut users = Users::new();
        let first = users.get_or_create("google", "123");
        assert_eq!(first, users.get_or_create("google", "123"));
        assert_eq!(users.get_or_create("google", "456").as_u64(), 2);
    }

    #[test]
    fn different_subjects_return_different_users() {
        let mut users = Users::new();
        let first = users.get_or_create("google", "123");
        assert_ne!(first, users.get_or_create("google", "456"));
    }

    #[test]
    fn different_issuers_return_different_users() {
        let mut users = Users::new();
        let first = users.get_or_create("google", "123");
        assert_ne!(first, users.get_or_create("other-provider", "123"));
    }
}
