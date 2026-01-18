use crate::error::{AppError, AppResult};

const MAX_EXTERNAL_ID_LENGTH: usize = 100;
const MAX_EMAIL_LENGTH: usize = 254;
const MIN_PASSWORD_LENGTH: usize = 8;
const MAX_PASSWORD_LENGTH: usize = 128;
const MAX_NAME_LENGTH: usize = 255;

pub fn validate_external_id(external_id: &str) -> AppResult<()> {
    if external_id.is_empty() {
        return Err(AppError::Validation("external_id cannot be empty".into()));
    }

    if external_id.len() > MAX_EXTERNAL_ID_LENGTH {
        return Err(AppError::Validation(format!(
            "external_id max length is {} chars",
            MAX_EXTERNAL_ID_LENGTH
        )));
    }

    if !external_id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Err(AppError::Validation(
            "external_id must contain only alphanumeric characters and hyphens".into(),
        ));
    }

    Ok(())
}

/// Validates email format
pub fn validate_email(email: &str) -> AppResult<()> {
    if email.is_empty() {
        return Err(AppError::Validation("Email cannot be empty".into()));
    }

    if email.len() > MAX_EMAIL_LENGTH {
        return Err(AppError::Validation(format!(
            "Email max length is {} chars",
            MAX_EMAIL_LENGTH
        )));
    }

    let parts: Vec<&str> = email.split('@').collect();

    if parts.len() != 2 {
        return Err(AppError::Validation("Email must contain exactly one @".into()));
    }

    let local = parts[0];
    let domain = parts[1];

    if local.is_empty() {
        return Err(AppError::Validation("Email local part cannot be empty".into()));
    }

    if domain.is_empty() {
        return Err(AppError::Validation("Email domain cannot be empty".into()));
    }

    if !domain.contains('.') {
        return Err(AppError::Validation(
            "Email domain must contain at least one dot".into(),
        ));
    }

    if domain.starts_with('.') || domain.ends_with('.') {
        return Err(AppError::Validation(
            "Email domain cannot start or end with a dot".into(),
        ));
    }

    if domain.contains("..") {
        return Err(AppError::Validation(
            "Email domain cannot contain consecutive dots".into(),
        ));
    }

    Ok(())
}

/// Password validation requirements
#[derive(Debug, Clone)]
pub struct PasswordRequirements {
    pub min_length: usize,
    pub require_uppercase: bool,
    pub require_lowercase: bool,
    pub require_digit: bool,
    pub require_special: bool,
}

impl Default for PasswordRequirements {
    fn default() -> Self {
        Self {
            min_length: MIN_PASSWORD_LENGTH,
            require_uppercase: true,
            require_lowercase: true,
            require_digit: true,
            require_special: false,
        }
    }
}

/// Validates password strength
pub fn validate_password(password: &str) -> AppResult<()> {
    validate_password_with_requirements(password, &PasswordRequirements::default())
}

/// Validates password strength with custom requirements
pub fn validate_password_with_requirements(
    password: &str,
    requirements: &PasswordRequirements,
) -> AppResult<()> {
    if password.len() < requirements.min_length {
        return Err(AppError::Validation(format!(
            "Password must be at least {} characters",
            requirements.min_length
        )));
    }

    if password.len() > MAX_PASSWORD_LENGTH {
        return Err(AppError::Validation(format!(
            "Password max length is {} chars",
            MAX_PASSWORD_LENGTH
        )));
    }

    if requirements.require_uppercase && !password.chars().any(|c| c.is_ascii_uppercase()) {
        return Err(AppError::Validation(
            "Password must contain at least one uppercase letter".into(),
        ));
    }

    if requirements.require_lowercase && !password.chars().any(|c| c.is_ascii_lowercase()) {
        return Err(AppError::Validation(
            "Password must contain at least one lowercase letter".into(),
        ));
    }

    if requirements.require_digit && !password.chars().any(|c| c.is_ascii_digit()) {
        return Err(AppError::Validation(
            "Password must contain at least one digit".into(),
        ));
    }

    if requirements.require_special && !password.chars().any(is_special_char) {
        return Err(AppError::Validation(
            "Password must contain at least one special character".into(),
        ));
    }

    Ok(())
}

fn is_special_char(c: char) -> bool {
    matches!(
        c,
        '!' | '@'
            | '#'
            | '$'
            | '%'
            | '^'
            | '&'
            | '*'
            | '('
            | ')'
            | '-'
            | '_'
            | '='
            | '+'
            | '['
            | ']'
            | '{'
            | '}'
            | '|'
            | '\\'
            | ';'
            | ':'
            | '\''
            | '"'
            | ','
            | '.'
            | '<'
            | '>'
            | '/'
            | '?'
            | '`'
            | '~'
    )
}

