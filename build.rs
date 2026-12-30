// build.rs（项目根目录）
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
