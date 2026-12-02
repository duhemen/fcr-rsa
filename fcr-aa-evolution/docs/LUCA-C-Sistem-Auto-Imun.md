# LUCA — Langkah C: Sistem / Auto Imun

## Tujuan
LUCA bisa mengingat penyerang, mengkarantina penyerang,
dan membunyikan canary pill kalau serangan sudah kelewat batas.
Rantai menolak blok dari penyerang yang dikarantina.

## File
- `src/immune.rs` — otak imun, berdiri sendiri
- `src/mind.rs` — `LuCaMind` punya `immune: LuCaImmune`
- `src/chain.rs` — `append_guarded()` adalah pintu yang dijaga imun
- `src/lib.rs` — `pub mod immune;`

## Konsep Inti
- `trace_id: u64` — sidik jari penyerang / pengirim.
  Bukan nama, bukan IP. Satu `trace_id` = satu jejak.
- `ImmuneMemory` — ingatan imun per `trace_id`:
  `hits`, `quarantined`.
- `antibodies: u32` — berapa kali imun berhasil melawan.
- `canary_tripped: bool` + `canary_trace_id: u64` — canary pill
  sudah pecah atau belum, dan siapa yang memecahkannya.

## Aturan Imun — Integer Saja, Tanpa Float
`LuCaImmune::observe(risk, trace_id)`:

| Kondisi | Hasil |
|---|---|
| `trace_id` sudah dikarantina | `Quarantine` |
| `risk >= 85` | `TripCanary` + karantina + `antibodies += 1` |
| `risk >= 50` atau `hits >= 3` | `Quarantine` + `antibodies += 1` |
| `risk >= 25` | `Watch` |
| sisanya | `Allow` |

Angka 85 / 50 / 25 ini sengaja integer, biar deterministik
dan bisa dites tanpa float.

## Alur
1. `mind.sense_threat(risk, trace_id)` → panggil `immune.observe()`
2. `mind.is_quarantined(trace_id)` → cek apakah sudah karantina
3. `chain.append_guarded(seed, threat, epoch, trace_id)` →
   kalau karantina → kembalikan `None`, blok ditolak.
   kalau belum → teruskan ke `append()` yang lama.

## Bukti Test
- `luca_immune_remembers_and_quarantines`
- `luca_immune_trips_canary_on_high_risk`
- `luca_mind_calls_immune`
- `luca_chain_rejects_quarantined_trace`:
  `trace 555` → `karantina = true` → ditolak
  `trace 556` → `karantina = false` → diterima

## Yang Tidak Boleh Dilakukan
- Jangan ganti isi string akta lahir di `certificate.rs`.
  Tanda `...` di chat adalah singkatan, bukan kode.
- Jangan pakai `Prettier` buat file `.rs`.
  Formatter Rust = `rust-analyzer`, `formatOnSave: false`.
- Jangan pakai `files.autoSave: afterDelay`.
  Pakai `onWindowChange` + `Ctrl + S` manual.

ingat LUCA — adaptif, relate, relevan, everlasting.