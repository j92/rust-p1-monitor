use assert_cmd::Command;
use std::io::Write;
use tempfile::NamedTempFile;

#[test]
fn parse_file_prints_measurement_as_json() {
    let mut file = NamedTempFile::new().unwrap();

    writeln!(
        file,
        "1-0:1.7.0(00.421*kW)\n0-1:24.2.1(260726090000S)(08043.407*m3)"
    )
    .unwrap();

    let output = Command::cargo_bin("p1-monitor")
        .unwrap()
        .arg("parse-file")
        .arg(file.path())
        .output()
        .unwrap();

    assert!(output.status.success());

    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();

    assert_eq!(json["power_import_kw"], 0.421);
    assert_eq!(json["gas_m3"], 8043.407);
}

#[test]
fn parse_file_prints_example_telegram_as_json() {
    let output = Command::cargo_bin("p1-monitor")
        .unwrap()
        .arg("parse-file")
        .arg("examples/telegram.txt")
        .output()
        .unwrap();

    assert!(output.status.success());

    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();

    assert_eq!(json["power_import_kw"], 0.0);
    assert_eq!(json["gas_m3"], 8043.407);
}
