use crate::model::Measurement;

#[cfg(test)]
mod tests {
    use crate::parser::parse_telegram;

    #[test]
    fn it_should_parse_current_power_import_kw() {
        let raw = "1-0:1.7.0(00.421*kW)";

        let measurement = parse_telegram(raw).unwrap();

        assert_eq!(measurement.power_import_kw, Some(0.421))
    }

    #[test]
    fn it_should_parse_current_power_export_kw() {
        let raw = "1-0:2.7.0(01.439*kW)";

        let measurement = parse_telegram(raw).unwrap();

        assert_eq!(measurement.power_export_kw, Some(1.439))
    }

    #[test]
    fn it_should_parse_electricity_import_t1_kwh() {
        let raw = "1-0:1.8.1(001234.567*kWh)";

        let measurement = parse_telegram(raw).unwrap();

        assert_eq!(measurement.electricity_import_t1_kwh, Some(1234.567))
    }

    #[test]
    fn it_should_parse_meter_timestamp() {
        let raw = "0-0:1.0.0(240101120000W)";

        let measurement = parse_telegram(raw).unwrap();

        assert_eq!(
            measurement.meter_timestamp,
            Some("240101120000W".to_string())
        )
    }
}

pub fn parse_telegram(raw: &str) -> anyhow::Result<Measurement> {
    let mut measurement = Measurement {
        power_import_kw: None,
        power_export_kw: None,
        electricity_import_t1_kwh: None,
        meter_timestamp: None,
    };

    for line in raw.lines() {
        println!("Parsing line: {}", line);
        if let Some(rest) = line.strip_prefix("1-0:1.7.0(") {
            let value = rest.split("*").next().unwrap();

            measurement.power_import_kw = Some(value.parse::<f64>()?);
        }
        if let Some(rest) = line.strip_prefix("1-0:2.7.0(") {
            let value = rest.split("*").next().unwrap();

            measurement.power_export_kw = Some(value.parse::<f64>()?);
        }
        if let Some(rest) = line.strip_prefix("1-0:1.8.1(") {
            let value = rest.split("*").next().unwrap();

            measurement.electricity_import_t1_kwh = Some(value.parse::<f64>()?);
        }
        if let Some(rest) = line.strip_prefix("0-0:1.0.0(") {
            let value = rest.split(")").next().unwrap();

            measurement.meter_timestamp = Some(value.to_string());
        }
    }

    Ok(measurement)
}
