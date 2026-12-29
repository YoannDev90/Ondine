use std::process::Command;

#[test]
fn install_kwin_copies_the_script_into_the_data_dir() {
    let root = std::env::temp_dir().join(format!("ondine-kwin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_ondine"))
        .arg("install-kwin")
        .env("XDG_DATA_HOME", &root)
        .output()
        .expect("runs ondine");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let script = root.join("kwin/scripts/ondine-focus");
    let metadata: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(script.join("metadata.json")).unwrap())
            .expect("metadata is json");
    assert_eq!(metadata["KPlugin"]["Id"], "ondine-focus");
    let main_js = std::fs::read_to_string(script.join("contents/code/main.js")).unwrap();
    assert!(
        main_js.contains("callDBus"),
        "the script must talk to the daemon"
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("KWin Scripts"));

    let again = Command::new(env!("CARGO_BIN_EXE_ondine"))
        .arg("install-kwin")
        .env("XDG_DATA_HOME", &root)
        .output()
        .expect("runs ondine");
    assert!(again.status.success(), "installing twice must be fine");

    std::fs::remove_dir_all(&root).unwrap();
}
