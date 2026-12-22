use std::process::Command;

#[test]
fn windows_release_resolves_patched_runtime_packs() {
    let result = Command::new("dotnet")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("DOTNET_NOLOGO", "1")
        .args([
            "msbuild",
            "../app/FindMyFiles/FindMyFiles.csproj",
            "-nologo",
            "-p:EnableWindowsTargeting=true",
            "-p:Configuration=Release",
            "-target:ProcessFrameworkReferences",
            "-getItem:RuntimePack",
        ])
        .output()
        .expect("run the pinned .NET SDK");
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let graph: serde_json::Value = serde_json::from_slice(&result.stdout).expect("MSBuild output");
    let packs = graph["Items"]["RuntimePack"]
        .as_array()
        .expect("runtime packs");
    let version = |name: &str| {
        let mut matches = packs.iter().filter(|pack| pack["Identity"] == name);
        let pack = matches.next().unwrap_or_else(|| panic!("missing {name}"));
        assert!(matches.next().is_none(), "duplicate {name}");
        pack["NuGetPackageVersion"].as_str().expect("pack version")
    };
    for name in [
        "Microsoft.NETCore.App.Runtime.win-x64",
        "Microsoft.WindowsDesktop.App.Runtime.win-x64",
        "Microsoft.AspNetCore.App.Runtime.win-x64",
    ] {
        let resolved = version(name);
        eprintln!("{name} resolved to {resolved}");
        let patch = resolved
            .strip_prefix("10.0.")
            .expect(".NET 10 servicing line");
        assert!(patch.parse::<u32>().is_ok_and(|patch| patch >= 16));
    }
    assert!(version("Microsoft.Windows.SDK.NET.Ref").starts_with("10.0.26100."));
}
