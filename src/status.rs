use crate::model::Measurement;
use serde::Serialize;

mod tests {
    #[test]
    fn it_should_store_last_succesful_measurement() {
        let mut status = super::AppStatus::new("file://examples/telegram.txt".to_string());
        let measurement = crate::model::Measurement {
            power_import_kw: Some(10.01),
            power_export_kw: Some(11.1),
            electricity_import_t1_kwh: Some(12.2),
            meter_timestamp: None,
            gas_m3: None,
        };

        status.record_success(measurement.clone(), "raw telegram".to_string());
        assert_eq!(status.last_measurement, Some(measurement));
    }

    #[test]
    fn it_should_count_parse_errors() {
        let mut status = super::AppStatus::new("file://examples/telegram.txt".to_string());
        status.record_parse_error("first".to_string());
        status.record_parse_error("second".to_string());

        assert_eq!(status.parse_errors, 2);
        assert_eq!(status.last_error, Some("second".to_string()));
    }
}

#[derive(serde::Serialize)]
pub struct AppStatus {
    pub last_measurement: Option<Measurement>,
    pub parse_errors: i32,
    pub last_error: Option<String>,
}

impl AppStatus {
    pub fn new(_connection: String) -> Self {
        return AppStatus {
            last_measurement: None,
            parse_errors: 0,
            last_error: None,
        };
    }

    pub fn record_success(&mut self, measurement: Measurement, _raw_telegram: String) {
        self.last_measurement = Some(measurement);
    }

    fn record_parse_error(&mut self, error: String) {
        self.parse_errors += 1;
        self.last_error = Some(error);
    }
}
