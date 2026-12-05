use super::*;

#[test]
fn round_trip_through_the_abi() {
    let request = br#"{"command":"hash","network":"a: a a\n"}"#;
    let ptr = kernel_alloc(request.len());
    // SAFETY: freshly allocated with exactly `request.len()` capacity.
    unsafe { std::ptr::copy_nonoverlapping(request.as_ptr(), ptr, request.len()) };
    // SAFETY: `ptr` came from `kernel_alloc` with the same length.
    let out = unsafe { kernel_run_json(ptr, request.len()) };
    // SAFETY: `out` is a fresh result buffer with a 4-byte header.
    let (length, body) = unsafe {
        let length = u32::from_le_bytes(*out.cast::<[u8; HEADER]>()) as usize;
        let body = std::slice::from_raw_parts(out.add(HEADER), length).to_vec();
        (length, body)
    };
    let text = String::from_utf8(body).unwrap();
    assert_eq!(text.len(), length);
    assert!(text.contains("132b74a1b6d10aad729311638617222252b2e011746b549f2fdb4cfb3b2f243a"));
    // SAFETY: freeing the result exactly once.
    unsafe { kernel_free_result(out) };
}

#[test]
fn the_abi_serves_the_importers_too() {
    let request = serde_json::json!({
        "command": "hash",
        "network": [{
            "name": "zoo",
            "format": "ntriples",
            "text": "<http://www.w3.org/2002/07/owl#Thing> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://www.w3.org/2002/07/owl#Class> .\n",
        }],
    });
    let direct = import::api::run_value(&request);
    assert_eq!(direct["ok"], true, "{direct}");
    assert_eq!(direct["imports"][0]["links"], 3, "{direct}");
    let bytes = serde_json::to_vec(&request).unwrap();
    let ptr = kernel_alloc(bytes.len());
    // SAFETY: the request buffer was allocated with exactly this length.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    // SAFETY: the initialized request buffer belongs to this ABI call.
    let out = unsafe { kernel_run_json(ptr, bytes.len()) };
    // SAFETY: a successful ABI call returns a length-prefixed result buffer.
    let actual: serde_json::Value = unsafe {
        let length = u32::from_le_bytes(*out.cast::<[u8; HEADER]>()) as usize;
        serde_json::from_slice(std::slice::from_raw_parts(out.add(HEADER), length)).unwrap()
    };
    // SAFETY: release the returned allocation exactly once after reading it.
    unsafe { kernel_free_result(out) };
    assert_eq!(
        actual, direct,
        "the ABI must retain foreign-format importers"
    );
    let lino = kernel::api::run_value(&serde_json::json!({
        "command": "hash",
        "network": "owl.Thing\n  rdf.type owl.Class\nowl: namespace 'http://www.w3.org/2002/07/owl#'\nrdf: namespace 'http://www.w3.org/1999/02/22-rdf-syntax-ns#'\n",
    }));
    assert_eq!(direct["hash"], lino["hash"], "{direct} {lino}");
}
