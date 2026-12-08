//! Simple login API — validates credentials stored in a plain text file.
//!
//! Run with: cargo run --release
//!
//! Port 7000 is used because 3000 and 8000 are already taken on this machine.

use actix_cors::Cors;
use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use std::fs;

/// Credentials file, relative to the folder you run `cargo run` from.
const CREDENTIALS_FILE: &str = "credentials.txt";
const PORT: u16 = 7000;

#[derive(Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Serialize)]
struct LoginResponse {
    success: bool,
    message: String,
    email: Option<String>,
}

impl LoginResponse {
    fn ok(email: &str) -> Self {
        Self {
            success: true,
            message: "Login successful".to_string(),
            email: Some(email.to_string()),
        }
    }

    fn failed() -> Self {
        Self {
            success: false,
            message: "Invalid email or password".to_string(),
            email: None,
        }
    }
}

/// Reads `email:password` lines from the credentials file.
///
/// The file is re-read on every login, so edits apply without a restart.
/// `#` comments and blank lines are skipped, the split happens on the FIRST
/// colon (so passwords may contain colons), and a leading UTF-8 BOM written
/// by some editors is stripped so the first entry still matches.
fn load_entries() -> Vec<(String, String)> {
    let Ok(text) = fs::read_to_string(CREDENTIALS_FILE) else {
        eprintln!("WARN: credentials file '{}' not found", CREDENTIALS_FILE);
        return Vec::new();
    };

    text.trim_start_matches('\u{FEFF}')
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let separator = line.find(':')?;
            if separator == 0 || separator == line.len() - 1 {
                return None;
            }
            let email = line[..separator].trim().to_lowercase();
            let password = line[separator + 1..].trim().to_string();
            Some((email, password))
        })
        .collect()
}

#[post("/api/login")]
async fn login(payload: web::Json<LoginRequest>) -> HttpResponse {
    let email = payload.email.trim();
    let password = payload.password.as_str();

    if email.is_empty() || password.is_empty() {
        return HttpResponse::Unauthorized().json(LoginResponse::failed());
    }

    let target = email.to_lowercase();
    let valid = load_entries()
        .into_iter()
        .any(|(stored_email, stored_password)| stored_email == target && stored_password == password);

    if valid {
        HttpResponse::Ok().json(LoginResponse::ok(email))
    } else {
        HttpResponse::Unauthorized().json(LoginResponse::failed())
    }
}

#[get("/api/health")]
async fn health() -> impl Responder {
    web::Json(serde_json::json!({ "status": "UP" }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let count = load_entries().len();
    if count == 0 {
        eprintln!(
            "ERROR: no credentials loaded. Expected '{}' next to Cargo.toml.",
            CREDENTIALS_FILE
        );
    } else {
        println!("Loaded {count} credential(s) from '{}'", CREDENTIALS_FILE);
    }

    println!("login-backend listening on http://localhost:{PORT}");

    HttpServer::new(|| {
        // Lets the Vite dev server (any local port) call this API.
        // Tighten the CORS policy before deploying anywhere shared.
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header();

        App::new()
            .wrap(cors)
            .service(health)
            .service(login)
    })
    .bind(("127.0.0.1", PORT))?
    .run()
    .await
}
