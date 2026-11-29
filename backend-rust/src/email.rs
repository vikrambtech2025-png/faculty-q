use lettre::{
    message::header::ContentType, transport::smtp::authentication::Credentials, Message, SmtpTransport,
    Transport,
};
use std::env;

pub fn send_email(to: &str, subject: &str, body: &str, html: bool) -> bool {
    let smtp_host = env::var("SMTP_HOST").unwrap_or_default();
    let smtp_port: u16 = env::var("SMTP_PORT").unwrap_or_else(|_| "587".to_string()).parse().unwrap_or(587);
    let smtp_user = env::var("SMTP_USER").unwrap_or_default();
    let smtp_pass = env::var("SMTP_PASSWORD").unwrap_or_default();

    if smtp_host.is_empty() || smtp_user.is_empty() {
        tracing::warn!("SMTP not configured. Email not sent to {}", to);
        return false;
    }

    let email = if html {
        Message::builder()
            .from(smtp_user.parse().unwrap())
            .to(to.parse().unwrap())
            .subject(subject)
            .header(ContentType::TEXT_HTML)
            .body(body.to_string())
            .unwrap()
    } else {
        Message::builder()
            .from(smtp_user.parse().unwrap())
            .to(to.parse().unwrap())
            .subject(subject)
            .body(body.to_string())
            .unwrap()
    };

    let creds = Credentials::new(smtp_user, smtp_pass);
    let mailer = SmtpTransport::relay(&smtp_host)
        .unwrap()
        .port(smtp_port)
        .credentials(creds)
        .build();

    match mailer.send(&email) {
        Ok(_) => {
            tracing::info!("Email sent to {}", to);
            true
        }
        Err(e) => {
            tracing::error!("Failed to send email to {}: {}", to, e);
            false
        }
    }
}

pub fn html_wrapper(title: &str, body: &str) -> String {
    format!(
        r#"<html><body style="font-family:Arial,sans-serif;max-width:600px;margin:0 auto;padding:20px;">
        <div style="background:#1E3A5F;color:white;padding:16px;border-radius:8px 8px 0 0;">
            <h2 style="margin:0;">FACULTY Q</h2>
            <p style="margin:4px 0 0;font-size:12px;opacity:0.8;">Smart Faculty Scheduling & Reminder System</p>
        </div>
        <div style="border:1px solid #ddd;border-top:none;padding:20px;border-radius:0 0 8px 8px;">
            <h3 style="color:#1E3A5F;">{}</h3>
            {}
        </div>
        </body></html>"#,
        title, body
    )
}