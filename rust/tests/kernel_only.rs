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
