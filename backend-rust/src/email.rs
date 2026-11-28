// Email service placeholder - implement with lettre crate
pub async fn send_email(_to: &str, _subject: &str, _body: &str) -> bool {
    tracing::warn!("Email not configured - SMTP not set up");
    false
}