// The method assets are embedded with `include_dir`, which does not tell
// Cargo about them: rebuild when anything under `method/` changes.
fn main() {
    println!("cargo:rerun-if-changed=../../method");
}
