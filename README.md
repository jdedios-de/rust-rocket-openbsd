# OpenBSD Rocket Server --- Complete Command Reference

This document records the commands, configuration files, deployment
procedures, database integration, logging setup, testing procedures, and
Git backup configuration used to build and maintain the Rocket web
server.

------------------------------------------------------------------------

## 1. Server and application details

  Setting                       Configuration
  ----------------------------- -----------------------------------------
  Operating system              OpenBSD
  Hostname                      `openbsd.home.arpa`
  Server IP                     `192.168.64.2`
  Server user                   `jdedios`
  Rocket project directory      `/home/jdedios/webserver/rocket-server`
  Rocket listening address      `127.0.0.1:8000`
  HTTPS address                 `https://openbsd.home.arpa:8443`
  Rocket service                `rocket`
  Rocket service account        `_rocket`
  Installed executable          `/usr/local/bin/rocket-server`
  PostgreSQL version            18.6
  PostgreSQL database           `rocket_db`
  PostgreSQL application role   `rocket_app`
  PostgreSQL address            `127.0.0.1:5432`
  PostgreSQL environment file   `/etc/rocket/rocket.env`

### Application architecture

The application uses the following arrangement:

-   Rocket handles HTTP requests on `127.0.0.1:8000`.
-   relayd provides HTTPS access on port `8443`.
-   PostgreSQL runs locally and accepts connections on `127.0.0.1:5432`.
-   SQLx connects the Rust application to PostgreSQL.
-   The Rocket service runs under the dedicated `_rocket` account.
-   PostgreSQL credentials are loaded from `/etc/rocket/rocket.env`.

------------------------------------------------------------------------

## 2. Build the Rust application (OpenBSD)

Navigate to the project:

``` sh
cd /home/jdedios/webserver/rocket-server
```

Check the Rust application:

``` sh
cargo check
```

Build the production executable:

``` sh
cargo build --release
```

The release executable is generated at:

``` text
target/release/rocket-server
```

Install the executable:

``` sh
doas install -o root -g wheel -m 755 target/release/rocket-server /usr/local/bin/rocket-server
```

The installed executable is:

``` text
/usr/local/bin/rocket-server
```

### Previous executable backup

A pre-PostgreSQL executable backup was created at:

``` text
/usr/local/bin/rocket-server.pre-postgres
```

The original Rust source backup is:

``` text
src/main.rs.pre-postgres
```

------------------------------------------------------------------------

## 3. Rocket application configuration

### Project configuration: `Rocket.toml`

Location:

``` text
/home/jdedios/webserver/rocket-server/Rocket.toml
```

Contents:

``` toml
[default]
address = "127.0.0.1"
port = 8000
workers = 4
```

### System configuration: `/etc/rocket/Rocket.toml`

The deployed system configuration was recorded as:

``` toml
[default]
address = "127.0.0.1"
port = 8000
workers = 4
log_level = "info"
cli_colors = false
log_format = "pretty"
```

The system configuration is kept in `/etc/rocket`, separate from the
Rust project directory.

------------------------------------------------------------------------

## 4. Install and manage the Rocket service (OpenBSD)

Enable Rocket at boot:

``` sh
doas rcctl enable rocket
```

Check service status:

``` sh
doas rcctl check rocket
```

Restart Rocket after configuration or binary changes:

``` sh
doas rcctl restart rocket
```

Other useful service commands:

``` sh
doas rcctl start rocket
doas rcctl stop rocket
doas rcctl ls started
doas rcctl ls failed
```

### Rocket service script

Location:

``` text
/etc/rc.d/rocket
```

Contents:

``` ksh
#!/bin/ksh
daemon="/usr/local/bin/rocket-server"
daemon_user="_rocket"
daemon_execdir="/etc/rocket"
daemon_flags=""
. /etc/rc.d/rc.subr
rc_bg=YES
rc_reload=NO
rc_cmd "$1"
```

The service runs as `_rocket`, not as root.

------------------------------------------------------------------------

## 5. PostgreSQL database configuration

### Database details

  Setting              Value
  -------------------- ---------------
  PostgreSQL version   18.6
  Database             `rocket_db`
  Application role     `rocket_app`
  Host                 `127.0.0.1`
  Port                 `5432`
  Authentication       SCRAM-SHA-256
  Database access      Local only

The existing PostgreSQL data directory was preserved:

``` text
/var/postgresql/data
```

It was not reinitialized.

### Environment file

Location:

``` text
/etc/rocket/rocket.env
```

The file contains:

