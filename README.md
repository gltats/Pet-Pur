# 🐾 Pet&Pur

*Find your purrfect match!*

We're building **Pet&Pur**, a pet-friendly dating web application that brings people together through romantic compatibility, shared interests, and their love for animals.

As part of the **42 Matcha project**, we want to explore a more inclusive and personalised approach to online dating. Our goal is to create a platform where people can find meaningful connections while considering not only their romantic preferences but also their lifestyles, pets, allergies, and animal-related dealbreakers.

We believe that finding the right match goes beyond two people getting along — their furry (or not-so-furry) companions matter too!

## 🛠️ Tech Stack

We're planning to build Pet&Pur using the following technologies:

| Component | Technology |
|---|---|
| Frontend | React (planned) |
| Backend | Rust, Axum & Tokio |
| Database | PostgreSQL (planned) |
| Web Server | Caddy |
| Containerisation | Docker & Docker Compose |
| Version Control | Git & GitHub |
| CI/CD | GitHub Actions |

## 🏗️ Current Architecture

```mermaid
flowchart TD
    A[Browser / Client] -->|HTTPS :8443| B

    subgraph Docker Network
        B[Caddy Reverse Proxy]
        B -->|/| C[Static HTML]
        B -->|/api/*| D[Rust Backend]
        D -->|SQLx :5432| E[(PostgreSQL 17)]
        E --- F[(postgres_data)]
    end
```

Caddy is the application's public entry point.

The Rust backend listens internally on port 3000 and communicates with PostgreSQL through Docker's internal network using SQLx and an asynchronous connection pool.

PostgreSQL listens internally on port 5432, with database data persisted through the `postgres_data` named volume.

Neither the Rust backend nor PostgreSQL exposes its ports directly to the host machine. All public application requests are handled through Caddy.

## 📋 Prerequisites

Before getting started, we'll need:

- Git
- Docker and Docker Compose
- Rust and Cargo (for local backend development)
- Node.js and npm (for local frontend development)

## 🚀 Getting Started

### 1. Clone the repository

```bash
git clone https://github.com/gltats/Pet-Pur.git
cd Pet-Pur
```

### 2. Environment configuration

Before starting Pet&Pur, create a local environment configuration file from the provided template:

```bash
cp .env.example .env
```

#### Environment variables

| Variable | Description |
|---|---|
| `POSTGRES_USER` | PostgreSQL username |
| `POSTGRES_DB` | PostgreSQL database name |
| `DATABASE_MAX_CONNECTIONS` | Maximum number of database connections in the backend connection pool (1–100) |

The backend validates its database configuration during startup and exits if any required configuration is missing or invalid.

#### Database secrets

We use Docker secrets to manage database credentials instead of storing passwords directly in environment variables.

Before starting the application for the first time, generate a local database password:

```bash
mkdir -p secrets
chmod 700 secrets
openssl rand -hex 32 > secrets/postgres_password.txt
chmod 600 secrets/postgres_password.txt
```

Docker Compose makes the password available to both PostgreSQL and the Rust backend through `/run/secrets/postgres_password`.

Both `.env` and the `secrets/` directory are excluded from version control. Each developer should generate and maintain their own local credentials.

Do not regenerate the password for an existing PostgreSQL database without updating its credentials accordingly.

### 3. Start Pet&Pur with Docker Compose

Our application currently consists of three services:

- **Caddy:** Web server and reverse proxy responsible for HTTPS, certificate management and request routing.
- **Backend:** Rust application using Axum as its web framework, Tokio as its asynchronous runtime and SQLx for database connectivity.
- **PostgreSQL:** Relational database responsible for persistent application data.

All three services run in separate Docker containers and communicate through Docker's internal network. Only Caddy exposes ports to the host machine.

Docker Compose manages service configuration, networking, persistent volumes, secrets and startup dependencies.

PostgreSQL includes a health check, and the backend waits for PostgreSQL to become healthy before starting. The backend then establishes its database connection pool before accepting HTTP requests.

#### Start the application

From the project root, validate our Docker Compose configuration and start the services:

```bash
docker compose config -q
docker compose up -d --build
```

Once running, our test page is available at:

**https://localhost:8443**

When opening the page for the first time, your browser may display a certificate warning. This happens because Caddy's local certificate authority isn't automatically trusted by your operating system.

Follow the instructions below to configure certificate trust.

#### Configure HTTPS certificate trust (macOS)

Caddy automatically generates a local certificate authority (CA) to secure `localhost`. However, because Caddy runs inside Docker, macOS doesn't automatically trust it.

Each developer must configure certificate trust on their own computer.

**1. Export the root certificate**

With Caddy running, execute the following command from the project root:

```bash
docker compose cp caddy:/data/caddy/pki/authorities/local/root.crt ./caddy/root.crt
```

This copies Caddy's public root certificate from the container to `caddy/root.crt` on your computer.

**2. Import the certificate into macOS**

- Open **Keychain Access**.
- Select the **System** keychain.
- Import the `caddy/root.crt` file.
- Locate the imported Caddy certificate and double-click it.
- Expand the **Trust** section.
- Set **When using this certificate** to **Always Trust**.
- Close the window and authenticate if prompted.