/// Validates user name
pub fn validate_name(name: &str) -> AppResult<()> {
    if name.is_empty() {
        return Err(AppError::Validation("Name cannot be empty".into()));
    }

    if name.len() > MAX_NAME_LENGTH {
        return Err(AppError::Validation(format!(
            "Name max length is {} chars",
            MAX_NAME_LENGTH
        )));
    }

    let trimmed = name.trim();

    if trimmed.is_empty() {
        return Err(AppError::Validation(
            "Name cannot be only whitespace".into(),
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_external_id() {
        assert!(validate_external_id("my-external-id").is_ok());
        assert!(validate_external_id("abc123").is_ok());
        assert!(validate_external_id("ABC-123-def").is_ok());
        assert!(validate_external_id("a").is_ok());
    }

    #[test]
    fn test_uuid_format_is_valid() {
        assert!(validate_external_id("550e8400-e29b-41d4-a716-446655440000").is_ok());
    }

    #[test]
    fn test_empty_external_id() {
        assert!(validate_external_id("").is_err());
    }

    #[test]
    fn test_too_long_external_id() {
        let long_id = "a".repeat(101);
        assert!(validate_external_id(&long_id).is_err());

        let max_id = "a".repeat(100);
        assert!(validate_external_id(&max_id).is_ok());
    }

    #[test]
    fn test_invalid_characters() {
        assert!(validate_external_id("my_id").is_err()); // underscore
        assert!(validate_external_id("my id").is_err()); // space
        assert!(validate_external_id("my.id").is_err()); // dot
        assert!(validate_external_id("my@id").is_err()); // at sign
    }

    #[test]
    fn test_valid_emails() {
        assert!(validate_email("user@example.com").is_ok());
        assert!(validate_email("user.name@example.com").is_ok());
        assert!(validate_email("user+tag@example.co.uk").is_ok());
        assert!(validate_email("a@b.co").is_ok());
    }

    #[test]
    fn test_invalid_emails() {
        assert!(validate_email("").is_err());
        assert!(validate_email("userexample.com").is_err());
        assert!(validate_email("user@").is_err());
        assert!(validate_email("@example.com").is_err());
        assert!(validate_email("user@example").is_err());
        assert!(validate_email("user@@example.com").is_err());
        assert!(validate_email("user@.example.com").is_err());
        assert!(validate_email("user@example.com.").is_err());
        assert!(validate_email("user@example..com").is_err());
    }

    #[test]
    fn test_valid_passwords() {
        assert!(validate_password("Password1").is_ok());
        assert!(validate_password("MyP4ssword").is_ok());
        assert!(validate_password("StrongP4ss").is_ok());
    }

    #[test]
    fn test_password_too_short() {
        assert!(validate_password("Pass1").is_err());
        assert!(validate_password("Ab1").is_err());
    }

    #[test]
    fn test_password_missing_uppercase() {
        assert!(validate_password("password1").is_err());
    }

    #[test]
    fn test_password_missing_lowercase() {
        assert!(validate_password("PASSWORD1").is_err());
    }

    #[test]
    fn test_password_missing_digit() {
        assert!(validate_password("Password").is_err());
    }

    #[test]
    fn test_password_with_custom_requirements() {
        let requirements = PasswordRequirements {
            min_length: 6,
            require_uppercase: false,
            require_lowercase: true,
            require_digit: false,
            require_special: false,
        };

        assert!(validate_password_with_requirements("simple", &requirements).is_ok());
        assert!(validate_password_with_requirements("UPPER", &requirements).is_err());
    }

    #[test]
    fn test_password_special_char_requirement() {
        let requirements = PasswordRequirements {
            require_special: true,
            ..Default::default()
        };

        assert!(validate_password_with_requirements("Password1", &requirements).is_err());
        assert!(validate_password_with_requirements("Password1!", &requirements).is_ok());
    }

    #[test]
    fn test_valid_names() {
        assert!(validate_name("John Doe").is_ok());
        assert!(validate_name("Alice").is_ok());
        assert!(validate_name("José García").is_ok());
    }

    #[test]
    fn test_invalid_names() {
        assert!(validate_name("").is_err());
        assert!(validate_name("   ").is_err());
        assert!(validate_name("\t\n").is_err());
    }

    #[test]
    fn test_name_too_long() {
        let long_name = "a".repeat(256);
        assert!(validate_name(&long_name).is_err());

        let max_name = "a".repeat(255);
        assert!(validate_name(&max_name).is_ok());
    }
}