``` text
PGHOST=127.0.0.1
PGPORT=5432
PGUSER=rocket_app
PGDATABASE=rocket_db
PGPASSWORD=<PRIVATE_PASSWORD>
```

The actual password must remain private.

Permissions:

``` sh
doas chown root:_rocket /etc/rocket/rocket.env
doas chmod 640 /etc/rocket/rocket.env
```

The environment file is readable by root and the `_rocket` group.

**Security requirements:**

-   Never commit `rocket.env` to Git.
-   Never put the PostgreSQL password in Rust source code.
-   Never upload the environment file to GitHub.
-   Never include it in a public or private source-code repository.

### Rust database integration

The application uses:

-   SQLx 0.9.1
-   PostgreSQL support
-   Tokio runtime
-   `tls-none`
-   dotenvy 0.15.7
-   Rocket 0.6.0-rc.1

The Rocket startup fairing:

1.  Loads `/etc/rocket/rocket.env`.
2.  Reads the PostgreSQL connection variables.
3.  Creates a PostgreSQL connection pool.
4.  Manages the pool through Rocket state.
5.  Aborts startup if the database connection fails.

### Database health endpoint

The application includes:

``` text
/db-health
```

It executes:

``` sql
SELECT 1;
```

A successful response is:

``` text
HTTP/1.1 200 OK

OK
```

------------------------------------------------------------------------

## 6. Test Rocket locally (OpenBSD)

Test the home page:

``` sh
curl -i http://127.0.0.1:8000/
```

Test the health endpoint, if configured:

``` sh
curl -i http://127.0.0.1:8000/health
```

Test the PostgreSQL health endpoint:

``` sh
curl -i http://127.0.0.1:8000/db-health
```

Expected database health response:

``` text
HTTP/1.1 200 OK
OK
```

The `/db-health` endpoint was successfully tested on the server.

------------------------------------------------------------------------

## 7. HTTPS and certificate verification

### Certificate files

Public certificate:

``` text
/etc/ssl/openbsd.home.arpa.crt
```

Private key:

``` text
/etc/ssl/private/openbsd.home.arpa.key
```

The private key must remain restricted to root.

### Verify certificate (Mac)

``` sh
security verify-cert \
  -c ~/Downloads/openbsd.home.arpa.crt \
  -p ssl \
  -n openbsd.home.arpa
```

Expected result:

``` text
certificate verification successful.
```

### Test HTTPS from Mac

``` sh
curl -v https://openbsd.home.arpa:8443/health
```

Test the PostgreSQL health endpoint:

``` sh
curl -i https://openbsd.home.arpa:8443/db-health
```

Expected response:

``` text
HTTP/1.1 200 OK
OK
```

The PostgreSQL health endpoint was successfully tested from the Mac over
HTTPS.

------------------------------------------------------------------------

## 8. System logging (OpenBSD)

### Rocket logging configuration

File:

``` text
/etc/rc.conf.local
```

Recorded contents:

``` sh
pkg_scripts=smbd tailscaled rocket
rocket_logger=daemon.info
```

OpenBSD recommends using `rcctl` or `/etc/rc.conf.local` for local
service configuration rather than editing `/etc/rc.conf` directly.

### Syslog configuration

File:

``` text
/etc/syslog.conf
```

Rocket logging rules:

``` text
daemon.info                      /var/log/daemon

!rocket
daemon.info    /var/log/rocket.log
```

Reload syslog after editing:

``` sh
doas rcctl reload syslogd
```

### Test Rocket logging

First test:

``` sh
logger -p daemon.info -t rocket "ROCKET_LOG_TEST"
```

Second test:

``` sh
logger -p daemon.info -t rocket "Testing Rocket logging"
```

Inspect the Rocket log:

``` sh
doas tail -20 /var/log/rocket.log
```

Follow the log continuously:

``` sh
doas tail -f /var/log/rocket.log
```

Stop following the log with:

``` text
Ctrl+C
```

### Log rotation

File:

``` text
/etc/newsyslog.conf
```

Rocket log rotation entry:

``` text
/var/log/rocket.log    600:wheel    600    7    1024    *    Z
```

Validate configuration without actually rotating logs:

``` sh
doas newsyslog -n -v
```

------------------------------------------------------------------------

## 9. Important system configuration files

