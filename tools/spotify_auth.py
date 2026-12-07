#!/usr/bin/env python3
"""Mac-only Spotify PKCE setup utility; never imported by the firmware."""

import base64
import hashlib
import json
import os
import re
import secrets
import sys
import tempfile
import time
import webbrowser
from dataclasses import dataclass
from http.client import HTTPResponse
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from socket import socket
from typing import cast, override
from urllib.error import HTTPError, URLError
from urllib.parse import parse_qs, urlencode, urlsplit
from urllib.request import Request, urlopen

REDIRECT_URI = "http://127.0.0.1:8888/callback"
SCOPES = (
    "user-read-playback-state user-modify-playback-state "
    "playlist-read-private playlist-read-collaborative"
)
OUTPUT = Path(__file__).resolve().parents[1] / "secrets" / "spotify.json"


def make_pkce() -> tuple[str, str]:
    verifier = secrets.token_urlsafe(64)
    challenge = (
        base64.urlsafe_b64encode(hashlib.sha256(verifier.encode("ascii")).digest())
        .rstrip(b"=")
        .decode("ascii")
    )
    return verifier, challenge


def parse_callback(path: str, expected_state: str) -> str | None:
    """Ignore unrelated/invalid callbacks; never expose query values in errors."""
    parts = urlsplit(path)
    if parts.path != "/callback":
        return None
    params = parse_qs(parts.query, max_num_fields=10)
    states = params.get("state", [])
    if len(states) != 1 or not secrets.compare_digest(states[0], expected_state):
        return None
    if "error" in params:
        raise RuntimeError(
            "Spotify authorization was declined or failed. Run again to retry."
        )
    codes = params.get("code", [])
    if len(codes) != 1 or not codes[0]:
        return None
    return codes[0]


@dataclass
class AuthorizationResult:
    code: str | None = None
    error: RuntimeError | None = None


def authorize(client_id: str, challenge: str, state: str) -> str:
    result = AuthorizationResult()

    class Callback(BaseHTTPRequestHandler):
        @override
        def log_message(self, format: str, *args: object) -> None:
            pass  # Default HTTP logging would expose the authorization code.

        @override
        def setup(self) -> None:
            super().setup()
            cast(socket, self.connection).settimeout(2)

        def do_GET(self) -> None:
            code = None
            try:
                code = parse_callback(self.path, state)
            except ValueError:
                pass
            except RuntimeError as error:
                result.error = error
            if code:
                result.code = code
            accepted = code is not None or result.error is not None
            message = (
                b"Callback received. Return to your terminal; you may close this tab."
                if accepted
                else b"Invalid callback. Continue the original Spotify sign-in."
            )
            self.send_response(200 if accepted else 400)
            self.send_header("Content-Type", "text/plain; charset=utf-8")
            self.send_header("Cache-Control", "no-store")
            self.send_header("Referrer-Policy", "no-referrer")
            self.send_header("Content-Length", str(len(message)))
            self.end_headers()
            try:
                _ = self.wfile.write(message)
            except OSError:
                pass

    # Bind before opening the browser so the callback cannot race server startup.
    with HTTPServer(("127.0.0.1", 8888), Callback) as server:
        server.timeout = 1
        url = "https://accounts.spotify.com/authorize?" + urlencode(
            {
                "client_id": client_id,
                "response_type": "code",
                "redirect_uri": REDIRECT_URI,
                "scope": SCOPES,
                "state": state,
                "code_challenge_method": "S256",
                "code_challenge": challenge,
            }
        )
        print("Opening Spotify sign-in. Waiting up to 5 minutes for approval...")
        if not webbrowser.open(url):
            raise RuntimeError(
                "Could not open your browser. Set a default browser and retry."
            )
        deadline = time.monotonic() + 300
        while not result.code and not result.error:
            if time.monotonic() >= deadline:
                raise RuntimeError("Authorization timed out. Run the utility again.")
            server.handle_request()
        if result.error:
            raise result.error
        if result.code is None:
            raise RuntimeError("Authorization did not return a code.")
        return result.code


