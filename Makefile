LAN_IP ?= 192.168.1.35
PORT ?= 3001
UPLOAD_TOKEN ?=
HTTPS_CERT_PATH ?= certs/cert.pem
HTTPS_KEY_PATH ?= certs/key.pem
OPENSSL_CONF_FILE ?= openssl-san.conf
APP_UID ?= $(shell id -u)
APP_GID ?= $(shell id -g)

export UPLOAD_TOKEN
export APP_UID
export APP_GID

.PHONY: cert run check clean-cert docker-build docker-up docker-down docker-logs

cert:
	mkdir -p "$(dir $(HTTPS_CERT_PATH))" "$(dir $(HTTPS_KEY_PATH))"
	LAN_IP="$(LAN_IP)" openssl req -x509 -newkey rsa:2048 -keyout "$(HTTPS_KEY_PATH)" -out "$(HTTPS_CERT_PATH)" -sha256 -days 365 -nodes -config "$(OPENSSL_CONF_FILE)"
	chmod 600 "$(HTTPS_KEY_PATH)"

run:
	UPLOAD_TOKEN="$(UPLOAD_TOKEN)" PORT="$(PORT)" HTTPS_CERT_PATH="$(HTTPS_CERT_PATH)" HTTPS_KEY_PATH="$(HTTPS_KEY_PATH)" cargo run

check:
	cargo check

clean-cert:
	rm -f "$(HTTPS_CERT_PATH)" "$(HTTPS_KEY_PATH)"

docker-build:
	docker compose build

docker-up:
	docker compose up -d

docker-down:
	docker compose down

docker-logs:
	docker compose logs -f file-server
