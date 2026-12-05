//! Consumer regression: compile and prove without CLI, importers or schema.
use meta_ontology::kernel::api::run_json;
use serde_json::Value;

#[test]
fn embedded_kernel_proves_without_host_services() {
    let answer: Value = serde_json::from_str(&run_json(
        r#"{"command":"prove","network":"type: type type\nclass: type class","goal":"class: type class"}"#,
    ))
    .unwrap();
    assert_eq!(answer["ok"], true);
    assert_eq!(answer["verdict"], "proven");
}

#[cfg(all(feature = "catalog", not(feature = "importers")))]
#[test]
fn catalog_surface_accepts_kernel_requests_without_importers() {
    for request in [
        r#"{"command":"prove","network":"type: type type\nclass: type class","goal":"class: type class"}"#,
        "invalid JSON",
    ] {
        let expected: Value = serde_json::from_str(&run_json(request)).unwrap();
        let actual: Value =
            serde_json::from_str(&meta_ontology::surface::run_json(request)).unwrap();
        assert_eq!(actual, expected);
    }
    let response: Value = serde_json::from_str(&meta_ontology::surface::run_json(
        r#"{"command":"catalog","catalog":{"concepts":[]},"path":["healthz"]}"#,
    ))
    .unwrap();
    assert_eq!(response["status"], 200);
    assert_eq!(response["body"], r#"{"status":"ok"}"#);
}
