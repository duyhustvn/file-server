use axum::{
    extract::{DefaultBodyLimit, Multipart, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Router,
};
use axum_server::tls_rustls::RustlsConfig;
use std::{
    collections::HashMap,
    env,
    net::SocketAddr,
    path::{Path as FsPath, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::{fs, io::AsyncWriteExt};

const UPLOAD_DIR: &str = "uploads";
const MAX_UPLOAD_SIZE: usize = 200 * 1024 * 1024;

#[derive(Clone)]
struct AppState {
    upload_token: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(UPLOAD_DIR).await?;

    let upload_token = env::var("UPLOAD_TOKEN")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| {
            eprintln!("Missing UPLOAD_TOKEN. Start with: UPLOAD_TOKEN=your-secret-token cargo run");
            std::process::exit(1);
        });
    let state = AppState { upload_token };

    let app = Router::new()
        .route("/", get(index))
        .route("/upload", post(upload))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_SIZE))
        .with_state(state);

    let port = env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(3001);
    let cert_path = env::var("HTTPS_CERT_PATH").unwrap_or_else(|_| "certs/cert.pem".to_string());
    let key_path = env::var("HTTPS_KEY_PATH").unwrap_or_else(|_| "certs/key.pem".to_string());
    let tls_config = RustlsConfig::from_pem_file(&cert_path, &key_path).await?;

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("File server is running on https://{addr}");
    println!("TLS certificate: {cert_path}");
    println!("From your iPhone, open https://<computer-lan-ip>:{port}/?token=<your-token>");

    axum_server::bind_rustls(addr, tls_config)
        .serve(app.into_make_service())
        .await?;

    Ok(())
}

async fn index(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Html<String>, AppError> {
    require_token(&state, &params)?;

    let token = params.get("token").map(String::as_str).unwrap_or("");
    let token_query = format!("token={}", url_encode(token));

    Ok(Html(format!(
        r#"<!doctype html>
<html lang="vi">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Rust File Server</title>
  <style>
    :root {{
      color-scheme: light dark;
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
    }}
    body {{
      margin: 0;
      background: #f6f7f9;
      color: #15171a;
    }}
    main {{
      width: min(720px, calc(100% - 32px));
      margin: 40px auto;
    }}
    section {{
      background: #ffffff;
      border: 1px solid #d9dee7;
      border-radius: 8px;
      padding: 20px;
      margin-bottom: 16px;
    }}
    h1 {{
      font-size: 28px;
      margin: 0 0 16px;
    }}
    h2 {{
      font-size: 18px;
      margin: 0 0 12px;
    }}
    form {{
      display: grid;
      gap: 14px;
    }}
    input[type="file"] {{
      width: 100%;
      border: 1px dashed #8994a6;
      border-radius: 8px;
      padding: 18px;
      box-sizing: border-box;
      background: #fbfcfe;
    }}
    button {{
      width: 100%;
      border: 0;
      border-radius: 8px;
      padding: 14px 16px;
      background: #1565c0;
      color: white;
      font-weight: 700;
      font-size: 16px;
    }}
    @media (prefers-color-scheme: dark) {{
      body {{ background: #101214; color: #f2f4f7; }}
      section {{ background: #181b1f; border-color: #303640; }}
      input[type="file"] {{ background: #101214; border-color: #606b7a; }}
    }}
  </style>
</head>
<body>
  <main>
    <h1>Rust File Server</h1>
    <section>
      <h2>Upload file</h2>
      <form action="/upload?{token_query}" method="post" enctype="multipart/form-data">
        <input name="file" type="file" required>
        <button type="submit">Upload</button>
      </form>
    </section>
  </main>
</body>
</html>"#
    )))
}

async fn upload(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
    mut multipart: Multipart,
) -> Result<Html<String>, AppError> {
    require_token(&state, &params)?;

    let mut saved_count = 0usize;
    let token = params.get("token").map(String::as_str).unwrap_or("");
    let token_query = format!("token={}", url_encode(token));

    while let Some(mut field) = multipart.next_field().await? {
        if field.name() != Some("file") {
            continue;
        }

        let original_name = field.file_name().unwrap_or("upload.bin");
        let file_name = safe_file_name(original_name);
        let path = unique_path(&file_name).await;
        let mut file = fs::File::create(&path).await?;

        while let Some(chunk) = field.chunk().await? {
            file.write_all(&chunk).await?;
        }

        saved_count += 1;
    }

    if saved_count == 0 {
        return Err(AppError::bad_request("No file was uploaded."));
    }

    Ok(Html(format!(
        r#"<!doctype html>
<html lang="vi">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Upload complete</title>
  <style>
    body {{
      margin: 0;
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
      background: #f6f7f9;
      color: #15171a;
    }}
    main {{ width: min(720px, calc(100% - 32px)); margin: 40px auto; }}
    section {{
      background: #ffffff;
      border: 1px solid #d9dee7;
      border-radius: 8px;
      padding: 20px;
    }}
    a {{ color: #1565c0; }}
    @media (prefers-color-scheme: dark) {{
      body {{ background: #101214; color: #f2f4f7; }}
      section {{ background: #181b1f; border-color: #303640; }}
      a {{ color: #7db7ff; }}
    }}
  </style>
</head>
<body>
  <main>
    <section>
      <h1>Upload complete</h1>
      <p>{saved_count} file uploaded.</p>
      <p><a href="/?{token_query}">Back to upload page</a></p>
    </section>
  </main>
</body>
</html>"#
    )))
}

async fn unique_path(file_name: &str) -> PathBuf {
    let candidate = FsPath::new(UPLOAD_DIR).join(file_name);
    if fs::metadata(&candidate).await.is_err() {
        return candidate;
    }

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);

    let path = FsPath::new(file_name);
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("file");
    let extension = path.extension().and_then(|value| value.to_str());

    let renamed = match extension {
        Some(extension) => format!("{stem}-{timestamp}.{extension}"),
        None => format!("{stem}-{timestamp}"),
    };

    FsPath::new(UPLOAD_DIR).join(renamed)
}

fn safe_file_name(file_name: &str) -> String {
    let sanitized = sanitize_filename::sanitize(file_name.trim());
    if sanitized.is_empty() {
        "upload.bin".to_string()
    } else {
        sanitized
    }
}

fn require_token(state: &AppState, params: &HashMap<String, String>) -> Result<(), AppError> {
    match params.get("token") {
        Some(token) if token == &state.upload_token => Ok(()),
        _ => Err(AppError::unauthorized("Invalid or missing token.")),
    }
}

fn url_encode(value: &str) -> String {
    let mut encoded = String::new();

    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char)
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }

    encoded
}

#[derive(Debug)]
struct AppError {
    status: StatusCode,
    message: String,
}

impl AppError {
    fn unauthorized(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            message: message.into(),
        }
    }

    fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: error.to_string(),
        }
    }
}

impl From<axum::extract::multipart::MultipartError> for AppError {
    fn from(error: axum::extract::multipart::MultipartError) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: error.to_string(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (self.status, self.message).into_response()
    }
}
