# Learning plan — Vertical Slice 1 P1 Monitor in Rust

Gebaseerd op `docs/vertical-slice-1`.

Doel van vertical slice 1:

```text
P1-poort / testbestand
  -> raw telegram
  -> parser
  -> Measurement struct
  -> actuele status
  -> SQLite opslag
  -> CLI + HTTP uitlezen
```

De slice is klaar als:

1. De applicatie start met een P1-poort of testtelegram.
2. Eén geldig telegram wordt gelezen.
3. Belangrijke velden worden geparsed.
4. De meting wordt opgeslagen in SQLite.
5. `GET /status` geeft actuele waarden terug.
6. `GET /health` geeft OK terug.
7. Logs tonen duidelijk wat er gebeurt.

---

## 1. Onderdelen om het programma in Rust te bouwen

### 1.1 Rust-projectbasis — done

Nodig:

- `cargo new p1-monitor`
- projectstructuur
- modules
- error handling
- tests
- logging

Aanbevolen crates:

```toml
clap = { version = "4", features = ["derive"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
chrono = { version = "0.4", features = ["serde"] }
anyhow = "1"
thiserror = "2"
tracing = "0.1"
tracing-subscriber = "0.3"
tokio = { version = "1", features = ["full"] }
axum = "0.8"
rusqlite = { version = "0.32", features = ["bundled"] }
serialport = "4"
```

Eventueel later:

```toml
toml = "0.8"
config = "0.14"
```

### 1.2 Functionele bouwblokken

#### A. CLI

Minimale commando's:

```bash
p1-monitor parse-file examples/telegram.txt
p1-monitor run --file examples/telegram.txt
p1-monitor run --port /dev/ttyUSB0 --baudrate 115200
p1-monitor status
```

Voor slice 1 eerst starten met:

```bash
p1-monitor run --file examples/telegram.txt
```

Te leren Rust-onderdelen:

- `clap`
- enums voor subcommands
- argument parsing
- `Result<T, E>`

#### B. Measurement model

Voorbeeldstruct:

```rust
pub struct Measurement {
    pub meter_timestamp: Option<String>,
    pub electricity_import_t1_kwh: Option<f64>,
    pub electricity_import_t2_kwh: Option<f64>,
    pub electricity_export_t1_kwh: Option<f64>,
    pub electricity_export_t2_kwh: Option<f64>,
    pub power_import_kw: Option<f64>,
    pub power_export_kw: Option<f64>,
    pub gas_m3: Option<f64>,
}
```

Te leren:

- structs
- `Option<T>`
- ownership basics
- serialisatie met `serde`

#### C. Parser

Parser voor beperkte set OBIS-codes:

| Waarde | OBIS |
|---|---|
| DSMR-versie | `1-3:0.2.8` |
| timestamp | `0-0:1.0.0` |
| import T1 | `1-0:1.8.1` |
| import T2 | `1-0:1.8.2` |
| export T1 | `1-0:2.8.1` |
| export T2 | `1-0:2.8.2` |
| huidig verbruik | `1-0:1.7.0` |
| huidige teruglevering | `1-0:2.7.0` |
| gas | vaak `0-1:24.2.1` |

Te leren:

- string parsing
- `split`, `strip_prefix`
- eventueel later regex, maar eerst simpel houden
- unit tests

Belangrijk: begin met parser vanaf testbestand, niet meteen seriële poort.

#### D. Inputlaag

Twee inputs:

1. Testbestand:

```bash
examples/telegram.txt
```

2. Seriële P1-poort:

```bash
/dev/ttyUSB0
/dev/ttyAMA0
/dev/serial0
```

Typische instellingen:

- DSMR 5: `115200`, `8N1`
- oudere DSMR: `9600`, `7E1`

Te leren:

- files lezen
- blocking IO
- `serialport` crate
- telegram herkennen van `/` tot `!`

#### E. Actuele status in memory

