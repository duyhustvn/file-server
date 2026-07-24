# Rust File Server

Server upload file một chiều trong mạng Wi-Fi nội bộ, viết bằng Rust + Axum.

## Chạy server

Tạo certificate tự ký cho IP LAN của máy tính:

```bash
make cert LAN_IP=192.168.1.35
```

Đổi `192.168.1.35` thành IP LAN hiện tại của máy nếu khác. Lệnh này dùng file cấu hình `openssl-san.conf` và tạo ra:

```text
certs/cert.pem
certs/key.pem
```

Chạy server HTTPS:

```bash
make run UPLOAD_TOKEN=doi-mat-khau-nay
```

Mặc định server chạy ở port `3001` và lắng nghe trên mọi interface:

```text
https://0.0.0.0:3001
```

Nếu muốn đổi port:

```bash
make run UPLOAD_TOKEN=doi-mat-khau-nay PORT=8080
```

Mặc định server đọc TLS certificate từ `certs/cert.pem` và private key từ `certs/key.pem`. Nếu muốn dùng file khác:

```bash
make run UPLOAD_TOKEN=doi-mat-khau-nay HTTPS_CERT_PATH=/path/cert.pem HTTPS_KEY_PATH=/path/key.pem
```

Server bắt buộc có `UPLOAD_TOKEN`. Mỗi lần upload phải nhập token trên form upload. Token được gửi trong POST body, không truyền trên URL.

## Chạy bằng Docker

Tạo certificate trước:

```bash
make cert LAN_IP=192.168.1.35
```

Chạy bằng Docker Compose:

```bash
UPLOAD_TOKEN=doi-mat-khau-nay APP_UID=$(id -u) APP_GID=$(id -g) docker compose up --build -d
```

Hoặc dùng Makefile:

```bash
UPLOAD_TOKEN=doi-mat-khau-nay APP_UID=$(id -u) APP_GID=$(id -g) make docker-up
```

Docker image chạy process bằng user không phải root. `APP_UID` và `APP_GID` giúp user trong container khớp quyền ghi thư mục `./uploads` trên host.

Xem log:

```bash
make docker-logs
```

Dừng server:

```bash
make docker-down
```

Nếu môi trường cần proxy khi build image:

```bash
HTTP_PROXY=http://proxy-host:proxy-port HTTPS_PROXY=http://proxy-host:proxy-port docker compose build
```

Nếu không set proxy, Dockerfile sẽ bỏ qua cấu hình proxy và build trực tiếp. Nếu mạng Docker không ra được Internet, Cargo sẽ dừng sau timeout thay vì chờ quá lâu. Có thể chỉnh timeout:

```bash
CARGO_HTTP_TIMEOUT=60 CARGO_NET_RETRY=3 docker compose build
```

Compose đang cấu hình `build.network: host` để bước build dùng network của máy host trên Linux. Cấu hình này giúp tránh lỗi Docker build container không resolve được `crates.io` dù máy host vẫn vào mạng bình thường.

Compose mount:

```text
./uploads -> /app/uploads
./certs/cert.pem -> /certs/cert.pem
./certs/key.pem -> /certs/key.pem
```

## Truy cập từ iPhone

Máy tính và iPhone phải cùng mạng Wi-Fi. Lấy IP LAN của máy tính:

```bash
hostname -I
```

Sau đó mở Safari trên iPhone:

```text
https://<ip-lan-cua-may-tinh>:3001/
```

Ví dụ:

```text
https://192.168.1.35:3001/
```

Nhập `UPLOAD_TOKEN`, chọn một hoặc nhiều file cùng lúc, rồi bấm upload. Mỗi lần upload cần nhập token lại.

Vì đây là certificate tự ký, Safari có thể cảnh báo bảo mật. Với mạng nội bộ, bạn có thể chọn tiếp tục hoặc cài/trust certificate trên iPhone nếu muốn hết cảnh báo.

File upload sẽ được lưu vào thư mục `uploads/`.

Server không có chức năng xem danh sách file và không có endpoint download file. Đây là luồng một chiều: iPhone upload lên máy tính.

Nếu iPhone không vào được, kiểm tra firewall trên máy tính và cho phép kết nối vào port `3001`.
