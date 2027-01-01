//! Builds the drivers in `vendor`, which are C++ and stay as BatteryHub has them, and the bridge to them.
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=vendor");
    println!("cargo:rerun-if-changed=src/bridge.cpp");
    let mut files: Vec<PathBuf> = std::fs::read_dir("vendor/src/drivers").expect("the drivers").flatten().map(|f| f.path()).collect();
    files.retain(|f| f.extension().is_some_and(|x| x == "cpp"));
    files.sort();
    files.extend(["vendor/src/devices.cpp", "vendor/src/hid.cpp", "src/bridge.cpp"].map(PathBuf::from));
    let mut b = cc::Build::new();
    b.cpp(true).std("c++17").include("vendor/src").files(files).warnings(false);
    for (name, value) in [("NOMINMAX", None), ("_CRT_SECURE_NO_WARNINGS", None), ("UNICODE", None), ("_UNICODE", None), ("_WIN32_WINNT", Some("0x0A00")), ("WINVER", Some("0x0A00"))] {
        b.define(name, value);
    }
    for flag in ["/permissive-", "/EHsc", "/utf-8", "/Gy", "/Gw"] {
        b.flag_if_supported(flag);
    }
    b.compile("batteryhub");
    for lib in ["hid", "setupapi", "cfgmgr32", "ole32", "oleaut32", "user32", "advapi32", "runtimeobject", "ws2_32", "bluetoothapis", "bcrypt", "shell32"] {
        println!("cargo:rustc-link-lib=dylib={lib}");
    }
}