Voorbeeldstruct:

```rust
pub struct AppStatus {
    pub last_measurement: Option<Measurement>,
    pub last_raw_telegram: Option<String>,
    pub parse_errors: u64,
    pub last_error: Option<String>,
    pub connection: String,
}
```

Te leren:

- gedeelde state
- `Arc<Mutex<T>>`
- later eventueel `tokio::sync::RwLock`

#### F. SQLite opslag

Minimale tabel:

```sql
measurements (
  id INTEGER PRIMARY KEY,
  received_at TEXT NOT NULL,
  meter_timestamp TEXT,
  electricity_import_t1_kwh REAL,
  electricity_import_t2_kwh REAL,
  electricity_export_t1_kwh REAL,
  electricity_export_t2_kwh REAL,
  power_import_kw REAL,
  power_export_kw REAL,
  gas_m3 REAL,
  raw_telegram TEXT
)
```

Te leren:

- SQLite basis
- connectie openen
- tabel initialiseren
- insert uitvoeren
- laatste meting ophalen

Aanbevolen voor slice 1: `rusqlite`, want simpel en sync.

#### G. HTTP API

Minimale endpoints:

```text
GET /health
GET /status
GET /measurements/latest
```

Met `axum`.

Te leren:

- async Rust basis
- `tokio`
- routes
- JSON response
- gedeelde applicatiestate

#### H. Logging

Met `tracing`.

Minimaal loggen:

- applicatie gestart
- telegram gelezen
- parse succesvol
- parsefout
- meting opgeslagen
- HTTP-server gestart

---

## 2. Onderdelen om het op de Raspberry Pi te krijgen

### Optie A — bouwen op de Raspberry Pi zelf

Dit is de simpelste route om te leren.

Op de Pi:

```bash
sudo apt update
sudo apt install -y git curl build-essential pkg-config libsqlite3-dev
curl https://sh.rustup.rs -sSf | sh
source ~/.cargo/env
```

Daarna:

```bash
git clone <jouw-repo-url>
cd rust-p1-monitor
cargo build --release
./target/release/p1-monitor run --port /dev/ttyUSB0
```

Voordelen:

- simpel
- geen cross-compilation gedoe
- handig tijdens leren

Nadelen:

- build duurt langer op de Pi

### Optie B — via `scp` binary kopiëren

Je bouwt lokaal en kopieert naar de Pi.

```bash
scp target/release/p1-monitor pi@raspberrypi.local:/home/pi/p1-monitor
ssh pi@raspberrypi.local
chmod +x ~/p1-monitor
./p1-monitor
```

Let op: dit werkt alleen direct als de binary voor de juiste architectuur is gebouwd.

Voor Raspberry Pi OS 64-bit is target meestal:

```bash
aarch64-unknown-linux-gnu
```

Voor 32-bit vaak:

```bash
armv7-unknown-linux-gnueabihf
```

### Optie C — Git pull + systemd service

Dit is uiteindelijk de nette lokale installatie.

Op de Pi:

```bash
git clone <repo>
cd rust-p1-monitor
cargo build --release
sudo cp target/release/p1-monitor /usr/local/bin/p1-monitor
```

Maak database/config directory:

```bash
sudo mkdir -p /var/lib/p1-monitor
sudo chown pi:pi /var/lib/p1-monitor
```

Voorbeeld systemd service:

```ini
[Unit]
Description=P1 Monitor
After=network.target

[Service]
ExecStart=/usr/local/bin/p1-monitor run --port /dev/ttyUSB0 --baudrate 115200 --db /var/lib/p1-monitor/p1.sqlite
Restart=always
User=pi
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target
```

Installeren:

```bash
sudo systemctl daemon-reload
sudo systemctl enable p1-monitor
sudo systemctl start p1-monitor
journalctl -u p1-monitor -f
```

Serial permissions:

```bash
sudo usermod -aG dialout pi
```

