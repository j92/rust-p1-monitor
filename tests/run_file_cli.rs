use assert_cmd::Command;

#[test]
fn it_should_parse_a_file_and_store_the_latest_status() {
    let output = Command::cargo_bin("p1-monitor")
        .unwrap()
        .arg("run")
        .arg("--file")
        .arg("examples/telegram.txt")
        .output()
        .unwrap();

    assert!(output.status.success());

    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();

    assert_eq!(json["parse_errors"], 0);
}
