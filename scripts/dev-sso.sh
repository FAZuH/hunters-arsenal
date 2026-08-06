#!/bin/bash

# dev.sh module: Keycloak dev SSO server
# Provides: sso, sso-status, sso-log, sso-realm, sso-stop
#
# Spawns a lightweight Keycloak dev SSO server in Docker. Realm, client, and
# users are templated from SSO_* variables (set in the project's dev.conf).
# Required variables are validated and produce a clear error if missing.

# Configuration via project dev.conf (SSO_* variables):
#   Required: SSO_REALM, SSO_CLIENT_ID, SSO_CLIENT_SECRET, SSO_REDIRECT_URIS
#   Optional: SSO_PORT (8091), SSO_IMAGE, SSO_CONTAINER, SSO_ADMIN_PASSWORD,
#             SSO_DEMO_PASSWORD, SSO_POST_LOGOUT_URIS
#
# Note: 8090 is the default issuer port in bimbelbci-report configs, but it is
# commonly occupied (e.g. by a running local SSO), so the default here is 8091.

# Defaults (dev.conf values win — dev.conf is loaded before modules)
: "${SSO_PORT:=8091}"
: "${SSO_IMAGE:=quay.io/keycloak/keycloak:latest}"
: "${SSO_CONTAINER:=fazuh-sso}"
: "${SSO_ADMIN_PASSWORD:=admin}"
: "${SSO_DEMO_PASSWORD:=admin}"

# shellcheck source-path=scripts
# shellcheck source=lib/rm-safe.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/rm-safe.sh"

