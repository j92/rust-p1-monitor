# Design Document — P1 Monitor Tool in Rust

## 1. Doel van het systeem

De P1 monitor tool leest slimme-metergegevens uit via de P1-poort, verwerkt deze tot bruikbare meetwaarden en maakt ze lokaal beschikbaar voor monitoring en historische analyse.

Het systeem moet zelfstandig kunnen draaien, bijvoorbeeld op een Raspberry Pi of andere kleine Linux-machine, en geschikt zijn om langdurig als achtergrondproces actief te zijn.

De eerste versie richt zich op lokaal gebruik met SQLite-opslag en een lokale HTTP-interface. Het ontwerp moet ruimte houden voor latere integraties zoals MQTT, Prometheus, Home Assistant of andere opslagbackends.

## 2. Hoofdvorm van de applicatie

De tool wordt primair een command-line applicatie, maar moet ook geschikt zijn om als daemon/service te draaien.

### 2.1 CLI-gebruik

De gebruiker moet de tool handmatig kunnen starten vanaf de command line, bijvoorbeeld voor:

- eenmalig testen van de P1-verbinding
- bekijken van ontvangen telegrammen
- tonen van actuele meterwaarden
- valideren van configuratie
- initialiseren van opslag

### 2.2 Daemon-gebruik

De tool moet langdurig kunnen draaien als achtergrondproces.

In daemon-modus moet het systeem:

- automatisch verbinden met de P1-poort
- continu telegrammen uitlezen
- meetwaarden opslaan
- actuele status beschikbaar houden
- lokale HTTP-endpoints aanbieden
- fouten loggen
- herstellen van tijdelijke verbindingsproblemen

De applicatie moet dus niet alleen een interactieve CLI zijn, maar ook robuust genoeg zijn voor unattended gebruik.

## 3. Functionele onderdelen

### 3.1 P1-uitlezer

Het systeem moet verbinding maken met de P1-poort van de slimme meter en inkomende telegrammen ontvangen.

De P1-uitlezer is verantwoordelijk voor:

- openen van de seriële verbinding
- ontvangen van ruwe P1-data
- herkennen van complete telegrammen
- doorgeven van telegrammen aan de parser
- melden van verbindingsproblemen

De exacte seriële instellingen kunnen verschillen per meter/DSMR-versie en moeten configureerbaar zijn.

### 3.2 Telegram parser

De parser zet ruwe P1-telegrammen om naar gestructureerde meetwaarden.

De parser moet in ieder geval ondersteuning bieden voor:

- timestamp van de meter
- elektriciteitsverbruik totaal
- elektriciteitsteruglevering totaal
- elektriciteitsverbruik per tarief
- elektriciteitsteruglevering per tarief
- huidig stroomverbruik
- huidige teruglevering
- actief tarief
- gasmeterstand, indien aanwezig
- meteridentificatie, indien beschikbaar

Niet alle velden zijn verplicht. De parser moet dus goed kunnen omgaan met ontbrekende of onbekende velden.

### 3.3 Actuele status

Het systeem moet altijd de laatst succesvolle meting als actuele status beschikbaar houden.

Deze actuele status bevat bijvoorbeeld:

- tijdstip laatste telegram
- huidig elektriciteitsverbruik
- huidige teruglevering
- netto vermogen
- totale meterstanden
- gasmeterstand
- status van de P1-verbinding
- aantal parsefouten of laatste foutmelding

Deze status moet lokaal opvraagbaar zijn via CLI en HTTP.

### 3.4 Historische opslag

Meetgegevens moeten worden opgeslagen voor latere analyse.

Voor de eerste versie wordt SQLite gebruikt, omdat dit lokaal, eenvoudig en robuust is.

Het ontwerp moet opslag wel abstract houden, zodat later andere backends toegevoegd kunnen worden, zoals:

- PostgreSQL
- InfluxDB
- Prometheus remote write
- bestandsgebaseerde opslag
- geen opslag, alleen live monitoring

Functioneel betekent dit dat het systeem niet afhankelijk mag zijn van één specifieke opslagvorm. Opslag is een verwisselbaar onderdeel.

Voor versie 1 is SQLite de standaard.

### 3.5 Lokale HTTP-interface

De tool moet lokaal een HTTP-interface aanbieden.

In eerste instantie alleen op localhost, bijvoorbeeld voor gebruik door dashboards of scripts op dezelfde machine.

