import asyncio
import aiohttp
import hmac
import hashlib
import base64
import os
import sys
from datetime import datetime, timezone
from urllib.parse import urlparse

# ── Konfigurasi ──────────────────────────────────────────────────────────────
API_BASE   = os.getenv("FCR_API_BASE",   "http://localhost:8080")
API_TARGET = os.getenv("FCR_API_TARGET", "/encrypt")      # ← /encrypt, bukan /keygen
API_HEALTH = os.getenv("FCR_API_HEALTH", "/health")
API_KEY    = os.getenv("FCR_TEST_API_KEY",  "fcr_6cd8e2ad...")  # ganti dengan key lengkap
KEY_NAME   = os.getenv("FCR_TEST_KEY_NAME", "kunci_uji_transport")

API_URL    = API_BASE.rstrip("/") + "/" + API_TARGET.lstrip("/")
HEALTH_URL = API_BASE.rstrip("/") + "/" + API_HEALTH.lstrip("/")

COORDINATES = [
    ("-6.2088", "106.8456"),
    ("40.7128", "-74.0060"),
    ("35.6762", "139.6503"),
    ("51.5074", "-0.1278"),
]


def validate_url(url: str, label: str) -> None:
    p = urlparse(url)
    if p.scheme not in ("http", "https") or not p.hostname:
        raise ValueError(f"{label} tidak valid: {url!r}")
    print(f"   [OK] {label:12s} = {url}")


def build_headers(lat: str, lon: str) -> dict:
    timestamp = datetime.now(timezone.utc).isoformat()
    latency = "25.0"
    payload = f"{lat}:{lon}:{timestamp}:{latency}"
    signature = hmac.new(
        API_KEY.encode("utf-8"), payload.encode("utf-8"), hashlib.sha256
    ).hexdigest()
    return {
        "Authorization":   f"Bearer {API_KEY}",
        "X-FCR-GPS-Lat":   lat,
        "X-FCR-GPS-Lon":   lon,
        "X-FCR-Timestamp": timestamp,
        "X-FCR-Latency":   latency,
        "X-FCR-Signature": signature,
        "Content-Type":    "application/json",
    }


async def preflight(session: aiohttp.ClientSession) -> bool:
    print(f"[*] Pre-flight: GET {HEALTH_URL} ...")
    try:
        async with session.get(HEALTH_URL) as resp:
            body = await resp.text()
            print(f"   -> HTTP {resp.status}  body={body[:120]!r}")
            return resp.status == 200
    except Exception as e:
        print(f"[!] Pre-flight GAGAL: {e}")
        return False


async def fire_request(session: aiohttp.ClientSession, idx: int):
    lat, lon = COORDINATES[idx % len(COORDINATES)]
    headers = build_headers(lat, lon)
    body = {
        "key_name": KEY_NAME,  # ← /encrypt pakai key_name (BUKAN name)
        "text_b64": base64.b64encode(f"Probe-{idx}".encode()).decode(),
        "tier": "b",
    }
    try:
        async with session.post(API_URL, headers=headers, json=body) as resp:
            status = resp.status
            text_body = await resp.text()
            if idx < 3:
                print(f"   [Sampel #{idx}] HTTP {status} -> {text_body[:150]}")
            return idx, status, text_body
    except Exception as e:
        if idx < 3:
            print(f"   [Sampel #{idx}] Exception -> {e}")
        return idx, 0, str(e)


async def run_toctou_audit(concurrency: int = 30):
    print("=" * 60)
    print(" TOCTOU RACE CONDITION AUDIT — fcr-engine /encrypt")
    print("=" * 60)
    validate_url(API_URL, "API_URL")
    validate_url(HEALTH_URL, "HEALTH_URL")
    print(f"   Concurrency    = {concurrency}")
    print(f"   KEY_NAME       = {KEY_NAME}")
    print(f"   API_KEY prefix = {API_KEY[:12]}... ({len(API_KEY)} char)")
    print()

    connector = aiohttp.TCPConnector(limit=concurrency)
    async with aiohttp.ClientSession(connector=connector) as session:
        if not await preflight(session):
            sys.exit(2)
        print(f"\n[*] Menembak {concurrency} request paralel ke {API_URL} ...")
        tasks = [fire_request(session, i) for i in range(concurrency)]
        results = await asyncio.gather(*tasks)

    # ── Klasifikasi (dipisah!) ───────────────────────────────────────────────
    ok_2xx        = 0
    auth_4xx      = 0    # 401/403/423/429
    invalid_body  = 0    # 400/422 ← BARU: body tidak valid
    server_5xx    = 0
    network_err   = 0
    other         = 0

    for idx, status, data in results:
        if 200 <= status < 300:           ok_2xx += 1
        elif status in (401, 403, 423, 429): auth_4xx += 1
        elif status in (400, 422):        invalid_body += 1
        elif 500 <= status < 600:         server_5xx += 1
        elif status == 0:                 network_err += 1
        else:                             other += 1

    print("\n=== HASIL AUDIT TOCTOU RACE CONDITION ===")
    print(f"Total Request Tembak Serentak : {concurrency}")
    print(f"HTTP 2xx (OK)                 : {ok_2xx}")
    print(f"HTTP 4xx Auth (401/403/423/429): {auth_4xx}")
    print(f"HTTP 400/422 (body invalid)   : {invalid_body}   ← cek schema!")
    print(f"HTTP 5xx (server error)       : {server_5xx}")
    print(f"Network/Client Error          : {network_err}")
    print(f"Lainnya                       : {other}")

    # ── Kesimpulan (URUTAN PENTING) ──────────────────────────────────────────
    print()
    if network_err > 0:
        print(f"[!] {network_err} request GAGAL KONEKSI — cek API_BASE / server hidup.")
    elif invalid_body > 0:
        print(f"[!] {invalid_body} request ditolak 400/422 (body salah schema).")
        print("    ⚠  TIDAK TERUJI: request tidak sampai handler. Cek field body.")
    elif server_5xx > 0:
        print(f"[!] TEMUAN: {server_5xx} respons 5xx saat konkurensi tinggi.")
        print("    Indikasi deadlock / DB lock contention — layak diselidiki.")
    elif auth_4xx == concurrency:
        print("[!] SEMUA 4xx (auth ditolak) — API_KEY tidak valid / signature salah.")
        print("    Race condition TIDAK teruji.")
    elif ok_2xx > 2:
        print(f"[!] POTENSI RACE CONDITION: {ok_2xx} request paralel dapat 2xx.")
        print("    Cek apakah ada key duplikat / Poisoned Pill.")
    else:
        print("[*] Hasil campuran — tinjau manual.")


if __name__ == "__main__":
    asyncio.run(run_toctou_audit(30))