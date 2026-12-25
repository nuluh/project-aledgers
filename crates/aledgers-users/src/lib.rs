//! Maps externally authenticated identities to internal user IDs.
//!
//! This dependency-free library is independent of REST, MCP, and OAuth
//! providers. The caller must authenticate the identity before resolving it.
//! The current registry is in memory: IDs are local to one registry instance
//! and must not be used as persistent financial record identifiers yet.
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
