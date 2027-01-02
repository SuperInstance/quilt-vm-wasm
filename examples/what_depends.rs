//! A value changes: follow the links to see what has to be worked out again.
use quilt_vm_wasm::QuiltVM;
use serde_json::json;

fn main() {
    let mut vm = QuiltVM::new();
    for (name, value) in [
        ("price", 3.0),
        ("count", 4.0),
        ("total", 12.0),
        ("tax", 1.2),
    ] {
        vm.bind(name, json!(value));
    }
    // "feeds" points from a value to the values made from it.
    vm.link("price", "total", "feeds");
    vm.link("count", "total", "feeds");
    vm.link("total", "tax", "feeds");

    vm.bind("price", json!(5.0));
    let affected = vm.reachable("price", Some("feeds"));
    println!("price changed; look again at: {affected:?}");

    // The store runs no formulas, so the arithmetic is ours.
    let read = |vm: &QuiltVM, name: &str| vm.cells[name].value.as_f64().unwrap_or(0.0);
    let total = read(&vm, "price") * read(&vm, "count");
    vm.bind("total", json!(total));
    vm.bind("tax", json!(total * 0.1));
    vm.tick(1.0);
    println!(
        "total {}, tax {}",
        vm.cells["total"].value, vm.cells["tax"].value
    );
}