_sso_require_vars() {
    local missing=()
    local var
    for var in SSO_REALM SSO_CLIENT_ID SSO_CLIENT_SECRET SSO_REDIRECT_URIS; do
        if [[ -z "${!var:-}" ]]; then
            missing+=("$var")
        fi
    done
    if [[ ${#missing[@]} -gt 0 ]]; then
        err "Missing required SSO_* variables: ${missing[*]}"
        err "Set them in the project dev.conf (e.g. scripts/dev.conf):"
        err "  SSO_REALM=bimbelbci"
        err "  SSO_CLIENT_ID=admin-panel"
        err "  SSO_CLIENT_SECRET=change-me"
        err "  SSO_REDIRECT_URIS=http://localhost:3000/auth/callback"
        return 1
    fi
    return 0
}

_sso_realm_json() {
    _sso_require_vars || return 1
    # Export so the python child inherits them (dev.conf vars are not exported).
    export SSO_REALM SSO_CLIENT_ID SSO_CLIENT_SECRET SSO_REDIRECT_URIS SSO_DEMO_PASSWORD SSO_POST_LOGOUT_URIS
    python3 -c '
import json, os
from urllib.parse import urlparse

realm = os.environ["SSO_REALM"]
client_id = os.environ["SSO_CLIENT_ID"]
client_secret = os.environ["SSO_CLIENT_SECRET"]
redirect_uris = [u.strip() for u in os.environ["SSO_REDIRECT_URIS"].split(",") if u.strip()]

def origin(u):
    p = urlparse(u)
    return f"{p.scheme}://{p.netloc}"

post_logout_raw = os.environ.get("SSO_POST_LOGOUT_URIS")
if post_logout_raw:
    post_logout_uris = [u.strip() for u in post_logout_raw.split(",") if u.strip()]
else:
    # Allow any path under each origin so apps can redirect back to e.g. /login.
    post_logout_uris = []
    for base in dict.fromkeys(origin(u) for u in redirect_uris):
        post_logout_uris.append(base)
        post_logout_uris.append(f"{base}/*")

realm_json = {
    "realm": realm,
    "enabled": True,
    "sslRequired": "none",
    "loginWithEmailAllowed": False,
    "registrationAllowed": False,
    "roles": {
        "realm": [
            {"name": "admin", "description": "Administrator"},
            {"name": "tutor", "description": "Tutor"},
        ]
    },
    "clients": [{
        "clientId": client_id,
        "enabled": True,
        "protocol": "openid-connect",
        "publicClient": False,
        "secret": client_secret,
        "redirectUris": redirect_uris,
        "webOrigins": list(dict.fromkeys(origin(u) for u in redirect_uris)),
        "standardFlowEnabled": True,
        "directAccessGrantsEnabled": False,
        "defaultClientScopes": ["web-origins", "acr", "profile", "roles", "email"],
        "optionalClientScopes": ["address", "phone", "offline_access", "microprofile-jwt"],
        "protocolMappers": [{
            # Keycloak 26 default "roles" client scope only puts realm roles in
            # the ACCESS token; the app reads them from the ID token
            # (realm_access.roles), so re-add the realm-roles mapper for the
            # ID token.
            "name": "realm roles in ID token",
            "protocol": "openid-connect",
            "protocolMapper": "oidc-usermodel-realm-role-mapper",
            "consentRequired": False,
            "config": {
                "id.token.claim": "true",
                "access.token.claim": "false",
                "claim.name": "realm_access.roles",
                "jsonType.label": "String",
                "multivalued": "true"
            }
        }],
        "attributes": {
            # Keycloak stores multi-valued attributes as a single "##"-joined string.
            "post.logout.redirect.uris": "##".join(post_logout_uris)
        }
    }],
    "users": [
        {
            "username": "admin",
            "enabled": True,
            "email": f"admin@{realm}.local",
            "emailVerified": True,
            "firstName": "Admin",
            "lastName": "BCI",
            "credentials": [{
                "type": "password",
                "value": os.environ["SSO_DEMO_PASSWORD"],
                "temporary": False
            }],
            "realmRoles": ["admin"]
        },
        {
            # Demo tutor: maps to the seeded tutor "Farha" (email match) so the
            # tutor flow (own sessions, scoped students/reports) is testable.
            "username": "tutor",
            "enabled": True,
            "email": "farha@bimbelbci.local",
            "emailVerified": True,
            "firstName": "Farha",
            "lastName": "Demo Tutor",
            "credentials": [{
                "type": "password",
                "value": os.environ["SSO_DEMO_PASSWORD"],
                "temporary": False
            }],
            "realmRoles": ["tutor"]
        }
    ]
}
print(json.dumps(realm_json, indent=2))
'
}

cmd_sso() {
    inf "Starting Keycloak dev SSO server..."

    _sso_require_vars || return 1

    if ! command -v docker &>/dev/null; then
        err "Docker is required. Install it first."
        return 1
    fi

    if ! docker info &>/dev/null; then
        err "Docker daemon is not running. Start it first."
        return 1
    fi

    local realm_json
    realm_json="$(_sso_realm_json)" || return 1

    local import_file="/tmp/${SSO_CONTAINER}-realm.json"
    printf '%s\n' "$realm_json" > "$import_file"
    chmod 644 "$import_file"

    if docker ps -a --format '{{.Names}}' | grep -q "^${SSO_CONTAINER}$"; then
        wrn "Removing existing container..."
        docker rm -f "${SSO_CONTAINER:?}" >/dev/null
    fi

    if ! docker image inspect "${SSO_IMAGE}" &>/dev/null; then
        inf "Pulling ${SSO_IMAGE}..."
        docker pull -q "${SSO_IMAGE}"
    fi

    docker run -d \
        --name "${SSO_CONTAINER}" \
        -p "${SSO_PORT}:8080" \
        -e KC_BOOTSTRAP_ADMIN_USERNAME=admin \
        -e KC_BOOTSTRAP_ADMIN_PASSWORD="${SSO_ADMIN_PASSWORD}" \
        -v "${import_file}:/opt/keycloak/data/import/realm.json:ro" \
        "${SSO_IMAGE}" start-dev --import-realm >/dev/null

    inf "Waiting for Keycloak to start (realm import can take 30-60s)..."
    local issuer="http://localhost:${SSO_PORT}/realms/${SSO_REALM}"
    local ok=0
    for _ in $(seq 1 60); do
        if curl -sf "${issuer}/.well-known/openid-configuration" >/dev/null 2>&1; then
            ok=1
            break
        fi
        sleep 1
    done

    if [[ "$ok" != "1" ]]; then
        err "Keycloak did not become ready in time. Check logs with: ./dev.sh sso-log"
        return 1
    fi

    echo ""
    echo "  ┌─ Keycloak dev SSO ready ──────────────────────────────────────┐"
    echo "  │ Issuer:     ${issuer}"
    echo "  │ Discovery:  ${issuer}/.well-known/openid-configuration"
    echo "  │ Admin:      http://localhost:${SSO_PORT}  (admin / ${SSO_ADMIN_PASSWORD})"
    echo "  │ Demo users: admin / ${SSO_DEMO_PASSWORD}  (admin role)"
    echo "  │             tutor / ${SSO_DEMO_PASSWORD}  (tutor role, maps to Farha)"
    echo "  │ Client:     ${SSO_CLIENT_ID}"
    echo "  │"
    echo "  │ Status: ./dev.sh sso-status    Logs: ./dev.sh sso-log"
    echo "  │ Stop:   ./dev.sh sso-stop      Realm: ./dev.sh sso-realm"
    echo "  └───────────────────────────────────────────────────────────────┘"
    echo ""
    scs "Keycloak dev SSO running on port ${SSO_PORT}"
}
dev_desc sso "Start Keycloak dev SSO server (config via SSO_* in dev.conf)"

cmd_sso_status() {
    if ! docker ps -a --format '{{.Names}}' | grep -q "^${SSO_CONTAINER}$"; then
        inf "Keycloak dev SSO not running."
        return 0
    fi

    local state
    state=$(docker inspect -f '{{.State.Status}}' "${SSO_CONTAINER}")
    inf "Container ${SSO_CONTAINER}: ${state}"

    if [[ "$state" != "running" ]]; then
        wrn "Container is not running. Start with: ./dev.sh sso"
        return 1
    fi

    if ! _sso_require_vars; then
        return 1
    fi

    local issuer="http://localhost:${SSO_PORT}/realms/${SSO_REALM}"
    if curl -sf "${issuer}/.well-known/openid-configuration" >/dev/null 2>&1; then
        scs "Discovery reachable: ${issuer}/.well-known/openid-configuration"
    else
        wrn "Container running but discovery not responding yet. Check: ./dev.sh sso-log"
    fi
}
dev_desc sso-status "Check Keycloak dev SSO container + discovery status"

cmd_sso_log() {
    if ! docker ps -a --format '{{.Names}}' | grep -q "^${SSO_CONTAINER}$"; then
        err "Keycloak dev SSO not running."
        return 1
    fi
    docker logs -f "${SSO_CONTAINER}"
}
dev_desc sso-log "Tail Keycloak dev SSO container logs"

cmd_sso_realm() {
    _sso_realm_json || return 1
}
dev_desc sso-realm "Print the generated Keycloak realm JSON"

cmd_sso_stop() {
    if docker ps -a --format '{{.Names}}' | grep -q "^${SSO_CONTAINER}$"; then
        docker stop "${SSO_CONTAINER:?}" >/dev/null
        docker rm "${SSO_CONTAINER:?}" >/dev/null
        rm_safe -f -- "/tmp/${SSO_CONTAINER:?}-realm.json"
        scs "Keycloak dev SSO stopped and removed."
    else
        inf "Keycloak dev SSO not running."
    fi
}
dev_desc sso-stop "Stop and remove the Keycloak dev SSO container"
