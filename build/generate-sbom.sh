#!/usr/bin/env bash
set -euo pipefail

# Generate deterministic SPDX 2.3 JSON and CycloneDX 1.5 JSON SBOMs for Monknux OS.
# Combines:
#   - Rust workspace & locked crate dependencies (Cargo.lock)
#   - Exported Debian/Monknux image package manifests (out/sbom/dpkg-*.tsv)
#   - Built .deb packages (out/debs/*/*.deb) when present
#   - Built release artifacts (out/iso/*.iso, out/vps/*.qcow2, out/vps/*.raw.zst) with SHA-256 digests
#
# Usage:
#   bash build/generate-sbom.sh
#
# Environment variables:
#   ROOT_DIR     Repository root (default: parent of build/)
#   OUT_DIR      Output root directory (default: ${ROOT_DIR}/out)
#   SBOM_DIR     Directory for dpkg manifests (default: ${OUT_DIR}/sbom)

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="${ROOT_DIR:-$(cd "${SCRIPT_DIR}/.." && pwd)}"
OUT_DIR="${OUT_DIR:-${ROOT_DIR}/out}"
SBOM_DIR="${SBOM_DIR:-${OUT_DIR}/sbom}"

if ! command -v python3 >/dev/null 2>&1; then
    echo "ERROR: python3 is required to generate SBOMs." >&2
    exit 1
fi

DISTRO_VERSION="$(tr -d '[:space:]' < "${ROOT_DIR}/VERSION")"
GIT_SHA="$(git -C "${ROOT_DIR}" rev-parse --short=12 HEAD 2>/dev/null || echo "unknown")"

mkdir -p "${OUT_DIR}" "${SBOM_DIR}"

SPDX_OUT="${OUT_DIR}/monknux-os-${DISTRO_VERSION}-sbom.spdx.json"
CDX_OUT="${OUT_DIR}/monknux-os-${DISTRO_VERSION}-sbom.cdx.json"

python3 - "${ROOT_DIR}" "${OUT_DIR}" "${SBOM_DIR}" "${DISTRO_VERSION}" "${GIT_SHA}" "${SPDX_OUT}" "${CDX_OUT}" <<'PYEOF'
import datetime
import glob
import hashlib
import json
import os
import re
import subprocess
import sys
import urllib.parse
import uuid

root_dir, out_dir, sbom_dir, version, git_sha, spdx_out, cdx_out = sys.argv[1:8]

epoch_env = os.environ.get("SOURCE_DATE_EPOCH")
if epoch_env and epoch_env.isdigit():
    now_dt = datetime.datetime.fromtimestamp(int(epoch_env), tz=datetime.timezone.utc)
else:
    now_dt = datetime.datetime.now(tz=datetime.timezone.utc)
timestamp = now_dt.strftime("%Y-%m-%dT%H:%M:%SZ")


