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

**1. Backend** (needs Rust — see "Toolchain" below)

```powershell
cd backend
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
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

Built with the default **MSVC** target:

| Component | Location |
|---|---|
| rustup + Rust | `%USERPROFILE%\.cargo` |
| Default toolchain | `stable-x86_64-pc-windows-msvc` |
| Visual Studio 2022 (C++ workload) | `C:\Program Files\Microsoft Visual Studio\2022\Community` |
| Windows SDK | `10.0.26100.0` |

`link.exe` sits under `VC\Tools\MSVC\<version>\bin\Hostx64\x64` and does **not**
need to be on `PATH` — rustc locates it through the Visual Studio installation.
Build artifacts go to the default `backend/target/`.

> **Build history.** This project was originally built against the
> `x86_64-pc-windows-gnu` target with a portable MinGW-w64 toolchain, because
> Visual Studio could not be installed at the time (`C:` had 2.49 GB free
> against the 6.71 GB it requires). That route needed three workarounds: an
> empty `libgcc_eh.a` archive to satisfy `-lgcc_eh`, a `target-dir` redirect
> onto `C:` because `D:` was full, and a slimmed `actix-web` using
> `default-features = false` to halve the build size. All three have since been
> reverted and MinGW-w64 uninstalled.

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
