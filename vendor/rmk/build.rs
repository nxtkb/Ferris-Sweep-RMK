#[path = "./build_common.rs"]
mod common;


fn main() {
    let mut cfgs = common::CfgSet::new();
    common::set_target_cfgs(&mut cfgs);

    // `RMK_COMMIT` and `RMK_FEATURES` go into the storage schema hash.
    // When either changes, the storage is erased.
    // Match the pre-repository builds. Bump only for incompatible storage changes.
    println!("cargo:rustc-env=RMK_COMMIT=");

    let mut features: Vec<String> = std::env::vars()
        .filter_map(|(key, _)| key.strip_prefix("CARGO_FEATURE_").map(str::to_lowercase))
        .collect();
    // Extended advertising changes radio scheduling only, not the postcard
    // schema. Keep v0.0.1 bonds, keymaps and the split peer across upgrades.
    features.retain(|name| name != "ext_adv");
    features.sort();
    println!("cargo:rustc-env=RMK_FEATURES={}", features.join(","));
}
