use quilt_vm_wasm::QuiltVM;
use serde_json::json;

#[test]
fn a_cell_that_bind_can_replace_is_not_marked_immutable() {
    let mut vm = QuiltVM::new();
    vm.bind("x", json!(1));
    assert!(!vm.bind("x", json!(2)).immutable);
}

#[test]
fn a_bad_tick_does_not_spoil_the_clock() {
    let mut vm = QuiltVM::new();
    vm.tick(1.0);
    vm.tick(f64::NAN);
    vm.tick(f64::INFINITY);
    vm.tick(-5.0);
    assert_eq!((vm.time, vm.ticks.len()), (1.0, 1));
}

#[test]
fn an_unknown_start_reaches_nothing() {
    assert!(QuiltVM::new().reachable("nobody", None).is_empty());
}

#[test]
fn the_wasm_bindings_are_built_by_default() {
    assert!(include_str!("../Cargo.toml").contains("default = [\"wasm\"]"));
}
