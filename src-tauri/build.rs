fn main() {
    println!("cargo:rerun-if-env-changed=DWO_NO_UAC_MANIFEST");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=tauri.conf.json");
    println!("cargo:rerun-if-changed=../LICENSE");
    println!("cargo:rerun-if-changed=../NOTICE");

    #[cfg(windows)]
    {
        use std::path::PathBuf;

        let real_rc = std::env::var("RC_x86_64_pc_windows_msvc")
            .or_else(|_| std::env::var("RC"))
            .unwrap_or_else(|_| "llvm-rc.exe".to_string());

        if real_rc.to_ascii_lowercase().contains("llvm-rc") {
            let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR not set"));
            let shim_path = out_dir.join("llvm-rc-utf8.cmd");
            let shim_body = format!("@echo off\r\n\"{real_rc}\" /C 65001 %*\r\n");
            std::fs::write(&shim_path, shim_body).expect("failed writing llvm-rc-utf8.cmd");
            std::env::set_var("RC_x86_64_pc_windows_msvc", &shim_path);
            std::env::set_var("RC", &shim_path);
        }

        let skip_manifest = std::env::var_os("DWO_NO_UAC_MANIFEST").is_some();
        let windows = if skip_manifest {
            tauri_build::WindowsAttributes::new()
        } else {
            tauri_build::WindowsAttributes::new().app_manifest(include_str!("app.manifest"))
        };
        let attrs = tauri_build::Attributes::new().windows_attributes(windows);
        if let Err(e) = tauri_build::try_build(attrs) {
            panic!("failed to run tauri-build: {e}");
        }

        // tauri-build overrides FileDescription with config.product_name and copies bundle.copyright.
        // Patch OUT_DIR/resource.rc in-place and recompile resource.lib so PE VERSIONINFO matches
        // Timotius IP strings exactly without colliding with tauri-winres' RT_VERSION resource.
        patch_and_recompile_windows_versioninfo(&real_rc);
    }
    #[cfg(not(windows))]
    {
        tauri_build::build();
    }
}

#[cfg(windows)]
fn patch_and_recompile_windows_versioninfo(real_rc: &str) {
    use std::path::PathBuf;
    use std::process::Command;

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR not set"));
    let rc_path = out_dir.join("resource.rc");
    let res_lib = out_dir.join("resource.lib");
    if !rc_path.exists() {
        return;
    }

    let original = std::fs::read_to_string(&rc_path).expect("failed reading OUT_DIR/resource.rc");
    let patched = original
        .replace(
            "VALUE \"FileDescription\", \"DWOrigins Super\"",
            "VALUE \"FileDescription\", \"DWOrigins Super — Created by Timotius\"",
        )
        .replace(
            "VALUE \"LegalCopyright\", \"Copyright © 2026 Timotius. All Rights Reserved.\"",
            "VALUE \"LegalCopyright\", \"Copyright (c) 2026 Timotius. All Rights Reserved.\"",
        );

    if patched != original {
        std::fs::write(&rc_path, &patched).expect("failed writing patched OUT_DIR/resource.rc");
        let status = Command::new(real_rc)
            .arg("/C")
            .arg("65001")
            .arg("/FO")
            .arg(&res_lib)
            .arg(&rc_path)
            .status()
            .unwrap_or_else(|e| panic!("failed invoking Windows resource compiler `{real_rc}`: {e}"));
        if !status.success() {
            panic!("Windows resource compiler `{real_rc}` failed with status {status}");
        }
    }
}
