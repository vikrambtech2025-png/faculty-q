use std::process::Command;

#[test]
fn test_health_endpoint() {
    // This test assumes the server is running on port 8000
    let output = Command::new("curl")
        .args(["-s", "http://localhost:8000/health"])
        .output()
        .expect("Failed to execute curl");
    let body = String::from_utf8_lossy(&output.stdout);
    assert!(body.contains("ok"), "Health check failed: {}", body);
}

#[test]
fn test_login_admin() {
    let output = Command::new("curl")
        .args(["-s", "-X", "POST", "http://localhost:8000/api/auth/login",
               "-H", "Content-Type: application/json",
               "-d", r#"{"email":"admin@facultyq.com","password":"admin123"}"#])
        .output()
        .expect("Failed to execute curl");
    let body = String::from_utf8_lossy(&output.stdout);
    assert!(body.contains("access_token"), "Login failed: {}", body);
    assert!(body.contains("admin"), "Admin role missing: {}", body);
}

#[test]
fn test_login_invalid() {
    let output = Command::new("curl")
        .args(["-s", "-w", "%{http_code}", "-X", "POST", "http://localhost:8000/api/auth/login",
               "-H", "Content-Type: application/json",
               "-d", r#"{"email":"admin@facultyq.com","password":"wrong"}"#])
        .output()
        .expect("Failed to execute curl");
    let body = String::from_utf8_lossy(&output.stdout);
    assert!(body.contains("401"), "Expected 401, got: {}", body);
}