def exchange_code(client_id: str, code: str, verifier: str) -> dict[str, str]:
    request = Request(
        "https://accounts.spotify.com/api/token",
        data=urlencode(
            {
                "client_id": client_id,
                "grant_type": "authorization_code",
                "code": code,
                "redirect_uri": REDIRECT_URI,
                "code_verifier": verifier,
            }
        ).encode("ascii"),
        headers={"Content-Type": "application/x-www-form-urlencoded"},
        method="POST",
    )
    try:
        # Python's default HTTPS context verifies certificates and hostnames.
        with cast(HTTPResponse, urlopen(request, timeout=30)) as response:
            raw = response.read(65537)
    except HTTPError as error:
        raise RuntimeError(
            f"Spotify token exchange failed (HTTP {error.code})."
        ) from None
    except URLError:
        raise RuntimeError(
            "Token exchange failed: check network access and Python TLS certificates."
        ) from None
    if len(raw) > 65536:
        raise RuntimeError("Token response exceeded the size limit.")
    return parse_token_response(raw, client_id)


def parse_token_response(raw: bytes, client_id: str) -> dict[str, str]:
    """Validate Spotify's response and retain only provisioning credentials."""
    try:
        tokens = cast(object, json.loads(raw))
    except (ValueError, UnicodeError):
        raise RuntimeError("Spotify returned an invalid token response.") from None
    if not isinstance(tokens, dict):
        raise TypeError("Spotify returned an invalid token response.")

    fields = cast(dict[str, object], tokens)
    refresh_token = fields.get("refresh_token")

    if not isinstance(refresh_token, str) or not refresh_token:
        raise RuntimeError("Spotify did not return a refresh token.")

    granted = fields.get("scope", "")
    if not isinstance(granted, str) or not set(SCOPES.split()).issubset(
        granted.split()
    ):
        raise RuntimeError(
            "Spotify did not grant all requested scopes. Authorization was not saved."
        )

    # Persist only what provisioning needs, not the short-lived access token.
    return {
        "client_id": client_id,
        "refresh_token": refresh_token,
        "scope": granted,
    }


def save_credentials(data: dict[str, str], output: Path = OUTPUT) -> None:
    output.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    fd, temporary = tempfile.mkstemp(prefix=".spotify-", dir=output.parent)
    try:
        with os.fdopen(fd, "w") as stream:
            os.fchmod(stream.fileno(), 0o600)
            json.dump(data, stream, indent=2)
            _ = stream.write("\n")
        os.replace(temporary, output)
    finally:
        if os.path.exists(temporary):
            os.unlink(temporary)


def main() -> None:
    print(f"Register this exact redirect URI in Spotify: {REDIRECT_URI}")
    client_id = input("Spotify client ID (not the client secret): ").strip()
    if not re.fullmatch(r"[0-9a-fA-F]{32}", client_id):
        raise RuntimeError("Expected a 32-character hexadecimal client ID.")
    if (
        OUTPUT.exists()
        and input("Replace existing local Spotify credentials? [y/N]: ").lower() != "y"
    ):
        print("Cancelled; existing credentials were kept.")
        return
    verifier, challenge = make_pkce()
    code = authorize(client_id, challenge, secrets.token_urlsafe(32))
    save_credentials(exchange_code(client_id, code, verifier))
    print(
        "Saved client ID and refresh token to secrets/spotify.json (owner-only permissions)."
    )
    print("No credentials were sent to the ESP32. Do not paste or commit this file.")


if __name__ == "__main__":
    try:
        main()
    except (KeyboardInterrupt, EOFError):
        print("\nCancelled.", file=sys.stderr)
        sys.exit(1)
    except (RuntimeError, TypeError) as error:
        print(f"Error: {error}", file=sys.stderr)
        sys.exit(1)
    except OSError:
        print(
            "Local operation failed: check port 8888, network access, and file permissions.",
            file=sys.stderr,
        )
        sys.exit(1)
