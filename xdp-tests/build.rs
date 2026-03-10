use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    let libbpf_include = env::var("DEP_BPF_INCLUDE")
        .expect("DEP_BPF_INCLUDE is not set; add libbpf-sys to [build-dependencies]");

    let build_ebpf = |name: &str| {
        let out_dir = env::var("OUT_DIR").unwrap();
        let dest_path = Path::new(&out_dir).join(format!("{name}.o"));
        let src_path = Path::new("src/xdp").join(format!("{name}.c"));
        let status = Command::new("clang")
            .arg("-O2")
            .arg("-target")
            .arg("bpf")
            .arg("-I")
            .arg(&libbpf_include)
            .arg("-c")
            .arg(format!("src/xdp/{name}.c"))
            .arg("-o")
            .arg(&dest_path)
            .status()
            .expect("Failed to compile eBPF program");

        assert!(status.success());
        println!("cargo:rerun-if-changed={}", src_path.to_string_lossy());
    };
    build_ebpf("xdp_pass");
}