Daarna opnieuw inloggen.

---

## 3. Learning plan

## Fase 0 — Project skelet

Doel: Rust-project kunnen starten en draaien.

Leer:

- `cargo new`
- `cargo run`
- `cargo test`
- modules
- basic `Result`

Bouw:

```text
src/main.rs
src/cli.rs
src/model.rs
src/parser.rs
src/storage.rs
src/http.rs
src/input.rs
src/status.rs
```

Deliverable:

```bash
p1-monitor --help
```

## Fase 1 — Parser vanaf voorbeeldbestand — done

Doel: zonder hardware al waarde leveren.

Leer:

- file lezen
- strings parsen
- `Option<f64>`
- unit tests

Bouw:

```bash
p1-monitor parse-file examples/telegram.txt
```

Output als JSON:

```json
{
  "power_import_kw": 0.421,
  "gas_m3": 1234.567
}
```

Acceptatie:

- testtelegram wordt geparsed
- tests voor minimaal 5 OBIS-codes

## Fase 2 — Measurement model + actuele status — in progress

Doel: laatste succesvolle meting in memory bewaren.

Leer:

- structs
- ownership
- clone waar nodig
- `Arc<Mutex<_>>`

Bouw:

```bash
p1-monitor run --file examples/telegram.txt
```

Intern:

```text
file -> parser -> status
```

Acceptatie:

- app houdt laatste meting vast
- parse errors worden geteld

Voortgang:

- [x] `AppStatus` kan laatste succesvolle meting en raw telegram bewaren
- [x] parse errors worden geteld en laatste fout wordt bewaard
- [ ] `run --file examples/telegram.txt` koppelt file -> parser -> status

## Fase 3 — SQLite

Doel: iedere geldige meting opslaan.

Leer:

- SQLite
- `rusqlite`
- schema init
- insert/select

Bouw:

```bash
p1-monitor run --file examples/telegram.txt --db p1.sqlite
```

Acceptatie:

```bash
sqlite3 p1.sqlite "select * from measurements;"
```

laat de meting zien.

## Fase 4 — HTTP API

Doel: lokale status via HTTP.

Leer:

- `tokio`
- `axum`
- JSON responses
- shared state in handlers

Bouw:

```bash
p1-monitor run --file examples/telegram.txt --http 127.0.0.1:3000
```

Acceptatie:

```bash
curl http://127.0.0.1:3000/health
curl http://127.0.0.1:3000/status
curl http://127.0.0.1:3000/measurements/latest
```

## Fase 5 — Seriële P1 input

Doel: echte P1 telegrammen lezen.

Leer:

- Linux devices
- `/dev/ttyUSB0`
- baudrate
- `serialport`
- telegram boundaries `/` tot `!`

Bouw:

```bash
p1-monitor run --port /dev/ttyUSB0 --baudrate 115200
```

Acceptatie:

- raw telegram komt binnen
- parser werkt op echte data
- SQLite krijgt records
- HTTP toont actuele waarden

## Fase 6 — Raspberry Pi installatie

Doel: draaien als echte service.

Leer:

- SSH
- Git deploy
- Linux permissions
- systemd
- journald logs

Bouw:

```bash
sudo systemctl start p1-monitor
journalctl -u p1-monitor -f
```

Acceptatie:

- service start automatisch
- logs zichtbaar
- `/status` werkt lokaal op de Pi
- database groeit met metingen

---

## 4. Aanbevolen volgorde

1. `cargo new`
2. CLI met `parse-file`
3. parser + tests
4. `Measurement`
5. SQLite insert
6. HTTP `/health`
7. HTTP `/status`
8. HTTP `/measurements/latest`
9. seriële input
10. Raspberry Pi deploy via git
11. systemd service

Belangrijkste advies: begin niet met de P1-poort. Begin met `examples/telegram.txt`. Dan kun je het grootste deel van de slice bouwen zonder hardwareproblemen.