Only trust the certificate generated by your own local Caddy instance.

**3. Verify the HTTPS connection**

Once the certificate is trusted, run:

```bash
curl https://localhost:8443
```

If everything is configured correctly, we'll receive the HTML content of our test page without certificate verification errors.

We should also be able to open **https://localhost:8443** in our browser without a certificate warning.

**Linux (Ubuntu):** We'll document the certificate trust procedure once we've tested our setup on Ubuntu.

#### Verify the backend and database connections

Our backend provides two independent health-check endpoints.

| Endpoint | Purpose |
|---|---|
| `/api/health` | Liveness: verifies that the Rust backend is running and responsive |
| `/api/readiness` | Readiness: verifies that the backend can communicate with PostgreSQL |

**Liveness check**

```bash
curl -i https://localhost:8443/api/health
```

Expected response: HTTP `200 OK`

```text
Pet&Pur backend is running!
```

**Readiness check**

```bash
curl -i https://localhost:8443/api/readiness
```

Expected response when PostgreSQL is available: HTTP `200 OK`

```text
Database connection is healthy.
```

Expected response when the database check fails: HTTP `503 Service Unavailable`

```text
Database connection is unhealthy.
```

The separation between liveness and readiness allows us to distinguish application failures from database availability issues.

#### Troubleshooting

If Caddy doesn't start or our page isn't accessible, we can check the status of our containers and inspect Caddy's logs:

```bash
docker compose ps
docker compose logs caddy
docker compose logs backend
docker compose logs postgres
```

**Certificate storage and security**

We use a Docker named volume (`caddy_data`) to preserve Caddy's certificate authority and TLS data between container recreations.

Locally generated certificates and private keys should remain outside version control. Each developer should use their own local certificate authority rather than sharing private CA keys.

**Testing HTTPS without certificate trust**

If we prefer to test the application without configuring certificate trust on our computer, we can use:

```bash
curl -k https://localhost:8443
```

The `-k` option skips certificate verification while keeping the HTTPS connection encrypted.

This is useful for quick local testing, but it does not verify the server's identity and should not be used as a permanent solution.

To access the application through a browser without certificate warnings, we'll still need to configure certificate trust as described above.

#### Stop the application

To stop and remove our running containers:

```bash
docker compose down
```

Our Docker named volumes are preserved by default:

| Volume | Purpose |
|---|---|
| `caddy_data` | Preserves Caddy's certificate authority and TLS data |
| `postgres_data` | Preserves PostgreSQL database data |

This allows both services to retain their data between container recreations.

Avoid using `docker compose down -v` unless you intentionally want to delete the stored database data and Caddy certificates.

## 🗄️ Database & Backend Architecture

We use PostgreSQL 17 as our relational database and SQLx for asynchronous database communication.

### Connection pooling

Rather than establishing a new database connection for every incoming request, our backend maintains a shared connection pool.

The pool is initialised during application startup and made available to HTTP handlers through Axum's shared application state.

The maximum number of connections is configurable through `DATABASE_MAX_CONNECTIONS`, allowing us to adjust database resource usage without modifying the application code.

### Backend structure

We separate backend responsibilities into dedicated Rust modules to maintain a modular and maintainable architecture.

```text
backend/
├── src/
│   ├── main.rs       # Application startup, routing and shared state
│   ├── config.rs     # Configuration validation and secret loading
│   ├── db.rs         # Database connectivity and connection pooling
│   └── logging.rs    # Structured logging configuration
├── Cargo.toml
├── Cargo.lock
├── Dockerfile
└── .dockerignore
```

### Error handling

Our backend follows a fail-fast approach during startup. Invalid configuration, logging initialisation failures or unsuccessful initial database connections prevent the application from starting.

Runtime database failures are handled without exposing internal error details through public API responses.

## 📝 Logging & Observability

We use `tracing` and `tracing-subscriber` to provide structured and configurable logging throughout our Rust backend.

### Logging levels

| Level | Purpose |
|---|---|
| `ERROR` | Critical failures and unsuccessful operations |
| `WARN` | Unexpected conditions and operational events requiring attention |
| `INFO` | General application and lifecycle information |
| `DEBUG` | Detailed development and troubleshooting information |
| `TRACE` | Highly detailed diagnostic information |

The default logging level is `warn`. The application supports configuration through the `RUST_LOG` environment variable and rejects invalid logging filters during startup.

### Database availability monitoring

Our readiness handler uses thread-safe shared state to track changes in database availability.

Rather than logging every readiness request, we log availability transitions:

- **ERROR:** The database becomes unavailable.
- **WARN:** The database connection recovers.
- Repeated checks reporting the same status do not generate additional transition logs.

This helps prevent excessive logging during prolonged database outages.

Availability is evaluated when readiness requests are received rather than through continuous background monitoring.

### Accessing logs

Backend logs are accessible through Docker Compose:

```bash
docker compose logs backend
```

To follow logs in real time:

```bash
docker compose logs -f backend
```

## 🌿 GitHub Workflow

To keep our development organised and maintain code quality, we've decided to follow a **branch-based workflow with pull requests**.

