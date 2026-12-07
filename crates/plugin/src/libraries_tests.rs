//! `permissions.libraries` (#2752): a plugin may name only `.figiran` files of its own assets, from
//! API 8 and with write access, and a bundle must ship every library it names.

use serde_json::{Value, json};

use crate::Manifest;
use crate::bundle::{Asset, Bundle};

fn manifest(api: u32, access: &str, libraries: Value) -> Value {
    json!({"id": "org.example.kit", "name": "Kit", "version": "1.0.0", "main": "kit.wasm", "api": api,
           "permissions": {"access": access, "libraries": libraries}})
}

fn refusal(m: Value) -> String {
    Manifest::from_value(&m).expect_err("refused")
}

#[test]
fn only_plain_figiran_names_from_api_8_with_write_access() {
    let m = Manifest::from_value(&manifest(8, "write", json!(["Icons.figiran", "ui-kit.FIGIRAN"]))).unwrap();
    assert_eq!(m.permissions.libraries, ["Icons.figiran", "ui-kit.FIGIRAN"]);
    assert!(refusal(manifest(7, "write", json!(["Icons.figiran"]))).contains("API 8"));
    assert!(refusal(manifest(8, "read", json!(["Icons.figiran"]))).contains("write"));
    for name in ["../Icons.figiran", "assets/Icons.figiran", r"C:\Icons.figiran", "/tmp/Icons.figiran", "Icons.fig", "notes.txt", ""] {
        assert!(refusal(manifest(8, "write", json!([name]))).contains("permissions.libraries"), "{name}");
    }
    assert!(refusal(manifest(8, "write", json!(["a.figiran", "a.figiran"]))).contains("twice"));
    let many: Vec<String> = (0..=crate::bundle::MAX_ASSETS).map(|i| format!("l{i}.figiran")).collect();
    assert!(refusal(manifest(8, "write", json!(many))).contains("more than"));
}

#[test]
fn a_bundle_ships_every_library_it_names() {
    let wasm =
        wat::parse_str(r#"(module (memory (export "memory") 1) (func (export "figiran_run") (param i32) (result i32) i32.const 0))"#).unwrap();
    let bundle = |assets: &[&str]| Bundle {
        manifest: manifest(8, "write", json!(["Icons.figiran"])).to_string(),
        wasm: wasm.clone(),
        assets: assets.iter().map(|n| Asset { name: (*n).into(), data: vec![1] }).collect(),
    };
    assert!(bundle(&["Icons.figiran", "icon.png"]).check().is_ok());
    assert!(bundle(&["icon.png"]).check().unwrap_err().contains("Icons.figiran"));
}