Mogelijke endpoints:

- actuele status
- laatste meting
- recente meetwaarden
- health check
- ruwe laatste telegram, optioneel
- applicatie-informatie zoals versie en uptime

De HTTP-interface hoeft in eerste instantie geen externe netwerktoegang, authenticatie of gebruikersbeheer te ondersteunen.

### 3.6 Logging en observability

Het systeem moet duidelijke logs produceren voor:

- starten en stoppen van de applicatie
- openen/sluiten van de P1-verbinding
- ontvangen telegrammen, optioneel
- parsefouten
- databasefouten
- herstel na verbindingsproblemen
- HTTP-server status

Omdat de tool als daemon draait, moeten logs bruikbaar zijn via bijvoorbeeld systemd/journald of standaard output.

### 3.7 Toekomstige integraties

Het ontwerp moet rekening houden met latere integraties, zonder deze direct te implementeren.

Mogelijke uitbreidingen:

- MQTT-publicatie
- Prometheus metrics endpoint
- Home Assistant discovery/integratie
- Grafana dashboards
- andere databases
- alerting op verbruik of teruglevering
- export naar CSV of JSON

Daarom moeten invoer, parsing, opslag en output logisch gescheiden blijven.

## 4. Lokale focus

Voor de eerste versie draait alles lokaal.

Dat betekent:

- P1-poort zit op dezelfde machine als de tool
- database staat lokaal
- HTTP-interface luistert standaard alleen op `localhost`
- geen cloudcomponenten
- geen remote beheer
- geen authenticatie in de eerste versie

Later kan netwerktoegang eventueel expliciet configureerbaar worden gemaakt.

## 5. DSMR-versie achterhalen

De DSMR-versie bepaalt onder andere het telegramformaat en de seriële instellingen van de P1-poort.

Je kunt je DSMR-versie meestal op een van deze manieren achterhalen:

### 5.1 Via het P1-telegram zelf

Een slimme meter stuurt ruwe teksttelegrammen uit. In zo’n telegram staat vaak een regel zoals:

```text
/ISK5\2M550T-1013
```

of velden zoals:

```text
1-3:0.2.8(50)
```

Bij DSMR 5.x betekent `1-3:0.2.8(50)` vaak protocolversie 5.0.

Voorbeelden:

```text
1-3:0.2.8(42)
```

kan wijzen op DSMR 4.2.

```text
1-3:0.2.8(50)
```

kan wijzen op DSMR 5.0.

Dus: de handigste eerste stap is een raw telegram uitlezen en daarin zoeken naar OBIS-code `1-3:0.2.8`.

### 5.2 Via model/type slimme meter

Op de slimme meter staat meestal merk en typenummer. Daarmee kun je online vaak vinden welke DSMR-versie ondersteund wordt.

Zoek bijvoorbeeld op:

```text
<merk> <typenummer> DSMR P1
```

### 5.3 Via seriële instellingen testen

Typische instellingen:

- DSMR 2/3/4: vaak `9600 baud`, `7E1`
- DSMR 5: vaak `115200 baud`, `8N1`

Dit is niet de ideale manier om de versie te bepalen, maar wel nuttig bij het werkend krijgen van de verbinding.

### 5.4 Via bestaande P1-software

Je kunt tijdelijk bestaande tools gebruiken om een telegram uit te lezen, bijvoorbeeld:

- `cu`
- `screen`
- `minicom`
- Python P1 scripts
- bestaande DSMR/P1 tools

Het doel is simpel: eerst één raw telegram krijgen. Daarna kan het eigen project daarop afgestemd worden.

## 6. Eerste versie scope

### Moet erin

- CLI-applicatie
- daemon-modus
- P1 uitlezen vanaf configureerbare seriële poort
- raw telegrammen kunnen tonen voor debugging
- parser voor de eigen slimme meter/DSMR-versie
- actuele status bijhouden
- SQLite-opslag
- lokale HTTP API
- eenvoudige logging
- herstel bij tijdelijke verbindingsfouten

### Nog niet erin

- webdashboard
- externe netwerktoegang
- authenticatie
- MQTT
- Prometheus
- Home Assistant integratie
- meerdere meters tegelijk
- complexe analyses of voorspellingen

Wel zorgen we dat het ontwerp deze uitbreidingen later niet blokkeert.
