fn main() {
    println!("cargo:rerun-if-changed=engine");
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .flag_if_supported("/utf-8")
        .file("engine/arcade.cpp")
        .compile("arcade");
}
