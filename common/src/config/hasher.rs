#[derive(Debug, Clone)]
pub struct Hasher<'a> {
    argon2: argon2::Argon2<'a>,
}

impl<'a> Hasher<'a> {
    pub(super) fn init(secret: &'a [u8]) -> eyre::Result<Self> {
        let argon2 = argon2::Argon2::new_with_secret(
            secret,
            Default::default(),
            Default::default(),
            Default::default(),
        )?;

        Ok(Self { argon2 })
    }

    pub fn hash_password(&self, password: &str) -> eyre::Result<String> {
        use password_hash::PasswordHasher as _;
        use password_hash::rand_core::OsRng;

        let salt = password_hash::SaltString::generate(&mut OsRng);

        let password_hash = self.argon2.hash_password(password.as_bytes(), &salt)?;
        Ok(password_hash.to_string())
    }

    pub fn verify_password(&self, password: &str, password_hash: &str) -> eyre::Result<bool> {
        use password_hash::PasswordVerifier as _;

        let password_hash = password_hash::PasswordHash::new(password_hash)?;
        let verified = self.argon2.verify_password(password.as_bytes(), &password_hash);

        Ok(verified.is_ok())
    }
}