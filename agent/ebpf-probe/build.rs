// The BPF object path comes from the environment so the build does not assume a
// layout, and fails loudly if the object was not built first.
fn main() {
    let obj = std::env::var("SYMBIOTD_EBPF_OBJ").unwrap_or_else(|_| {
        let p = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../symbiotd-ebpf/target/bpfel-unknown-none/release/symbiotd"
        );
        p.to_string()
    });
    if !std::path::Path::new(&obj).exists() {
        panic!(
            "BPF object not found at {obj}\n\
             build it first:  cd agent/symbiotd-ebpf && cargo +nightly build --release"
        );
    }
    println!("cargo:rustc-env=SYMBIOTD_EBPF_OBJ={obj}");
    println!("cargo:rerun-if-changed={obj}");
    println!("cargo:rerun-if-env-changed=SYMBIOTD_EBPF_OBJ");
}
