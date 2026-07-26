# Echt P1-telegram uitlezen vanaf Raspberry Pi

Deze notitie documenteert de eerste werkende uitlezing van een echt telegram uit de P1-poort.

Geteste situatie:

- Raspberry Pi / SolidPi
- P1-adapter op `/dev/ttyUSB0`
- Meteridentificatie in telegram: `/KFM5KAIFA-METER`
- DSMR-versieveld: `1-3:0.2.8(42)` → DSMR 4.2
- Werkende seriële instellingen: `115200 baud`, `8N1`

Het opgeslagen testtelegram staat in:

```bash
examples/telegram.txt
```

## 1. Seriële poort vinden

```bash
ls -hal /dev/ttyUSB0
ls -l /dev/serial/by-id/ /dev/ttyUSB0 /dev/ttyAMA0 /dev/ttyS0 2>/dev/null
```

Gebruik daarna de gevonden poort:

```bash
PORT=/dev/ttyUSB0
```

Als de gebruiker geen toegang heeft tot de seriële poort:

```bash
sudo usermod -aG dialout $USER
```

Log daarna opnieuw in, of reboot de Pi.

## 2. Poort instellen

Deze instellingen werkten voor de eigen meter:

```bash
stty -F "$PORT" 115200 cs8 -parenb -cstopb -ixon -ixoff -crtscts raw
```

Betekenis in het kort:

- `115200`: baudrate
- `cs8`: 8 databits
- `-parenb`: geen parity
- `-cstopb`: 1 stopbit
- `raw`: geen terminalbewerking op de bytes

## 3. Eerste complete telegram tonen

Lees vanaf de eerste regel die met `/` begint tot en met de regel die met `!` begint:

```bash
timeout 20 awk 'BEGIN{p=0} /^\//{p=1} p{print} /^!/{exit}' < "$PORT"
```

Een geldig telegram begint bijvoorbeeld met:

```text
/KFM5KAIFA-METER
```

En eindigt met een checksumregel zoals:

```text
!1E72
```

## 4. Telegram opslaan als testbestand

```bash
timeout 20 awk 'BEGIN{p=0} /^\//{p=1} p{print} /^!/{exit}' < "$PORT" > telegram.txt
```

Kopieer het bestand daarna naar de repository als ontwikkel/testfixture:

```bash
cp telegram.txt examples/telegram.txt
```

## 5. DSMR-versie controleren

```bash
grep '1-3:0.2.8' examples/telegram.txt
```

Voor het huidige testtelegram geeft dit:

```text
1-3:0.2.8(42)
```

Dat wijst op DSMR 4.2.

## 6. Handige waarden in het testtelegram

Belangrijke OBIS-codes uit `examples/telegram.txt`:

| OBIS-code | Betekenis | Voorbeeldwaarde |
| --- | --- | --- |
| `1-3:0.2.8` | DSMR/protocolversie | `42` |
| `0-0:1.0.0` | Meter timestamp | `260726095026S` |
| `1-0:1.8.1` | Verbruik tarief 1 totaal | `023419.759 kWh` |
| `1-0:1.8.2` | Verbruik tarief 2 totaal | `018977.427 kWh` |
| `1-0:2.8.1` | Teruglevering tarief 1 totaal | `004564.531 kWh` |
| `1-0:2.8.2` | Teruglevering tarief 2 totaal | `010128.873 kWh` |
| `1-0:1.7.0` | Huidig verbruik | `00.000 kW` |
| `1-0:2.7.0` | Huidige teruglevering | `00.071 kW` |
| `0-1:24.2.1` | Gasmeterstand | `08043.407 m3` |

## 7. Later gebruiken met de CLI

Zodra `parse-file` parsing implementeert, moet dit testtelegram lokaal gebruikt kunnen worden met:

```bash
cargo run --bin p1-monitor -- parse-file examples/telegram.txt
```
