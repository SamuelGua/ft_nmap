fn main() {
    cc::Build::new()
        .file("src/exec/c_exec/sender.c")
        .compile("sender");
    println!("cargo:rerun-if-changed=src/exec/c_exec/sender.c");
}