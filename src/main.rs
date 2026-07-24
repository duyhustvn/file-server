use axum::{
    extract::{DefaultBodyLimit, Multipart, State},
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Router,
};
use axum_server::tls_rustls::RustlsConfig;
use std::{
    env,
    net::SocketAddr,
    path::{Path as FsPath, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::{fs, io::AsyncWriteExt};

const UPLOAD_DIR: &str = "uploads";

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

    let app = create_app(state);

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
    println!("From your iPhone, open https://<computer-lan-ip>:{port}/");

    axum_server::bind_rustls(addr, tls_config)
        .serve(app.into_make_service())
        .await?;

    Ok(())
}

fn create_app(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/upload", post(upload))
        .layer(DefaultBodyLimit::disable())
        .with_state(state)
}

async fn index() -> Html<String> {
    Html(
        r#"<!doctype html>
<html lang="vi">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Rust File Server</title>
  <style>
    :root {
      color-scheme: light dark;
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
    }
    body {
      margin: 0;
      background: #f6f7f9;
      color: #15171a;
    }
    main {
      width: min(720px, calc(100% - 32px));
      margin: 40px auto;
    }
    section {
      background: #ffffff;
      border: 1px solid #d9dee7;
      border-radius: 8px;
      padding: 20px;
      margin-bottom: 16px;
    }
    h1 {
      font-size: 28px;
      margin: 0 0 16px;
    }
    h2 {
      font-size: 18px;
      margin: 0 0 12px;
    }
    form {
      display: grid;
      gap: 14px;
    }
    input[type="file"], input[type="password"] {
      width: 100%;
      border: 1px solid #8994a6;
      border-radius: 8px;
      padding: 14px;
      box-sizing: border-box;
      background: #fbfcfe;
      color: inherit;
      font-size: 16px;
    }
    input[type="file"] {
      border-style: dashed;
      padding: 18px;
      cursor: pointer;
    }
    button {
      width: 100%;
      border: 0;
      border-radius: 8px;
      padding: 14px 16px;
      background: #1565c0;
      color: white;
      font-weight: 700;
      font-size: 16px;
      cursor: pointer;
    }
    button:disabled {
      background: #8994a6;
      cursor: not-allowed;
    }
    button:hover:not(:disabled) {
      background: #0d47a1;
    }
    .file-list {
      display: grid;
      gap: 8px;
      margin-top: 4px;
    }
    .file-item {
      background: #f1f3f6;
      border-radius: 6px;
      padding: 10px 14px;
      font-size: 14px;
      display: flex;
      flex-direction: column;
      gap: 6px;
    }
    .file-header {
      display: flex;
      justify-content: space-between;
      align-items: center;
      gap: 8px;
    }
    .file-name {
      font-weight: 600;
      word-break: break-all;
    }
    .file-size {
      color: #666;
      font-size: 13px;
      white-space: nowrap;
    }
    .badge {
      font-size: 12px;
      padding: 2px 8px;
      border-radius: 12px;
      font-weight: 600;
      white-space: nowrap;
    }
    .badge-pending { background: #e0e0e0; color: #424242; }
    .badge-uploading { background: #bbdefb; color: #0d47a1; }
    .badge-success { background: #c8e6c9; color: #1b5e20; }
    .badge-error { background: #ffcdd2; color: #b71c1c; }
    .progress-bar-bg {
      height: 6px;
      background: #e0e0e0;
      border-radius: 3px;
      overflow: hidden;
    }
    .progress-bar-fill {
      height: 100%;
      width: 0%;
      background: #1565c0;
      transition: width 0.1s ease;
    }
    @media (prefers-color-scheme: dark) {
      body { background: #101214; color: #f2f4f7; }
      section { background: #181b1f; border-color: #303640; }
      input[type="file"], input[type="password"] { background: #101214; border-color: #606b7a; }
      .file-item { background: #22262c; }
      .file-size { color: #aaa; }
      .badge-pending { background: #3a3f47; color: #ccc; }
      .badge-uploading { background: #1a3a5c; color: #90caf9; }
      .badge-success { background: #1b4d24; color: #a5d6a7; }
      .badge-error { background: #4a1c1d; color: #ef9a9a; }
      .progress-bar-bg { background: #303640; }
      .progress-bar-fill { background: #42a5f5; }
      button:hover:not(:disabled) { background: #1976d2; }
    }
  </style>
</head>
<body>
  <main>
    <h1>Rust File Server</h1>
    <section>
      <h2>Upload file (hỗ trợ file dung lượng lớn)</h2>
      <form id="upload-form" action="/upload" method="post" enctype="multipart/form-data">
        <input id="token-input" name="token" type="password" autocomplete="current-password" placeholder="Token" required>
        <input id="file-input" name="file" type="file" multiple required>
        <div id="file-list" class="file-list"></div>
        <button id="upload-btn" type="submit">Upload</button>
      </form>
    </section>
  </main>
  <script>
    const form = document.getElementById('upload-form');
    const fileInput = document.getElementById('file-input');
    const tokenInput = document.getElementById('token-input');
    const fileListEl = document.getElementById('file-list');
    const uploadBtn = document.getElementById('upload-btn');

    function formatSize(bytes) {
      if (bytes === 0) return '0 B';
      const k = 1024;
      const sizes = ['B', 'KB', 'MB', 'GB'];
      const i = Math.floor(Math.log(bytes) / Math.log(k));
      return (bytes / Math.pow(k, i)).toFixed(1) + ' ' + sizes[i];
    }

    function escapeHtml(str) {
      return str.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
    }

    fileInput.addEventListener('change', () => {
      fileListEl.innerHTML = '';
      const files = Array.from(fileInput.files);
      files.forEach((file, index) => {
        const item = document.createElement('div');
        item.className = 'file-item';
        item.id = `file-item-${index}`;
        item.innerHTML = `
          <div class="file-header">
            <span class="file-name">${escapeHtml(file.name)}</span>
            <span class="file-size">${formatSize(file.size)}</span>
            <span class="badge badge-pending" id="badge-${index}">Đang chờ</span>
          </div>
          <div class="progress-bar-bg">
            <div class="progress-bar-fill" id="progress-${index}"></div>
          </div>
        `;
        fileListEl.appendChild(item);
      });
    });

    form.addEventListener('submit', async (e) => {
      const files = Array.from(fileInput.files);
      const token = tokenInput.value;
      if (!files.length || !token) return;

      e.preventDefault();
      uploadBtn.disabled = true;
      fileInput.disabled = true;
      tokenInput.disabled = true;

      let successCount = 0;

      for (let i = 0; i < files.length; i++) {
        const file = files[i];
        const badge = document.getElementById(`badge-${i}`);
        const progress = document.getElementById(`progress-${i}`);
        
        badge.className = 'badge badge-uploading';
        badge.textContent = '0%';

        try {
          await new Promise((resolve, reject) => {
            const xhr = new XMLHttpRequest();
            const formData = new FormData();
            formData.append('token', token);
            formData.append('file', file);

            xhr.upload.onprogress = (evt) => {
              if (evt.lengthComputable) {
                const percent = Math.round((evt.loaded / evt.total) * 100);
                progress.style.width = percent + '%';
                badge.textContent = percent + '%';
              }
            };

            xhr.onload = () => {
              if (xhr.status >= 200 && xhr.status < 300) {
                badge.className = 'badge badge-success';
                badge.textContent = 'Thành công';
                progress.style.width = '100%';
                successCount++;
                resolve();
              } else {
                badge.className = 'badge badge-error';
                badge.textContent = 'Lỗi ' + xhr.status;
                reject(new Error(xhr.responseText || 'Upload thất bại'));
              }
            };

            xhr.onerror = () => {
              badge.className = 'badge badge-error';
              badge.textContent = 'Lỗi kết nối';
              reject(new Error('Lỗi kết nối mạng'));
            };

            xhr.open('POST', '/upload');
            xhr.setRequestHeader('X-Requested-With', 'XMLHttpRequest');
            xhr.send(formData);
          });
        } catch (err) {
          console.error(err);
        }
      }

      uploadBtn.disabled = false;
      fileInput.disabled = false;
      tokenInput.disabled = false;
      alert(`Đã hoàn tất upload ${successCount}/${files.length} file.`);
    });
  </script>
</body>
</html>"#
            .to_string(),
    )
}

async fn upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Response, AppError> {
    let mut token_ok = false;
    let mut saved_files: Vec<String> = Vec::new();

    while let Some(mut field) = multipart.next_field().await? {
        match field.name() {
            Some("token") => {
                let token = field.text().await?;
                token_ok = constant_time_eq(token.as_bytes(), state.upload_token.as_bytes());
            }
            Some("file") | Some("files") | Some("files[]") => {
                if !token_ok {
                    return Err(AppError::unauthorized("Invalid or missing token."));
                }

                let original_name = field.file_name().unwrap_or("upload.bin");
                let file_name = safe_file_name(original_name);
                let path = unique_path(&file_name).await;
                let mut file = fs::File::create(&path).await?;

                while let Some(chunk) = field.chunk().await? {
                    file.write_all(&chunk).await?;
                }

                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    saved_files.push(name.to_string());
                }
            }
            _ => {}
        }
    }

    if saved_files.is_empty() {
        return Err(AppError::bad_request("No file was uploaded."));
    }

    let is_json = headers
        .get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.contains("application/json"))
        .unwrap_or(false)
        || headers.get("x-requested-with").is_some();

    if is_json {
        let files_json = saved_files
            .iter()
            .map(|f| format!("\"{}\"", json_escape(f)))
            .collect::<Vec<_>>()
            .join(",");
        let json_body = format!(
            r#"{{"success":true,"count":{},"files":[{}]}}"#,
            saved_files.len(),
            files_json
        );
        return Ok((
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/json")],
            json_body,
        )
            .into_response());
    }

    let saved_count = saved_files.len();
    let file_word = if saved_count == 1 { "file" } else { "files" };
    let file_items = saved_files
        .iter()
        .map(|name| format!("<li>{}</li>", html_escape(name)))
        .collect::<Vec<_>>()
        .join("");

    let html_body = format!(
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
    ul {{
      margin: 12px 0;
      padding-left: 24px;
      max-height: 300px;
      overflow-y: auto;
    }}
    li {{ margin-bottom: 4px; word-break: break-all; }}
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
      <p>Đã upload thành công {saved_count} {file_word}:</p>
      <ul>
        {file_items}
      </ul>
      <p><a href="/">Quay lại trang upload</a></p>
    </section>
  </main>
</body>
</html>"#
    );

    Ok(Html(html_body).into_response())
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

fn html_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn json_escape(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    let max_len = left.len().max(right.len());
    let mut diff = left.len() ^ right.len();

    for index in 0..max_len {
        let left_byte = left.get(index).copied().unwrap_or(0);
        let right_byte = right.get(index).copied().unwrap_or(0);
        diff |= (left_byte ^ right_byte) as usize;
    }

    diff == 0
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_file_name() {
        assert_eq!(safe_file_name("hello.jpg"), "hello.jpg");
        assert_eq!(safe_file_name("  document.pdf  "), "document.pdf");
        assert_eq!(safe_file_name(""), "upload.bin");
        assert_eq!(safe_file_name("../../../etc/passwd"), "......etcpasswd");
    }

    #[test]
    fn test_constant_time_eq() {
        assert!(constant_time_eq(b"secret", b"secret"));
        assert!(!constant_time_eq(b"secret", b"wrong"));
        assert!(!constant_time_eq(b"secret", b"secret123"));
    }

    #[test]
    fn test_html_escape() {
        assert_eq!(html_escape("foo & bar <baz>"), "foo &amp; bar &lt;baz&gt;");
        assert_eq!(html_escape("\"'"), "&quot;&#39;");
    }

    #[test]
    fn test_json_escape() {
        assert_eq!(json_escape("foo \"bar\" \n"), "foo \\\"bar\\\" \\n");
    }
}
