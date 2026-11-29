// Integration tests for the Rust backend
// These tests assume the server is running on localhost:8000

#[cfg(test)]
mod tests {
    use std::process::Command;

    fn curl(args: &[&str]) -> String {
        let output = Command::new("curl")
            .args(args)
            .output()
            .expect("Failed to execute curl");
        String::from_utf8_lossy(&output.stdout).to_string()
    }

    #[test]
    fn test_health() {
        let body = curl(&["-s", "http://localhost:8000/health"]);
        assert!(body.contains("ok"), "Health check failed: {}", body);
    }

    #[test]
    fn test_root() {
        let body = curl(&["-s", "http://localhost:8000/"]);
        assert!(body.contains("FACULTY Q"), "Root endpoint failed: {}", body);
    }
}