def sha256_file(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def spdx_id(prefix: str, raw: str) -> str:
    cleaned = re.sub(r"[^A-Za-z0-9.-]", "-", raw)
    return f"SPDXRef-{prefix}-{cleaned}"


def parse_cargo_lock(path: str):
    if not os.path.isfile(path):
        return []
    pkgs = []
    current = None
    with open(path, "r", encoding="utf-8") as f:
        for raw_line in f:
            line = raw_line.strip()
            if line == "[[package]]":
                if current and "name" in current and "version" in current:
                    pkgs.append(current)
                current = {}
                continue
            if current is None:
                continue
            m = re.match(r'^([a-zA-Z0-9_-]+)\s*=\s*"([^"]*)"$', line)
            if m:
                current[m.group(1)] = m.group(2)
    if current and "name" in current and "version" in current:
        pkgs.append(current)
    seen = {}
    for p in pkgs:
        key = (p["name"], p["version"])
        seen[key] = p
    return [seen[k] for k in sorted(seen.keys())]


def collect_dpkg_manifests(sbom_manifest_dir: str, out_root: str):
    debs = {}
    for tsv in sorted(glob.glob(os.path.join(sbom_manifest_dir, "dpkg-*.tsv"))):
        profile_tag = os.path.basename(tsv).removeprefix("dpkg-").removesuffix(".tsv")
        with open(tsv, "r", encoding="utf-8") as f:
            for line in f:
                line = line.rstrip("\n")
                if not line:
                    continue
                parts = line.split("\t")
                name = parts[0].strip() if len(parts) > 0 else ""
                ver = parts[1].strip() if len(parts) > 1 else ""
                arch = parts[2].strip() if len(parts) > 2 else "all"
                source = parts[3].strip() if len(parts) > 3 else ""
                maintainer = parts[4].strip() if len(parts) > 4 else ""
                if not name or not ver:
                    continue
                key = (name, ver, arch)
                entry = debs.setdefault(
                    key,
                    {
                        "name": name,
                        "version": ver,
                        "arch": arch,
                        "source": source or name,
                        "maintainer": maintainer,
                        "profiles": set(),
                    },
                )
                entry["profiles"].add(profile_tag)

    # Also inspect any built local .deb files in out/debs/*/*.deb
    for deb_path in sorted(glob.glob(os.path.join(out_root, "debs", "*", "*.deb"))):
        try:
            out = subprocess.check_output(
                ["dpkg-deb", "-W", "-f", "${Package}\t${Version}\t${Architecture}\t${Source}\t${Maintainer}\n", deb_path],
                text=True,
                stderr=subprocess.DEVNULL,
            ).strip()
        except Exception:
            continue
        parts = out.split("\t")
        if len(parts) < 3:
            continue
        name, ver, arch = parts[0].strip(), parts[1].strip(), parts[2].strip()
        source = parts[3].strip() if len(parts) > 3 else name
        maintainer = parts[4].strip() if len(parts) > 4 else ""
        if not name or not ver:
            continue
        key = (name, ver, arch)
        entry = debs.setdefault(
            key,
            {
                "name": name,
                "version": ver,
                "arch": arch,
                "source": source or name,
                "maintainer": maintainer,
                "profiles": set(),
            },
        )
        entry["profiles"].add(f"deb-{arch}")

    return [debs[k] for k in sorted(debs.keys())]


def collect_release_artifacts(out_root: str, ver: str):
    patterns = [
        os.path.join(out_root, "iso", f"monknux-os-{ver}-*.iso"),
        os.path.join(out_root, "vps", f"monknux-os-{ver}-*.qcow2"),
        os.path.join(out_root, "vps", f"monknux-os-{ver}-*.raw.zst"),
    ]
    artifacts = []
    for pat in patterns:
        for path in sorted(glob.glob(pat)):
            if os.path.isfile(path):
                artifacts.append(
                    {
                        "name": os.path.basename(path),
                        "rel_path": os.path.relpath(path, out_root),
                        "sha256": sha256_file(path),
                        "size": os.path.getsize(path),
                    }
                )
    return artifacts


cargo_pkgs = parse_cargo_lock(os.path.join(root_dir, "Cargo.lock"))
deb_pkgs = collect_dpkg_manifests(sbom_dir, out_dir)
artifacts = collect_release_artifacts(out_dir, version)

# --- Build SPDX 2.3 JSON ---
doc_namespace = f"https://monknux.monkey.eng.br/spdx/monknux-os-{version}-{git_sha}"
root_spdx_id = "SPDXRef-Product-MonknuxOS"

spdx_packages = [
    {
        "SPDXID": root_spdx_id,
        "name": "monknux-os",
        "versionInfo": version,
        "downloadLocation": f"https://github.com/monkeyweb-orion/monknux-distro/releases/tag/v{version}",
        "filesAnalyzed": False,
        "supplier": "Organization: Monknux OS",
        "licenseConcluded": "MIT",
        "licenseDeclared": "MIT",
        "homepage": "https://monknux.monkey.eng.br",
        "summary": "Minimalist Debian 13 Stable (Trixie) server & VPS Linux distribution hardened in Rust",
        "externalRefs": [
            {
                "referenceCategory": "PACKAGE-MANAGER",
                "referenceType": "purl",
                "referenceLocator": f"pkg:generic/monknux-os@{version}",
            }
        ],
    }
]
spdx_relationships = [
    {
        "spdxElementId": "SPDXRef-DOCUMENT",
        "relationshipType": "DESCRIBES",
        "relatedSpdxElement": root_spdx_id,
    }
]
used_spdx_ids = {root_spdx_id}


def unique_spdx_id(prefix: str, raw: str) -> str:
    base = spdx_id(prefix, raw)
    candidate = base
    n = 2
    while candidate in used_spdx_ids:
        candidate = f"{base}-{n}"
        n += 1
    used_spdx_ids.add(candidate)
    return candidate


for art in artifacts:
    aid = unique_spdx_id("Artifact", art["name"])
    spdx_packages.append(
        {
            "SPDXID": aid,
            "name": art["name"],
            "versionInfo": version,
            "downloadLocation": f"https://github.com/monkeyweb-orion/monknux-distro/releases/download/v{version}/{art['name']}",
            "filesAnalyzed": False,
            "supplier": "Organization: Monknux OS",
            "licenseConcluded": "NOASSERTION",
            "licenseDeclared": "NOASSERTION",
            "checksums": [{"algorithm": "SHA256", "checksumValue": art["sha256"]}],
        }
    )
    spdx_relationships.append(
        {
            "spdxElementId": root_spdx_id,
            "relationshipType": "CONTAINS",
            "relatedSpdxElement": aid,
        }
    )

for pkg in cargo_pkgs:
    cid = unique_spdx_id("Cargo", f"{pkg['name']}-{pkg['version']}")
    purl = f"pkg:cargo/{urllib.parse.quote(pkg['name'], safe='')}@{urllib.parse.quote(pkg['version'], safe='')}"
    is_workspace = "source" not in pkg
    entry = {
        "SPDXID": cid,
        "name": pkg["name"],
        "versionInfo": pkg["version"],
        "downloadLocation": (
            f"https://github.com/monkeyweb-orion/monknux-distro"
            if is_workspace
            else f"https://crates.io/crates/{pkg['name']}/{pkg['version']}"
        ),
        "filesAnalyzed": False,
        "licenseConcluded": "MIT" if is_workspace else "NOASSERTION",
        "licenseDeclared": "MIT" if is_workspace else "NOASSERTION",
        "externalRefs": [
            {
                "referenceCategory": "PACKAGE-MANAGER",
                "referenceType": "purl",
                "referenceLocator": purl,
            }
        ],
    }
    if "checksum" in pkg:
        entry["checksums"] = [{"algorithm": "SHA256", "checksumValue": pkg["checksum"]}]
    spdx_packages.append(entry)
    spdx_relationships.append(
        {
            "spdxElementId": root_spdx_id,
            "relationshipType": "CONTAINS" if is_workspace else "DEPENDS_ON",
            "relatedSpdxElement": cid,
        }
    )

def parse_debian_source(source_field: str, pkg_name: str, pkg_ver: str):
    raw = source_field.strip()
    if not raw:
        return pkg_name, pkg_ver
    m = re.match(r'^([^\s(]+)\s*\(([^)]+)\)$', raw)
    if m:
        return m.group(1), m.group(2)
    return raw, pkg_ver


for deb in deb_pkgs:
    did = unique_spdx_id("Deb", f"{deb['name']}-{deb['version']}-{deb['arch']}")
    is_monknux = deb["name"].startswith("monknux-") or deb["name"] == "fwbull"
    ns = "monknux" if is_monknux else "debian"
    qualifiers = f"arch={urllib.parse.quote(deb['arch'], safe='')}"
    if not is_monknux:
        qualifiers += "&distro=debian-13"
    purl = (
        f"pkg:deb/{ns}/{urllib.parse.quote(deb['name'], safe='')}"
        f"@{urllib.parse.quote(deb['version'], safe='')}?{qualifiers}"
    )
    spdx_packages.append(
        {
            "SPDXID": did,
            "name": deb["name"],
            "versionInfo": deb["version"],
            "downloadLocation": (
                "https://apt.monknux.monkey.eng.br"
                if is_monknux
                else "http://deb.debian.org/debian"
            ),
            "filesAnalyzed": False,
            "supplier": f"Organization: {deb['maintainer']}" if deb["maintainer"] else "NOASSERTION",
            "licenseConcluded": "MIT" if is_monknux else "NOASSERTION",
            "licenseDeclared": "MIT" if is_monknux else "NOASSERTION",
            "externalRefs": [
                {
                    "referenceCategory": "PACKAGE-MANAGER",
                    "referenceType": "purl",
                    "referenceLocator": purl,
                }
            ],
        }
    )
    spdx_relationships.append(
        {
            "spdxElementId": root_spdx_id,
            "relationshipType": "CONTAINS",
            "relatedSpdxElement": did,
        }
    )

spdx_doc = {
    "spdxVersion": "SPDX-2.3",
    "dataLicense": "CC0-1.0",
    "SPDXID": "SPDXRef-DOCUMENT",
    "name": f"monknux-os-{version}",
    "documentNamespace": doc_namespace,
    "creationInfo": {
        "created": timestamp,
        "creators": [
            "Organization: Monknux OS",
            f"Tool: monknux-sbom-generator-{version}",
        ],
    },
    "packages": spdx_packages,
    "relationships": spdx_relationships,
}

# --- Build CycloneDX 1.5 JSON ---
serial_uuid = uuid.uuid5(uuid.NAMESPACE_URL, doc_namespace)
root_bom_ref = f"pkg:generic/monknux-os@{version}"
cdx_components = []
cdx_dep_refs = []

for art in artifacts:
    ref = f"artifact:{art['name']}"
    cdx_dep_refs.append(ref)
    cdx_components.append(
        {
            "type": "file",
            "bom-ref": ref,
            "name": art["name"],
            "version": version,
            "hashes": [{"alg": "SHA-256", "content": art["sha256"]}],
            "properties": [
                {"name": "monknux:artifact:path", "value": art["rel_path"]},
                {"name": "monknux:artifact:bytes", "value": str(art["size"])},
            ],
        }
    )

for pkg in cargo_pkgs:
    purl = f"pkg:cargo/{urllib.parse.quote(pkg['name'], safe='')}@{urllib.parse.quote(pkg['version'], safe='')}"
    cdx_dep_refs.append(purl)
    comp = {
        "type": "library",
        "bom-ref": purl,
        "name": pkg["name"],
        "version": pkg["version"],
        "purl": purl,
    }
    if "checksum" in pkg:
        comp["hashes"] = [{"alg": "SHA-256", "content": pkg["checksum"]}]
    if "source" not in pkg:
        comp["licenses"] = [{"license": {"id": "MIT"}}]
    cdx_components.append(comp)

cdx_debian_refs = []
for deb in deb_pkgs:
    is_monknux = deb["name"].startswith("monknux-") or deb["name"] == "fwbull"
    ns = "monknux" if is_monknux else "debian"
    qualifiers = f"arch={urllib.parse.quote(deb['arch'], safe='')}"
    if not is_monknux:
        qualifiers += "&distro=debian-13"
    purl = (
        f"pkg:deb/{ns}/{urllib.parse.quote(deb['name'], safe='')}"
        f"@{urllib.parse.quote(deb['version'], safe='')}?{qualifiers}"
    )
    props = [
        {"name": "debian:arch", "value": deb["arch"]},
        {"name": "debian:profiles", "value": ",".join(sorted(deb["profiles"]))},
    ]
    if is_monknux:
        cdx_dep_refs.append(purl)
    else:
        src_name, src_ver = parse_debian_source(deb["source"], deb["name"], deb["version"])
        props.extend(
            [
                {"name": "aquasecurity:trivy:PkgType", "value": "debian"},
                {"name": "aquasecurity:trivy:SrcName", "value": src_name},
                {"name": "aquasecurity:trivy:SrcVersion", "value": src_ver},
            ]
        )
        cdx_debian_refs.append(purl)
    comp = {
        "type": "library",
        "bom-ref": purl,
        "name": deb["name"],
        "version": deb["version"],
        "purl": purl,
        "properties": props,
    }
    if is_monknux:
        comp["licenses"] = [{"license": {"id": "MIT"}}]
    cdx_components.append(comp)

cdx_dependencies = [
    {
        "ref": root_bom_ref,
        "dependsOn": cdx_dep_refs,
    }
]
if cdx_debian_refs:
    debian_os_ref = "os:debian-13"
    cdx_components.insert(
        0,
        {
            "type": "operating-system",
            "bom-ref": debian_os_ref,
            "name": "debian",
            "version": "13",
        },
    )
    cdx_dep_refs.append(debian_os_ref)
    cdx_dependencies.append(
        {
            "ref": debian_os_ref,
            "dependsOn": cdx_debian_refs,
        }
    )

cdx_doc = {
    "$schema": "http://cyclonedx.org/schema/bom-1.5.schema.json",
    "bomFormat": "CycloneDX",
    "specVersion": "1.5",
    "serialNumber": f"urn:uuid:{serial_uuid}",
    "version": 1,
    "metadata": {
        "timestamp": timestamp,
        "tools": [
            {
                "vendor": "Monknux OS",
                "name": "monknux-sbom-generator",
                "version": version,
            }
        ],
        "component": {
            "type": "operating-system",
            "bom-ref": root_bom_ref,
            "name": "monknux-os",
            "version": version,
            "purl": root_bom_ref,
            "licenses": [{"license": {"id": "MIT"}}],
            "externalReferences": [
                {"type": "website", "url": "https://monknux.monkey.eng.br"},
                {"type": "vcs", "url": "https://github.com/monkeyweb-orion/monknux-distro"},
            ],
        },
    },
    "components": cdx_components,
    "dependencies": cdx_dependencies,
}

with open(spdx_out, "w", encoding="utf-8") as f:
    json.dump(spdx_doc, f, indent=2)
    f.write("\n")

with open(cdx_out, "w", encoding="utf-8") as f:
    json.dump(cdx_doc, f, indent=2)
    f.write("\n")

print(
    f"==> Generated SBOMs for Monknux OS {version} (git {git_sha}): "
    f"{len(artifacts)} release artifact(s), {len(cargo_pkgs)} Cargo crate(s), {len(deb_pkgs)} Debian package(s)"
)
print(f"    SPDX 2.3:      {spdx_out}")
print(f"    CycloneDX 1.5: {cdx_out}")
PYEOF
