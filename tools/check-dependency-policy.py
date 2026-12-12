#!/usr/bin/env python3
"""Check the reviewed dependency graph offline; this is not an advisory scanner."""
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
LICENSES = {
    "itoa": ("1.0.19", "MIT OR Apache-2.0"),
    "memchr": ("2.8.4", "Unlicense OR MIT"),
    "proc-macro2": ("1.0.107", "MIT OR Apache-2.0"),
    "quote": ("1.0.47", "MIT OR Apache-2.0"),
    "serde": ("1.0.228", "MIT OR Apache-2.0"),
    "serde_core": ("1.0.228", "MIT OR Apache-2.0"),
    "serde_derive": ("1.0.228", "MIT OR Apache-2.0"),
    "syn": ("2.0.119", "MIT OR Apache-2.0"),
    "tinyvec": ("1.13.3", "Zlib OR Apache-2.0 OR MIT"),
    "unicode-ident": ("1.0.27", "(MIT OR Apache-2.0) AND Unicode-3.0"),
    "unicode-normalization": ("0.1.24", "MIT/Apache-2.0"),
    "unicode-segmentation": ("1.12.0", "MIT OR Apache-2.0"),
    "serde_json": ("1.0.157", "MIT OR Apache-2.0"),
    "zmij": ("1.0.23", "MIT"),
}
CORE = {"unicode-normalization", "unicode-segmentation", "tinyvec"}
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def check(manifest, expected_external, expected_local):
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--offline",
         "--manifest-path", str(ROOT / manifest)], cwd=ROOT,
    ))
    packages = metadata["packages"]
    local = {p["name"]: p for p in packages if p["source"] is None}
    require(set(local) == expected_local, f"{manifest}: unexpected local packages")
    for name, package in local.items():
        require(package["publish"] == [], f"{name}: publishing is not disabled")
    externals = [p for p in packages if p["source"] is not None]
    require(len(externals) == len(expected_external), f"{manifest}: unexpected dependency count")
    require({p["name"] for p in externals} == expected_external, f"{manifest}: unexpected dependency names")
    for package in externals:
        name = package["name"]
        require(package["source"] == REGISTRY, f"{name}: unexpected registry")
        require((package["version"], package["license"]) == LICENSES[name], f"{name}: version or license changed")
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    names = {p["id"]: p["name"] for p in packages}
    pending = [local["ponta-core"]["id"]]
    seen = set()
    while pending:
        current = pending.pop()
        if current in seen:
            continue
        seen.add(current)
        pending.extend(dep["pkg"] for dep in nodes[current]["deps"]
                       if any(kind["kind"] != "dev" for kind in dep["dep_kinds"]))
    require({names[p] for p in seen} == CORE | {"ponta-core"}, "core non-dev dependency graph changed")
    print(f"{manifest}: {len(externals)} reviewed registry packages; core non-dev graph unchanged")


if __name__ == "__main__":
    check("Cargo.toml", set(LICENSES), {"ponta-core", "ponta-cli"})
    check("fuzz/Cargo.toml", CORE, {"ponta-core", "ponta-fuzz"})
