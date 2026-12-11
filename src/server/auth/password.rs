use std::num::NonZeroU32;

use ring::pbkdf2;
use tokio::sync::Semaphore;

use super::{AuthError, random_bytes};

const SALT_SIZE: usize = 16;
const HASH_SIZE: usize = 32;
const ITERATIONS: NonZeroU32 = NonZeroU32::new(600_000).unwrap();
const ALGORITHM: pbkdf2::Algorithm = pbkdf2::PBKDF2_HMAC_SHA256;
static WORKERS: Semaphore = Semaphore::const_new(4);

async fn password_work<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, AuthError> + Send + 'static,
) -> Result<T, AuthError> {
    let permit = WORKERS.try_acquire().map_err(|_| AuthError::Busy)?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        work()
    })
    .await
    .map_err(|_| AuthError::Internal)?
}

pub(super) async fn hash(password: String) -> Result<Vec<u8>, AuthError> {
    if password.chars().count() < 12 || password.len() > 128 {
        return Err(AuthError::Invalid(
            "Gunakan kata sandi minimal 12 karakter dan maksimal 128 byte.",
        ));
    }
    password_work(move || {
        let salt = random_bytes::<SALT_SIZE>()?;
        let mut hash = [0; HASH_SIZE];
        pbkdf2::derive(ALGORITHM, ITERATIONS, &salt, password.as_bytes(), &mut hash);
        Ok([salt.as_slice(), hash.as_slice()].concat())
    })
    .await
}

pub(super) async fn matches(password: String, stored: Option<Vec<u8>>) -> Result<bool, AuthError> {
    if password.is_empty() || password.len() > 128 {
        return Ok(false);
    }
    password_work(move || {
        // Match the cost of an existing account even when the username is unknown.
        let dummy = [0; SALT_SIZE + HASH_SIZE];
        let (salt, hash) = stored.as_deref().unwrap_or(&dummy).split_at(SALT_SIZE);
        let valid = pbkdf2::verify(ALGORITHM, ITERATIONS, salt, password.as_bytes(), hash).is_ok();
        Ok(stored.is_some() && valid)
    })
    .await
}
