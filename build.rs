fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = prost_build::Config::new();
    config.btree_map(["."]);
    // Keep proto field names as in Spotware schemas (camelCase where present).
    config.compile_protos(
        &[
            "proto/OpenApiCommonMessages.proto",
            "proto/OpenApiMessages.proto",
        ],
        &["proto/"],
    )?;
    println!("cargo:rerun-if-changed=proto/");
    Ok(())
}
