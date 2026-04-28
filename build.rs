use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=tensorflow/tensorflow/core/example/example.proto");

    let output_dir = "../python/tfrecord/proto";

    let status = Command::new("protoc")
        .current_dir("tensorflow")
        .args(&[
            format!("--python_out={}", output_dir).as_str(),
            "--proto_path=.",
            "tensorflow/core/example/example.proto",
            "tensorflow/core/example/feature.proto",
        ])
        .status()
        .expect("Failed to execute protoc. Ensure it is installed and in your PATH.");

    if status.success() {
        let protol_status = Command::new("python")
            .current_dir("tensorflow")
            .args(&[
                "-m",
                "protoletariat",
                "--in-place",
                "--create-package",
                "--python-out",
                output_dir,
                "protoc",
                "--proto-path",
                ".",
                "tensorflow/core/example/example.proto",
                "tensorflow/core/example/feature.proto",
            ])
            .status()
            .expect("Failed to execute protoletariat");

        if !protol_status.success() {
            panic!("protoletariat failed to fix imports");
        }
    } else {
        panic!("protoc failed with status {}", status);
    }
}
