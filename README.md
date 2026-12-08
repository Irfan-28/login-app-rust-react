# Login App — Rust + React

A simple login page. Actix Web backend, React 19 + Vite frontend, credentials
held in a plain `.txt` file — no database.

**Repository:** <https://github.com/Irfan-28/login-app-rust-react>

```bash
git clone https://github.com/Irfan-28/login-app-rust-react.git
cd login-app-rust-react
```

```
login-app-rust-react/
├── backend/    Actix Web  → http://localhost:7000
└── frontend/   React 19   → http://localhost:5174
```

## Credentials file

`backend/credentials.txt` — one entry per line, `email:password`:

```
# comments and blank lines are ignored
admin@example.com:admin@123
john.doe@example.com:john@123
jane@example.com:jane@123
```

The file is re-read on **every login**, so you can add or change a user and
the change takes effect immediately — no restart needed. Emails match
case-insensitively, and a UTF-8 BOM from an editor is tolerated.

Seeded accounts:

| Email                | Password  |
|----------------------|-----------|
| admin@example.com    | admin@123 |
| john.doe@example.com | john@123  |
| jane@example.com     | jane@123  |

## Run it

**1. Backend** (Rust + MinGW — see "Toolchain" below)

```powershell
cd backend
$env:Path = "$env:USERPROFILE\w64devkit\w64devkit\bin;$env:USERPROFILE\.cargo\bin;$env:Path"
cargo run --release
```

**2. Frontend** (needs Node)

```powershell
cd frontend
npm install
npm run dev
```

Then open <http://localhost:5174>, enter any seeded email/password and click
**Login**. A green card with *Login Successful* appears on success; a red
message appears for bad credentials.

## Toolchain

Rust was installed with rustup using the **GNU** target rather than the default
MSVC one, because this machine has no C/C++ linker:

- `link.exe` — absent (no Visual Studio or Build Tools installed)
- `gcc` / `clang` — absent

What is installed instead:

| Component                    | Location                                             |
|------------------------------|------------------------------------------------------|
| rustup + Rust 1.100.1        | `%USERPROFILE%\.cargo`                               |
| Default toolchain            | `stable-x86_64-pc-windows-gnu`                       |
| MinGW-w64 (gcc 16.2.0)       | `%USERPROFILE%\w64devkit\w64devkit\bin`              |

`w64devkit\bin` must be on `PATH` **before** `cargo` runs, or the build fails
with a linker-not-found error.

**One local fix was required:** this GCC build ships `libgcc.a` but no
`libgcc_eh.a`, and Rust's GNU target links with `-lgcc_eh`, so the build failed
with `cannot find -lgcc_eh`. An **empty archive** was created to satisfy it:

```powershell
cd "$env:USERPROFILE\w64devkit\w64devkit\lib\gcc\x86_64-w64-mingw32\16.2.0"
ar rcs libgcc_eh.a      # exception handling already lives in libgcc.a
```

If w64devkit is ever reinstalled, this step must be repeated.

### Disk space

This machine is short on disk, which shaped the setup:

- `D:` has only **0.37 GB** free, so build artifacts cannot live there.
  `backend/.cargo/config.toml` redirects `target-dir` to
  `C:\Users\Techtez\.cargo\login3-target`.
- `C:` had 2.49 GB free, which is why VS Build Tools (6.71 GB) was impossible
  and MinGW-w64 was used instead.
- The unused MSVC Rust toolchain was uninstalled to reclaim ~0.7 GB.
- `actix-web` is built with `default-features = false` to drop the zstd /
  brotli / gzip compression crates. Response compression is pointless for a
  localhost login API, and this roughly halves the build size.

If the build fails with `os error 112` (no space left on device), free space on
`C:` and retry — `cargo clean` removes the target directory first.

## API

`POST http://localhost:7000/api/login`

```json
{ "email": "admin@example.com", "password": "admin@123" }
```

- `200` → `{ "success": true,  "message": "Login successful", "email": "..." }`
- `401` → `{ "success": false, "message": "Invalid email or password", "email": null }`

`GET http://localhost:7000/api/health` → `{ "status": "UP" }`

## Notes

- **Port 7000, not 3000 or 8000** — both are already in use on this machine.
  Change `PORT` in `backend/src/main.rs` and `API_URL` in
  `frontend/src/App.jsx` together if you want a different one.
- CORS allows all origins for local development. Tighten the `Cors` builder
  in `backend/src/main.rs` before deploying anywhere shared.
- Passwords are stored in plain text, which only makes sense for this kind of
  demo. Real applications must hash passwords (bcrypt/argon2) and store them
  in a database.
