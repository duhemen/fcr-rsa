$ErrorActionPreference = "Stop"

# Bersihkan konflik Anaconda vs venv agar maturin fokus ke venv aktif
if ($env:VIRTUAL_ENV -and $env:CONDA_PREFIX) {
    Remove-Item Env:CONDA_PREFIX -ErrorAction SilentlyContinue
    Remove-Item Env:CONDA_DEFAULT_ENV -ErrorAction SilentlyContinue
}

$PythonExe = if ($env:VIRTUAL_ENV) { Join-Path $env:VIRTUAL_ENV "Scripts\python.exe" } else { "python" }

# Helper: jalankan native command, throw kalau exit code != 0
function Invoke-Step {
    param([string]$Name, [scriptblock]$Block)
    Write-Host "`n>>> $Name" -ForegroundColor Yellow
    & $Block
    if ($LASTEXITCODE -ne 0) {
        throw "GAGAL di langkah '$Name' (exit code $LASTEXITCODE)"
    }
    Write-Host "    OK: $Name" -ForegroundColor Green
}

Write-Host "====================================================" -ForegroundColor Cyan
Write-Host " FCR-RSA & FCR-TP EVERLASTING VERIFICATION GATE" -ForegroundColor Cyan
Write-Host "====================================================" -ForegroundColor Cyan

# 1. Verifikasi Formal Lean 4
Invoke-Step "Lean 4 build + DumpVectors" {
    Push-Location formal-verification
    try {
        lake build
        if ($LASTEXITCODE -ne 0) { return }
        lean --run DumpVectors.lean | Out-File -Encoding utf8 test_vectors.csv
        $n = (Get-Content test_vectors.csv | Measure-Object -Line).Lines
        Write-Host "    Vektor Lean: $n baris" -ForegroundColor Green
    } finally { Pop-Location }
}

# 2. Build & Install Binding Rust-Python
Invoke-Step "maturin develop (fcr_pyo3)" {
    Push-Location fcr-pyo3
    try { & $PythonExe -m maturin develop --release }
    finally { Pop-Location }
}

# 3. Ekuivalensi Diferensial Python <-> Rust
Invoke-Step "Differential equivalence test" {
    & $PythonExe fcr-engine/differential_equivalence_test.py
}

# 4. Cargo test workspace
Invoke-Step "cargo test --workspace --release" {
    cargo test --workspace --release
}

# 5. Cargo build release (redundant dgn test, tapi eksplisit untuk artefak)
Invoke-Step "cargo build --workspace --release" {
    cargo build --workspace --release
}

Write-Host "`n====================================================" -ForegroundColor Green
Write-Host " SEMUA GERBANG VERIFIKASI HIJAU - LUCA EVERLASTING!" -ForegroundColor Green
Write-Host "====================================================" -ForegroundColor Green