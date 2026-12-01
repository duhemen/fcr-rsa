import asyncio
import aiohttp
import os
import sys
import time
import random
from datetime import datetime, timezone
import hmac
import hashlib

# ── Konfigurasi ──────────────────────────────────────────────────────────────
API_BASE   = os.getenv("FCR_API_BASE",   "http://localhost:8080")
API_TARGET = os.getenv("FCR_API_TARGET", "/keygen")
API_HEALTH = os.getenv("FCR_API_HEALTH", "/health")
API_KEY    = os.getenv("FCR_TEST_API_KEY",  "fcr_test_key_ganti_dengan_key_valid")

URL        = API_BASE.rstrip("/") + "/" + API_TARGET.lstrip("/")
HEALTH_URL = API_BASE.rstrip("/") + "/" + API_HEALTH.lstrip("/")


def build_headers(lat: str = "-6.2088", lon: str = "106.8456") -> dict:
    ts = datetime.now(timezone.utc).isoformat()
    payload = f"{lat}:{lon}:{ts}:25.0"
    sig = hmac.new(API_KEY.encode(), payload.encode(), hashlib.sha256).hexdigest()
    return {
        "Authorization":   f"Bearer {API_KEY}",
        "X-FCR-GPS-Lat":   lat,
        "X-FCR-GPS-Lon":   lon,
        "X-FCR-Timestamp": ts,
        "X-FCR-Latency":   "25.0",
        "X-FCR-Signature": sig,
        "Content-Type":    "application/json",
    }


def mutate_json(seed: dict) -> tuple[dict | bytes, str]:
    """Mutasi gaya genetika pada body JSON. Kembalikan (body, tipe_mutasi)."""
    import json
    raw = json.dumps(seed)
    mtype = random.choice(["truncate", "append_garbage", "null_inject",
                           "type_confuse", "huge_value"])
    if mtype == "truncate":
        return raw[:random.randint(1, max(1, len(raw)//2))].encode(), mtype
    elif mtype == "append_garbage":
        return raw.encode() + os.urandom(random.randint(16, 256)), mtype
    elif mtype == "null_inject":
        return raw.replace('"', '\x00', 1).encode(), mtype
    elif mtype == "type_confuse":
        buf = dict(seed)
        key = random.choice(list(buf.keys()))
        buf[key] = random.choice([None, 0, -1, [], {}, 1e308, -1e308, "x"*1000])
        return json.dumps(buf).encode(), mtype
    else:  # huge_value
        buf = dict(seed)
        buf["text_b64"] = "A" * random.randint(10_000, 100_000)
        return json.dumps(buf).encode(), mtype


async def preflight(session: aiohttp.ClientSession) -> bool:
    try:
        async with session.get(HEALTH_URL) as resp:
            print(f"[*] Pre-flight GET {HEALTH_URL} -> HTTP {resp.status}")
            return resp.status == 200
    except Exception as e:
        print(f"[!] Pre-flight GAGAL: {e}")
        return False


async def fire_one(session: aiohttp.ClientSession, sem: asyncio.Semaphore,
                   payload: bytes, headers: dict, idx: int):
    async with sem:
        t0 = time.perf_counter()
        try:
            async with session.post(URL, data=payload, headers=headers) as resp:
                _ = await resp.read()
                return idx, resp.status, time.perf_counter() - t0, None
        except Exception as e:
            return idx, 0, time.perf_counter() - t0, str(e)


async def run_fuzz_audit(iterations: int = 500, concurrency: int = 20):
    print("=" * 60)
    print(" HTTP PARSER FUZZ AUDIT — fcr-engine (menggantikan UDP fuzzer)")
    print("=" * 60)
    print(f"[*] Target : {URL}")
    print(f"[*] Paket  : {iterations}, concurrency {concurrency}")
    print()

    seed = {"key_name": "kunci_utama", "text_b64": "UHJvYmUtMA==", "tier": "b"}
    sem  = asyncio.Semaphore(concurrency)
    stats = {"2xx": 0, "4xx": 0, "5xx": 0, "net": 0}
    slow = []
    mutation_counter = {}

    connector = aiohttp.TCPConnector(limit=concurrency)
    async with aiohttp.ClientSession(connector=connector) as session:
        if not await preflight(session):
            sys.exit(2)

        tasks = []
        for i in range(iterations):
            if i % 2 == 0:
                body, mtype = mutate_json(seed)
            else:
                body, mtype = __import__("json").dumps(seed).encode(), "normal"
            mutation_counter[mtype] = mutation_counter.get(mtype, 0) + 1
            tasks.append(fire_one(session, sem, body, build_headers(), i))

        t_start = time.perf_counter()
        results = await asyncio.gather(*tasks)
        elapsed = time.perf_counter() - t_start

    for idx, status, dt, err in results:
        if err:                  stats["net"] += 1
        elif 200 <= status < 300: stats["2xx"] += 1
        elif 400 <= status < 500: stats["4xx"] += 1
        elif 500 <= status < 600: stats["5xx"] += 1
        if dt > 1.0:
            slow.append((idx, status, round(dt, 3)))

    print("\n=== HASIL AUDIT PARSER HTTP ===")
    print(f"Total Paket          : {iterations}")
    print(f"HTTP 2xx             : {stats['2xx']}")
    print(f"HTTP 4xx (rejected)  : {stats['4xx']}")
    print(f"HTTP 5xx (PANIC?)    : {stats['5xx']}")
    print(f"Network/Client Error : {stats['net']}")
    print(f"Waktu total          : {elapsed:.2f} s ({iterations/elapsed:.1f} req/s)")
    print(f"Mutasi dipakai       : {mutation_counter}")
    if slow:
        print(f"Request > 1 s        : {len(slow)} (contoh: {slow[:5]})")

    print()
    if stats["net"] > 0 and stats["2xx"] + stats["4xx"] + stats["5xx"] == 0:
        print("[!] SEMUA request gagal konek — server mati? Cek pre-flight.")
    elif stats["5xx"] > 0:
        print(f"[!] TEMUAN: {stats['5xx']} respons 5xx — parser/DB bisa panic saat input aneh.")
        print("    Periksa log fcr-engine untuk backtrace panic.")
    elif stats["4xx"] > 0 and stats["2xx"] == 0:
        print("[*] Parser menolak SEMUA input (4xx). Kemungkinan auth gagal lebih dulu.")
        print("    Fuzz parser belum benar-benar teruji — validasi auth lolos dulu.")
    elif stats["2xx"] > 0 and stats["5xx"] == 0:
        print("[+] Parser stabil: tidak ada panic walau input termutasi.")
        print("    Catatan: 2xx untuk input termutasi perlu dicek apakah wajar.")
    else:
        print("[*] Hasil campuran — tinjau manual.")


if __name__ == "__main__":
    asyncio.run(run_fuzz_audit(iterations=500, concurrency=20))