// Run with `wasm-pack test --node`.
#![cfg(target_arch = "wasm32")]
use quilt_vm_wasm::WasmQuiltVM;
use wasm_bindgen::JsValue;
use wasm_bindgen_test::wasm_bindgen_test;

fn get(o: &JsValue, key: &str) -> Option<f64> {
    js_sys::Reflect::get(o, &JsValue::from_str(key))
        .unwrap()
        .as_f64()
}

#[wasm_bindgen_test]
fn javascript_gets_plain_objects() {
    let mut vm = WasmQuiltVM::new();
    let object = js_sys::Object::new();
    js_sys::Reflect::set(&object, &"perception".into(), &15.into()).unwrap();
    vm.bind("p", object.into()).unwrap();
    assert_eq!(get(&vm.view("p", "anyone"), "perception"), Some(15.0));
    assert_eq!(get(&vm.stats(), "n_cells"), Some(1.0));
    assert!(vm.bind("q", JsValue::from_f64(f64::NAN)).is_err());
}
