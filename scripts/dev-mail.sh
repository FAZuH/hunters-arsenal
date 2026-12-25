#!/usr/bin/env bash

# dev.sh module: Mailpit dev mail server
# Provides: mail, mail-dump, mail-send, mail-clear, mail-stop

# Constants (not readonly — modules can be sourced more than once, e.g. a
# project-local override redefining cmd_mail, and readonly would abort set -e)
MAIL_CONTAINER="fazuh-maildev"
MAIL_IMAGE="axllent/mailpit:latest"

# This module has no lib/rm-safe.sh dependency: the only rm it runs is
# `docker rm`, which the filesystem guard does not cover, so sourcing one was
# dead weight that broke every project without a local copy.

cmd_mail() {
    inf "Starting Mailpit dev mail server..."

    if ! command -v docker &>/dev/null; then
        err "Docker is required. Install it first."
        exit 1
    fi

    if ! docker info &>/dev/null; then
        err "Docker daemon is not running. Start it first."
        exit 1
    fi

    if docker ps -a --format '{{.Names}}' | grep -q "^${MAIL_CONTAINER}$"; then
        wrn "Removing existing container..."
        docker rm -f "${MAIL_CONTAINER:?}" >/dev/null
    fi

    if ! docker image inspect "${MAIL_IMAGE}" &>/dev/null; then
        inf "Pulling ${MAIL_IMAGE}..."
        docker pull -q "${MAIL_IMAGE}"
    fi

    docker run -d \
        --name "${MAIL_CONTAINER}" \
        -p 1025:1025 \
        -p 1143:1143 \
        -p 8025:8025 \
        "${MAIL_IMAGE}" >/dev/null

    for _ in $(seq 1 10); do
        if curl -sf http://localhost:8025 >/dev/null 2>&1; then
            break
        fi
        sleep 1
    done

    echo ""
    echo "  ┌─ Mailpit ready ─────────────────────────────────────┐"
    echo "  │  SMTP:   localhost:1025  (no auth, no TLS)          │"
    echo "  │  IMAP:   localhost:1143  (no auth, no TLS)          │"
    echo "  │  Web UI: http://localhost:8025                       │"
    echo "  │                                                     │"
    echo "  │  Send test:  ./dev.sh mail-send                     │"
    echo "  │  Dump msgs:  ./dev.sh mail-dump                     │"
    echo "  │  Clear all:  ./dev.sh mail-clear                    │"
    echo "  │  Stop:       ./dev.sh mail-stop                     │"
    echo "  └─────────────────────────────────────────────────────┘"
    echo ""
}
dev_desc mail "Start Mailpit dev mail server (SMTP + IMAP + Web UI)"

cmd_mail_dump() {
    if ! curl -sf http://localhost:8025 >/dev/null 2>&1; then
        err "Mailpit not running. Start with: ./dev.sh mail"
        exit 1
    fi

    local json
    json=$(curl -s http://localhost:8025/api/v1/messages)

    python3 -c "
import json, sys, urllib.request

data = json.load(sys.stdin)
msgs = data.get('messages', [])
if not msgs:
    print('No messages.')
    sys.exit(0)
print(f'{len(msgs)} message(s):')
for m in msgs:
    sender = m.get('From', {})
    from_str = sender.get('Address', '?')
    if sender.get('Name'):
        from_str = f'{sender[\"Name\"]} <{from_str}>'
    to_list = m.get('To', [])
    to_str = ', '.join(t.get('Address', '?') for t in to_list)
    print('=' * 60)
    print(f'  ID:      {m[\"ID\"]}')
    print(f'  From:    {from_str}')
    print(f'  To:      {to_str}')
    print(f'  Subject: {m.get(\"Subject\", \"(no subject)\")}')
    print(f'  Date:    {m.get(\"Created\", \"\")}')
    print(f'  Size:    {m.get(\"Size\", 0)} bytes')
    print()
    # Fetch full message details for the text body (preserves newlines)
    detail_url = f'http://localhost:8025/api/v1/message/{m[\"ID\"]}'
    try:
        req = urllib.request.Request(detail_url)
        with urllib.request.urlopen(req) as resp:
            detail = json.loads(resp.read())
        text = detail.get('Text', '') or ''
        if text.strip():
            for line in text.splitlines():
                print(f'  {line}')
        else:
            print('  (no text body)')
    except Exception:
        print('  (could not fetch body)')
    print()
" <<< "$json"
}
dev_desc mail-dump "Dump all captured messages from Mailpit"

cmd_mail_send() {
    if ! curl -sf http://localhost:8025 >/dev/null 2>&1; then
        err "Mailpit not running. Start with: ./dev.sh mail"
        exit 1
    fi

    python3 -c "
import smtplib
from email.message import EmailMessage

msg = EmailMessage()
msg['From'] = 'Dev Test <dev@localhost>'
msg['To'] = 'dev@localhost'
msg['Subject'] = 'Test email from dev.sh'
msg.set_content('Test email sent via local Mailpit dev server.\n\nSMTP: localhost:1025\nIMAP: localhost:1143\nWeb:  http://localhost:8025')

with smtplib.SMTP('127.0.0.1', 1025) as s:
    s.send_message(msg)
"

    scs "Test email sent. View at http://localhost:8025"
}
dev_desc mail-send "Send a test email via Mailpit"

cmd_mail_clear() {
    if ! curl -sf http://localhost:8025 >/dev/null 2>&1; then
        err "Mailpit not running."
        exit 1
    fi
    curl -s -X DELETE http://localhost:8025/api/v1/messages >/dev/null
    scs "All messages cleared."
}
dev_desc mail-clear "Delete all messages from Mailpit"

cmd_mail_stop() {
    if docker ps -a --format '{{.Names}}' | grep -q "^${MAIL_CONTAINER}$"; then
        docker stop "${MAIL_CONTAINER:?}" >/dev/null
        docker rm "${MAIL_CONTAINER:?}" >/dev/null
        scs "Mailpit stopped and removed."
    else
        inf "Mailpit not running."
    fi
}
dev_desc mail-stop "Stop and remove the Mailpit container"
