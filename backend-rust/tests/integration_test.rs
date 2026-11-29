use std::process::Command;

fn curl(args: &[&str]) -> String {
    let output = Command::new("curl")
        .args(args)
        .output()
        .expect("Failed to execute curl");
    String::from_utf8_lossy(&output.stdout).to_string()
}

#[test]
fn test_health_endpoint() {
    let body = curl(&["-s", "http://localhost:8000/health"]);
    assert!(body.contains("ok"), "Health check failed: {}", body);
}

#[test]
fn test_root() {
    let body = curl(&["-s", "http://localhost:8000/"]);
    assert!(body.contains("FACULTY Q"), "Root endpoint failed: {}", body);
}

#[test]
fn test_login_flow() {
    // Setup admin (ignore if exists)
    let _ = curl(&["-s", "-o", "NUL", "-X", "POST", "http://localhost:8000/api/auth/setup",
           "-H", "Content-Type: application/json",
           "-d", r#"{"email":"admin@test.com","password":"admin123","first_name":"Admin","last_name":"User"}"#]);
    let body = curl(&["-s", "-X", "POST", "http://localhost:8000/api/auth/login",
           "-H", "Content-Type: application/json",
           "-d", r#"{"email":"admin@test.com","password":"admin123"}"#]);
    assert!(body.contains("access_token"), "Login failed: {}", body);
}

#[test]
fn test_login_invalid() {
    let body = curl(&["-s", "-w", "%{http_code}", "-X", "POST", "http://localhost:8000/api/auth/login",
           "-H", "Content-Type: application/json",
           "-d", r#"{"email":"nonexistent@test.com","password":"wrong"}"#]);
    assert!(body.contains("401"), "Expected 401, got: {}", body);
}