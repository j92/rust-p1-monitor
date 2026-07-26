use serde::Serialize;

#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct Measurement {
    pub power_import_kw: Option<f64>,
    pub power_export_kw: Option<f64>,
    pub electricity_import_t1_kwh: Option<f64>,
    pub meter_timestamp: Option<String>,
    pub gas_m3: Option<f64>,
}
