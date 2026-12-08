use sha2::{Digest, Sha256};

/// `__Host-` prefix: browsers only accept it with Secure, Path=/ and no Domain.
pub const SESSION_COOKIE: &str = "__Host-admin_session";
/// session timeout is 12h
pub const SESSION_LIFETIME_SECS: u32 = 12 * 60 * 60;

/// The database only ever stores this hash, never the token itself.
pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