The following files are part of the server configuration:

  File                                       Purpose
  ------------------------------------------ ----------------------------------
  `/etc/rocket/Rocket.toml`                  Rocket application configuration
  `/etc/rc.d/rocket`                         Rocket service startup script
  `/etc/rc.conf.local`                       Local service configuration
  `/etc/syslog.conf`                         System logging rules
  `/etc/newsyslog.conf`                      Log rotation
  `/etc/relayd.conf`                         HTTPS relay configuration
  `/etc/pf.conf`                             Packet filter configuration
  `/etc/ssl/openbsd.home.arpa.crt`           Public TLS certificate
  `/etc/ssl/private/openbsd.home.arpa.key`   Private TLS key
  `/etc/rocket/rocket.env`                   PostgreSQL credentials

**Backup exclusions:**

Do not add the following to a normal source-code Git repository:

``` text
/etc/rocket/rocket.env
/etc/ssl/private/openbsd.home.arpa.key
```

Review certificates and any other sensitive configuration before
deciding whether they belong in a backup.

------------------------------------------------------------------------

# PART TWO --- GIT BACKUP CONFIGURATION

## 10. Install and verify Git

Check Git version:

``` sh
git --version
```

Installed version:

``` text
git version 2.55.0
```

## 11. Rust project Git repository

Project directory:

``` text
/home/jdedios/webserver/rocket-server
```

Navigate to it:

``` sh
cd /home/jdedios/webserver/rocket-server
```

Inspect files:

``` sh
ls -la
```

List tracked files:

``` sh
git ls-files
```

Check repository status:

``` sh
git status --short --branch
```

### `.gitignore`

Edit the file:

``` sh
vi .gitignore
```

Current intended exclusions:

``` gitignore
# Rust build output
/target/

# Environment files and secrets
.env
.env.*
*.env
!.env.example
!*.env.example

# Private keys and certificates
*.key
*.pem
*.p12
*.pfx
*.crt

# Database files and backups
*.sql
*.dump
*.backup

# Logs and temporary files
*.log
*.tmp
*.swp
*~

# macOS files
.DS_Store

# Editor settings
.idea/
.vscode/
```

The exclusions help prevent accidental commits of secrets, database
dumps, certificates, and build artifacts.

## 12. Inspect Rust source before committing

List source files:

``` sh
find src -type f -print
```

Search for potentially sensitive values:

``` sh
grep -nEi 'password|postgres://|postgresql://|secret|api_key|private_key' src/*.rs
```

The inspected Rust source contained references to `PGPASSWORD`, but no
hardcoded PostgreSQL password.

## 13. Stage Rust project files

The following files were explicitly staged:

``` sh
git add .gitignore Cargo.toml Cargo.lock Rocket.toml src/main.rs src/main.rs.pre-postgres
```

Inspect staged files:

``` sh
git status
```

Check staged changes:

``` sh
git diff --cached --check
```

The six committed files were:

``` text
.gitignore
Cargo.lock
Cargo.toml
Rocket.toml
src/main.rs
src/main.rs.pre-postgres
```

## 14. Configure Git identity

Configure the author name:

``` sh
git config user.name "jdedios"
```

Configure the email:

``` sh
git config user.email "jeromededios.de@proton.me"
```

Verify:

``` sh
git config user.name && git config user.email
```

Confirmed identity:

``` text
Jerome de Dios
jeromededios.de@proton.me
```

These settings are local to the project repository.

## 15. Create the initial Git commit

Command:

``` sh
git commit -m "Initial backup of Rocket PostgreSQL application"
```

Successful commit:

``` text
d2a549b
```

Commit description:

``` text
Initial backup of Rocket PostgreSQL application
```

Six files changed, with 2,958 insertions.

Verify the working tree:

``` sh
git status
```

Expected result:

``` text
On branch master
nothing to commit, working tree clean
```

------------------------------------------------------------------------

## 16. Configure GitHub remote

GitHub repository:

``` text
https://github.com/jdedios-de/rust-rocket-openbsd
```

Initial HTTPS remote:

``` sh
git remote add origin https://github.com/jdedios-de/rust-rocket-openbsd.git
```

Rename the branch:

``` sh
git branch -M main
```

Inspect remote:

``` sh
git remote -v
```

The HTTPS authentication attempt failed because GitHub rejected the
username/token credentials.

The repository was subsequently switched to SSH.

## 17. SSH authentication with GitHub

Inspect SSH directory:

``` sh
ls -la ~/.ssh
```

Existing private key:

``` text
~/.ssh/id_ed25519
```

Generate the matching public key:

``` sh
ssh-keygen -y -f ~/.ssh/id_ed25519 > ~/.ssh/id_ed25519.pub
```

Display the public key:

