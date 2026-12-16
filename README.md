# Rust in Peace

A distributed workflow orchestrator written in Rust, with a native desktop GUI,
a central scheduler and TCP-connected execution agents.

## Problem and main features

The project coordinates scripts whose execution depends on schedules and other
tasks. Workflows are modeled as directed graphs; the backend manages their state
and assigns work to registered agents using round-robin scheduling.

- Workflow and task management, dependency visualization and execution controls.
- Agent registration, status tracking, task execution and collected logs.
- Central SQLite persistence and a graphical administration interface.
- TCP communication with TLS, plus Docker Compose for the backend and two agents.

## Architecture and technical decisions

```text
egui/eframe desktop client -- TLS/TCP --> Rust backend + scheduler + SQLite
                                           |          |
                                        agent 1    agent 2
                                           |          |
                                       shell scripts/tasks
```

The backend owns persistence and scheduling. Agents execute scripts separately
from the UI. SQLite keeps the academic setup self-contained; the GUI uses
`petgraph` for graph-related functionality. The code retains the original
academic design. Its clients accept self-signed certificates and user passwords
are stored by the original application model: run it as a local demonstration,
not as a production identity or multi-tenant service.

## Stack and structure

Rust (edition 2024), Tokio, Serde, rusqlite/SQLite, native-tls, egui/eframe,
petgraph, Bash and Docker Compose.

```text
src/                  backend, scheduler, handlers, repositories and domain models
agente/               execution agent and its tests
frontend/             native desktop UI and assets
tests/                backend integration tests
scripts/setup_dev.py  fresh local TLS identities and random credentials
scripts/load-env.ps1  process-local environment loader for native Windows runs
docker-compose.yml    backend plus two execution agents
Cargo.lock            reproducible workspace dependency resolution
```

## Installation and fresh local configuration

Install a recent stable Rust toolchain, Python 3 and OpenSSL. Docker Compose is
recommended for the backend/agents; Linux/Bash is needed for the supplied tasks.
Native Rust builds need the platform C/C++ toolchain and OpenSSL development
libraries on Linux. From the repository root:

```bash
python scripts/setup_dev.py
docker compose up -d --build
cd frontend
cargo run
```

On Windows, the setup command also accepts `--openssl "E:/path/to/openssl.exe"`.
The script generates fresh, distinct self-signed identities for backend and agent,
and writes random passwords to the ignored `.env`. It refuses to overwrite local
configuration. The initial app username is `root`; obtain its password from your
local `BOOTSTRAP_ADMIN_PASSWORD` value. No original keys or databases are included.

Certificates are mounted read-only into the containers, rather than embedded in
images. SQLite data is stored in the Compose volume. The desktop GUI is launched
separately. Inspect status with `docker compose ps`, view logs with
`docker compose logs -f`, and stop the stack with `docker compose down`.

For native backend/agent execution, load the generated `.env` into each process
first. In PowerShell, dot-source `. ./scripts/load-env.ps1`, then run
`cargo run --bin workestor-server` from the root. For a native agent, first change `backend_ip` in
`agente/config.json` from `backend` (the Docker service name) to `127.0.0.1`,
then run `cargo run -p agente` from
`agente/` in another terminal. Review `src/config.json`, `agente/config.json` and
the GUI endpoint in `frontend/src/definition.rs` for your local topology.

## Testing

```bash
# Use a test-only value, not any production password.
BOOTSTRAP_ADMIN_PASSWORD=test-only cargo test --workspace --locked
```

PowerShell equivalent: `$env:BOOTSTRAP_ADMIN_PASSWORD='test-only'`, then
`cargo test --workspace --locked`. Tests cover backend/domain behavior and agent
serialization/execution. Shell execution tests need a compatible Bash environment.
The existing GitHub Actions workflow builds, tests and runs Clippy; validation
results for this snapshot are recorded separately in the publication report.

## Academic context and team contributions

Collaborative project for Taller de Programación, FIUBA (Universidad de Buenos
Aires). Team: Martino De Ninis, Ignacio Orona, Agustín Sauer and Daniela Gómez.
The upstream repository records the team's individual commits:
https://github.com/taller-1-fiuba-rust/26C1-Rust-in-Peace

This portfolio snapshot consolidates the team's work. Its fresh Git history does
not establish exclusive authorship of any component. Snapshot preparation adds
credential-free setup, dependency lockfiles and this documentation; the original
repository remains the reference for contribution attribution.
