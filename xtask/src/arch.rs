use crate::{Result, output, root, run as run_command};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Check the declared workspace dependency graph, then compile both web feature sets.
pub fn run() -> Result {
    let metadata = output(
        "cargo",
        &["metadata", "--locked", "--format-version", "1"],
        &root(),
    )?;
    let data: Value = serde_json::from_slice(&metadata.stdout)?;
    let members: BTreeSet<&str> = data["workspace_members"]
        .as_array()
        .ok_or("missing workspace members")?
        .iter()
        .map(|v| v.as_str().ok_or("invalid workspace member"))
        .collect::<std::result::Result<_, _>>()?;
    let packages = data["packages"]
        .as_array()
        .ok_or("missing metadata packages")?;
    let workspace: BTreeMap<&str, &Value> = packages
        .iter()
        .filter(|p| p["id"].as_str().is_some_and(|id| members.contains(id)))
        .map(|p| Ok((p["name"].as_str().ok_or("missing package name")?, p)))
        .collect::<std::result::Result<_, &str>>()?;
    let expected: BTreeMap<&str, &[&str]> = BTreeMap::from([
        ("realms-core", &[][..]),
        ("realms-app", &["realms-core"][..]),
        ("realms-ui-model", &["realms-core"][..]),
        ("realms-sqlite", &["realms-app", "realms-core"][..]),
        ("realms-http", &["realms-app", "realms-core"][..]),
        (
            "realms-web",
            &["realms-ui-model", "realms-core", "realms-app"][..],
        ),
        (
            "realms-service",
            &[
                "realms-app",
                "realms-core",
                "realms-sqlite",
                "realms-http",
                "realms-web",
                "realms-ui-model",
            ][..],
        ),
        ("xtask", &[][..]),
    ]);
    for name in expected.keys() {
        if !workspace.contains_key(name) {
            return Err(format!("missing workspace package {name}").into());
        }
    }
    for (name, package) in &workspace {
        let allowed = expected.get(name).ok_or_else(|| {
            format!("unexpected workspace package {name}; update the architecture contract")
        })?;
        for dep in package["dependencies"]
            .as_array()
            .ok_or("missing package dependencies")?
        {
            let dep_name = dep["name"].as_str().ok_or("missing dependency name")?;
            let allowed_external: Option<&[&str]> = match *name {
                "realms-core" => Some(&["serde"]),
                "realms-ui-model" => Some(&["serde", "serde_json"]),
                "realms-app" => Some(&[]),
                _ => None,
            };
            // Dev-only dependencies do not enter production domain or hydration graphs.
            // Build dependencies remain subject to the boundary.
            let is_dev = dep["kind"].as_str() == Some("dev");
            if !is_dev
                && !workspace.contains_key(dep_name)
                && allowed_external.is_some_and(|names| !names.contains(&dep_name))
            {
                return Err(format!("unreviewed dependency {name} -> {dep_name}; keep I/O and frameworks outside the domain and application layers").into());
            }
            if workspace.contains_key(dep_name) && !allowed.contains(&dep_name) {
                return Err(format!("forbidden workspace dependency {name} -> {dep_name}").into());
            }
            if *name == "realms-web" && dep_name == "realms-app" {
                let optional = dep["optional"].as_bool() == Some(true);
                let server_target = dep["target"]
                    .as_str()
                    .is_some_and(|t| t.contains("not(target_arch = \"wasm32\")"));
                if !optional && !server_target {
                    return Err("realms-web may depend on realms-app only for server builds".into());
                }
                if optional {
                    let hydrate = package["features"]["hydrate"]
                        .as_array()
                        .ok_or("missing web hydrate feature")?;
                    if hydrate
                        .iter()
                        .filter_map(Value::as_str)
                        .any(|f| f == "dep:realms-app" || f.starts_with("realms-app/"))
                    {
                        return Err("web hydration must not enable realms-app".into());
                    }
                }
            }
        }
    }
    // Inspect resolved normal dependencies with exactly the hydration features. This catches
    // transitive feature activation, including weak dependency features and aliases.
    let tree = output(
        "cargo",
        &[
            "tree",
            "--locked",
            "-p",
            "realms-web",
            "--no-default-features",
            "--features",
            "hydrate",
            "--target",
            "wasm32-unknown-unknown",
            "--edges",
            "normal",
            "--prefix",
            "none",
            "--format",
            "{p}",
        ],
        &root(),
    )?;
    let tree = String::from_utf8(tree.stdout)?;
    for line in tree.lines() {
        let name = line.split_whitespace().next().unwrap_or("");
        if [
            "realms-app",
            "realms-sqlite",
            "realms-http",
            "realms-service",
            "xtask",
        ]
        .contains(&name)
        {
            return Err(
                format!("server/tooling dependency in wasm hydration graph: {name}").into(),
            );
        }
    }
    eprintln!("workspace dependency boundaries passed");
    run_command(
        "cargo",
        &[
            "check",
            "--locked",
            "-p",
            "realms-web",
            "--no-default-features",
            "--features",
            "ssr",
        ],
    )?;
    run_command(
        "cargo",
        &[
            "check",
            "--locked",
            "-p",
            "realms-web",
            "--no-default-features",
            "--features",
            "hydrate",
            "--target",
            "wasm32-unknown-unknown",
        ],
    )
}