Our `main` branch is protected, meaning we won't push changes directly to it.

### Branch Naming

We'll use descriptive branch names following this convention:

```text
type/short-description
```

Examples:

```text
feat/user-authentication
fix/login-validation
chore/project-setup
ci/github-actions
docs/update-readme
```

### Conventional Commits

We'll follow the [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) specification to keep our commit history clear and consistent.

**Format:**

```text
type(scope): short description
```

| Type | Purpose |
|---|---|
| `feat` | Introduce a new feature |
| `fix` | Fix a bug |
| `chore` | Maintenance or project setup |
| `ci` | GitHub Actions and CI configuration |
| `build` | Build system, Docker, or dependencies |
| `docs` | Documentation changes |
| `refactor` | Improve code without changing behaviour |
| `style` | Code formatting (not UI styling) |
| `test` | Add or update tests |
| `perf` | Performance improvements |

Examples:

```bash
git commit -m "feat(auth): add user registration"
git commit -m "fix(api): handle invalid requests"
git commit -m "ci: configure automated linting"
```

### Pull Requests

We've established the following process:

1. We'll create a new branch from the latest `main`.
2. We'll commit our changes following Conventional Commits.
3. We'll open a pull request for review.
4. We'll ensure that all required automated checks pass.
5. We'll review each other's code and require one approval before merging.
6. We'll resolve review discussions before merging.
7. We'll use **Squash and Merge** to maintain a clean commit history.

## ✅ Code Quality & Linting

We want to maintain consistent coding standards throughout Pet&Pur. We'll use automated formatting, static analysis, testing, and build validation to help us catch problems early.

| Component | Tool | Purpose |
|---|---|---|
| Rust | rustfmt | Check consistent code formatting |
| Rust | Clippy | Detect suspicious or unnecessarily complex code patterns |
| Rust | Cargo Test | Run automated tests |
| React | ESLint | Detect code quality issues |
| React | Build check | Verify the frontend builds successfully |
| Caddy | Caddy validation | Validate the web server configuration |
| Docker | Docker Compose | Validate our service configuration |

### Local Checks

**Rust**:

```bash "
cd backend
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
```

**React** (once the frontend is initialised):

```bash "
cd frontend
npm run lint
npm run build
```

**Docker Compose:**

```bash "
docker compose config -q
```

**Caddy:**

```bash "
docker compose exec caddy caddy validate --config /etc/caddy/Caddyfile
```

### GitHub Actions

We use GitHub Actions to run automated checks whenever we open or update a pull request targeting `main`.

Our workflow will expand as the frontend, backend, and database are implemented. Once configured as required status checks, these validations will help prevent changes that fail our quality standards from being merged.

## 🤖 AI-Assisted Development

We're also incorporating AI-assisted development and code reviews into our workflow.

We'll maintain project-specific guidelines in:

- `.github/copilot-instructions.md` — GitHub Copilot instructions.
- `AGENTS.md` — General instructions for compatible AI coding agents.

We'll use AI tools to support our development process, but we'll remain responsible for understanding, testing, and reviewing the code we contribute.

## 🔒 Security & Privacy

As we're building a dating application that handles personal information, we want to prioritise security and privacy from the beginning.

We'll aim to:

- Protect credentials and sensitive information.
- Validate user inputs and file uploads.
- Prevent common security vulnerabilities.
- Implement secure authentication and authorisation.
- Restrict database access to authorised services.
- Respect GDPR requirements and users' privacy.

### Current security measures

- HTTPS through Caddy with locally generated TLS certificates.
- Database credentials managed through Docker secrets.
- Local environment files, secrets and generated certificates excluded from version control.
- Backend and database ports not directly exposed to the host machine.
- Configuration validation during application startup.
- Generic public database error responses, with diagnostic details logged internally.

## 📌 Project Status

## 📌 Project Status

**Current phase:** Infrastructure setup and backend development.

We're building the foundations of Pet&Pur before implementing its core dating features.

**Completed:**

- Repository structure and GitHub development workflow.
- Initial GitHub Actions configuration.
- Docker Compose setup.
- Caddy web server serving a static HTML page.
- Local HTTPS with TLS certificate management.
- Rust backend initialised with Axum and Tokio.
- Backend containerisation.
- Internal Docker networking.
- Reverse proxy routing for API requests.
- PostgreSQL containerisation and persistent storage.
- Database credential management through Docker secrets.
- Database configuration loading and validation.
- SQLx asynchronous connection pooling.
- Shared application state through Axum.
- Independent liveness and readiness endpoints.
- Structured logging and configurable logging levels.
- Thread-safe database availability tracking.
- Database outage and recovery logging implementation.

**Next steps:**

- Validate backend-to-database communication at runtime.
- Test database outage and recovery behaviour.
- Configure logging verbosity through Docker Compose.
- Update GitHub Actions for database configuration and secrets.
- Introduce dedicated Docker networks to further restrict database access.
- Implement database migrations.
- Expand automated tests and integration checks.
- Set up the React frontend.
- Configure frontend routing through Caddy.
- Implement user registration and authentication.

We'll continue updating our documentation as Pet&Pur takes shape.