``` sh
cat ~/.ssh/id_ed25519.pub
```

The public key was added to:

``` text
GitHub → Settings → SSH and GPG keys
```

GitHub settings:

https://github.com/settings/keys

The private key must never be shared or uploaded.

Test authentication:

``` sh
ssh -T git@github.com
```

Successful response:

``` text
Hi jdedios-de! You've successfully authenticated, but GitHub does not provide shell access.
```

This confirms that SSH authentication works.

## 18. Change the Git remote to SSH

Set SSH remote:

``` sh
git remote set-url origin git@github.com:jdedios-de/rust-rocket-openbsd.git
```

Verify:

``` sh
git remote -v
```

Confirmed remote:

``` text
origin  git@github.com:jdedios-de/rust-rocket-openbsd.git (fetch)
origin  git@github.com:jdedios-de/rust-rocket-openbsd.git (push)
```

## 19. Attempt to push to GitHub

Push command:

``` sh
git push -u origin main
```

The push failed with:

``` text
fatal: the receiving end does not support this repository's hash algorithm
```

Check the local Git object format:

``` sh
git rev-parse --show-object-format
```

Confirmed local format:

``` text
sha1
```

SSH authentication is successful, and the remote URL is correctly
configured. The push problem remains unresolved.

Do not delete the local repository or its commit while investigating
this issue.

------------------------------------------------------------------------

## 20. Useful Git commands for regular maintenance

  Purpose                         Command
  ------------------------------- --------------------------------------
  Check repository status         `git status`
  Show recent commits             `git log --oneline`
  Show changed files              `git status --short`
  Stage one file                  `git add filename`
  Stage all non-ignored changes   `git add .`
  Commit changes                  `git commit -m "Description"`
  View commit history             `git log`
  Unstage a file                  `git restore --staged filename`
  Restore a modified file         `git restore filename`
  Push to GitHub                  `git push`
  Pull remote changes             `git pull`
  Show remote URLs                `git remote -v`
  Show current branch             `git branch --show-current`
  Show Git object format          `git rev-parse --show-object-format`

**Warning:** `git restore filename` can discard uncommitted changes.
Check status before using it.

------------------------------------------------------------------------

# PART THREE --- FUTURE BACKUP PLAN

## 21. Separate the application and system configuration repositories

Recommended repository arrangement:

### Repository 1 --- Rust application

GitHub:

``` text
jdedios-de/rust-rocket-openbsd
```

Contents:

``` text
.gitignore
Cargo.toml
Cargo.lock
Rocket.toml
src/
```

This repository preserves the Rust application and its project
configuration.

### Repository 2 --- OpenBSD system configuration

Proposed GitHub repository:

``` text
jdedios-de/openbsd-server-config
```

Potential contents:

``` text
etc/
├── rc.d/
│   └── rocket
├── rc.conf.local
├── relayd.conf
├── pf.conf
├── syslog.conf
├── newsyslog.conf
└── rocket/
    └── Rocket.toml
```

Only reviewed, non-secret configuration files should be included.

Do not include:

``` text
/etc/rocket/rocket.env
/etc/ssl/private/openbsd.home.arpa.key
```

The PostgreSQL password and private TLS key must remain outside Git.

## 22. Additional backup recommendation

A Git repository on the OpenBSD server is useful for version history,
but it does not protect against loss of the server's disk.

After the GitHub push issue is resolved, maintain:

1.  A local Git repository on OpenBSD.
2.  A private GitHub repository.
3.  An additional backup on another computer or external storage.

This gives the server source code and configuration more than one
recovery location.

------------------------------------------------------------------------

# CURRENT PROJECT STATUS

  Component                          Status
  ---------------------------------- -----------------------
  Rust application                   Working
  Release build                      Successful
  Rocket service                     Running
  PostgreSQL integration             Successful
  Database health endpoint           Successful
  HTTPS through relayd               Successful
  Certificate verification           Successful on Mac
  Rocket syslog logging              Configured
  Log rotation                       Configured
  Rust Git repository                Committed locally
  GitHub SSH authentication          Successful
  GitHub remote                      Configured
  GitHub push                        Pending investigation
  OpenBSD configuration Git backup   Not yet created

**Current local Rust commit:**

``` text
d2a549b
```

**Current Git branch:**

``` text
main
```

**Current GitHub SSH remote:**

``` text
git@github.com:jdedios-de/rust-rocket-openbsd.git
```

**Important:** The local Rust Git commit is safe. The GitHub push must
be resolved before considering the off-server application backup
complete.
