#!/usr/bin/env bash
# Release artefacts for a PhairDLNA beta release (SUP-005, OPS-016, SEC-070).
#
# Produces, in target/dist:
#   phairdlna-<os>-<arch>.tar.gz  the release binary with the licence and the readme
#   phairdlna-source.tar.gz        the AGPL section 13 corresponding source of the build
#   phairdlna-sbom.cdx.json        the CycloneDX 1.5 software bill of materials
#   phairdlna-sbom.json            the same document under its historic path
#   <artefact>.sha256              one checksum file per artefact
#   SHA256SUMS.txt                 the checksums of every artefact in one list
#
# Why: AGPL-3.0 section 13 obliges every network user to be able to obtain the
# source of the exact running build at no charge (OPS-016), and SUP-005 obliges
# every release artefact to travel with a checksum and a bill of materials.
# A standard SBOM format lets a consumer parse the bill of materials without
# PhairDLNA specific knowledge, which is why the document is CycloneDX 1.5.
#
# Usage: scripts/generate-release-artefacts.sh [VERSION]
#   VERSION overrides the version in the archive names. It defaults to the
#   version of the phairdlna-cli crate, prefixed with "v" like the other
#   release scripts do.
set -euo pipefail

SCRIPT_VERSION="1.1.0"
SUBJECT_BIN="phairdlna-cli"
SUBJECT_CRATE="phairdlna-cli"

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${REPO_DIR}"

DIST_DIR="${REPO_DIR}/target/dist"
STAGING_DIR="${REPO_DIR}/target/dist-staging"

die() {
    echo "ERROR: $*" >&2
    exit 1
}

note() {
    echo "==> $*"
}

# The digest of a file as a bare hex string, independent of the tool in use.
sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    else
        shasum -a 256 "$1" | awk '{print $1}'
    fi
}

# Writes "<digest>  <file name>" next to the file, so that "sha256sum -c"
# verifies it from its own directory.
write_checksum_file() {
    local artefact="$1"
    local digest
    digest="$(sha256_of "${artefact}")"
    (
        cd "$(dirname "${artefact}")"
        printf '%s  %s\n' "${digest}" "$(basename "${artefact}")" > "$(basename "${artefact}").sha256"
    )
}

# The timestamp "touch -t" understands for the given epoch. BSD and GNU date
# disagree about the switch, so both are tried.
epoch_as_touch_stamp() {
    local epoch="$1"
    date -u -r "${epoch}" +%Y%m%d%H%M 2>/dev/null \
        || date -u -d "@${epoch}" +%Y%m%d%H%M 2>/dev/null \
        || die "cannot format epoch ${epoch} as a timestamp"
}

# A tar archive that depends on nothing but its contents: fixed owner, fixed
# timestamps, fixed order and a gzip stream without a name or a date. Two runs
# on the same input therefore produce the same bytes.
create_reproducible_tarball() {
    local staging="$1"
    local output="$2"
    shift 2
    local stamp
    stamp="$(epoch_as_touch_stamp "${SOURCE_DATE_EPOCH}")"
    local name
    for name in "$@"; do
        touch -t "${stamp}" "${staging}/${name}"
    done
    tar --format ustar --uid 0 --gid 0 --uname root --gname root --numeric-owner \
        -cf - -C "${staging}" "$@" | gzip -n -9 > "${output}"
}

note "Checking the build prerequisites"
PATH="${HOME}/.cargo/bin:${PATH}"
export PATH
command -v cargo >/dev/null 2>&1 || die "cargo not found; install the Rust toolchain or fix PATH"
command -v git >/dev/null 2>&1 || die "git not found; the source offer is built with git archive"
command -v python3 >/dev/null 2>&1 || die "python3 not found; the SBOM generator needs it"
command -v tar >/dev/null 2>&1 || die "tar not found"
command -v gzip >/dev/null 2>&1 || die "gzip not found"

CARGO_VERSION="$(sed -nE 's/^version = "([^"]+)"/\1/p' "${REPO_DIR}/crates/${SUBJECT_CRATE}/Cargo.toml" | head -n 1)"
[[ -n "${CARGO_VERSION}" ]] || die "cannot read the version from crates/${SUBJECT_CRATE}/Cargo.toml"
VERSION="${1:-${VERSION:-v${CARGO_VERSION}}}"

# The build stamps the archive with the commit time, so that two builds of the
# same commit produce the same archive.
SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct HEAD)}"
export SOURCE_DATE_EPOCH

REVISION="$(git rev-parse HEAD)"
SOURCE_DIRTY="false"
if ! git diff --quiet HEAD -- 2>/dev/null || ! git diff --cached --quiet HEAD -- 2>/dev/null \
    || [[ -n "$(git ls-files --others --exclude-standard)" ]]; then
    SOURCE_DIRTY="true"
    echo "WARNING: the working tree differs from ${REVISION}." >&2
    echo "WARNING: the source offer archives HEAD, not the working tree." >&2
    echo "WARNING: commit the change or build from a clean checkout before a release." >&2
fi

mkdir -p "${DIST_DIR}"
rm -rf "${STAGING_DIR}"
mkdir -p "${STAGING_DIR}"

echo "=== Generating release artefacts (SUP-005, OPS-016) ==="

note "Building ${SUBJECT_BIN} (--locked --release: reproducible)"
cargo build --locked --release --bin "${SUBJECT_BIN}"

CLI_BIN="${REPO_DIR}/target/release/${SUBJECT_BIN}"
[[ -f "${CLI_BIN}" ]] || die "binary ${CLI_BIN} not found after the build"

note "Reporting the built version"
"${CLI_BIN}" --version || echo "WARNING: the binary did not report its version"

OS_NAME="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH_NAME="$(uname -m)"
BINARY_TARBALL="${DIST_DIR}/phairdlna-${OS_NAME}-${ARCH_NAME}.tar.gz"
SOURCE_TARBALL="${DIST_DIR}/phairdlna-source.tar.gz"
SBOM_CDX="${DIST_DIR}/phairdlna-sbom.cdx.json"
SBOM_LEGACY="${DIST_DIR}/phairdlna-sbom.json"
CHECKSUM_LIST="${DIST_DIR}/SHA256SUMS.txt"

note "Packaging the binary, the licence and the readme"
cp "${CLI_BIN}" "${STAGING_DIR}/${SUBJECT_BIN}"
chmod 0755 "${STAGING_DIR}/${SUBJECT_BIN}"
cp "${REPO_DIR}/LICENSE" "${STAGING_DIR}/LICENSE"
cp "${REPO_DIR}/README.md" "${STAGING_DIR}/README.md"
create_reproducible_tarball "${STAGING_DIR}" "${BINARY_TARBALL}" \
    "${SUBJECT_BIN}" LICENSE README.md

note "Archiving the corresponding source (AGPL section 13, OPS-016)"
git archive --format=tar.gz --prefix="phairdlna-${VERSION}-src/" \
    -o "${SOURCE_TARBALL}" HEAD

# The offer is only complete when the licence, the lock file and the build
# recipe travel with it.
SOURCE_ENTRIES="$(tar -tzf "${SOURCE_TARBALL}")"
for required_entry in "phairdlna-${VERSION}-src/LICENSE" "phairdlna-${VERSION}-src/Cargo.lock" \
    "phairdlna-${VERSION}-src/Cargo.toml" "phairdlna-${VERSION}-src/crates/"; do
    grep -F -x -q -- "${required_entry}" <<< "${SOURCE_ENTRIES}" \
        || die "the source offer does not contain ${required_entry}"
done

note "Generating the CycloneDX 1.5 software bill of materials"
python3 - "${SBOM_CDX}" "${SBOM_LEGACY}" "${VERSION}" "${REVISION}" "${SOURCE_DIRTY}" "${SCRIPT_VERSION}" <<'PYTHON'
"""Writes the CycloneDX 1.5 bill of materials of a PhairDLNA release.

Why: SUP-005 requires a software bill of materials for every release artefact.
The document is generated from the cargo dependency graph, so it describes the
dependency tree that was actually built rather than a hand maintained list.
"""
import json
import os
import re
import subprocess
import sys
import uuid
from datetime import datetime, timezone

# The SPDX identifiers that Rust crates use. A crate with an identifier outside
# this list is reported by name instead, which keeps the document valid.
SPDX_LICENSES = frozenset({
    "0BSD", "AFL-1.1", "AFL-1.2", "AFL-2.0", "AFL-2.1", "AFL-3.0",
    "AGPL-1.0-only", "AGPL-1.0-or-later", "AGPL-3.0-only", "AGPL-3.0-or-later",
    "Apache-1.1", "Apache-2.0", "APSL-2.0", "Artistic-1.0", "Artistic-2.0",
    "BSD-1-Clause", "BSD-2-Clause", "BSD-2-Clause-Patent", "BSD-3-Clause",
    "BSD-3-Clause-Clear", "BSD-4-Clause", "BSL-1.0", "bzip2-1.0.6",
    "CC-BY-3.0", "CC-BY-4.0", "CC-BY-SA-4.0", "CC-BY-NC-4.0", "CC0-1.0",
    "CDDL-1.0", "CDDL-1.1", "CDLA-Permissive-1.0", "CDLA-Permissive-2.0",
    "CDLA-Sharing-1.0", "CPL-1.0", "curl", "ECL-2.0", "EPL-1.0", "EPL-2.0",
    "EUPL-1.1", "EUPL-1.2", "FSFAP", "GFDL-1.3-only",
    "GPL-1.0-only", "GPL-2.0-only", "GPL-2.0-or-later", "GPL-3.0-only",
    "GPL-3.0-or-later", "HPND", "ICU", "IJG", "ImageMagick", "IPA", "IPL-1.0",
    "ISC", "JSON", "LGPL-2.0-only", "LGPL-2.0-or-later", "LGPL-2.1-only",
    "LGPL-2.1-or-later", "LGPL-3.0-only", "LGPL-3.0-or-later", "libpng-2.0",
    "libtiff", "LiLiQ-P-1.1", "LPL-1.0", "LPL-1.02", "LPPL-1.3c", "MIT",
    "MIT-0", "MIT-Modern-Variant", "MPL-1.0", "MPL-1.1", "MPL-2.0", "MS-PL",
    "MS-RL", "NCSA", "ODbL-1.0", "OFL-1.1", "OpenSSL", "OSL-3.0", "PostgreSQL",
    "Python-2.0", "Python-2.0.1", "Ruby", "SSPL-1.0", "Unicode-DFS-2015",
    "Unicode-DFS-2016", "Unicode-3.0", "Unlicense", "UPL-1.0", "Vim", "W3C",
    "WTFPL", "X11", "Zlib", "ZPL-2.0", "ZPL-2.1",
})

SPDX_EXCEPTIONS = frozenset({
    "389-exception", "Autoconf-exception-2.0", "Autoconf-exception-3.0",
    "Bison-exception-2.2", "Bootloader-exception", "Classpath-exception-2.0",
    "CLISP-exception-2.0", "Font-exception-2.0", "GCC-exception-2.0",
    "GCC-exception-3.1", "GPL-3.0-linking-exception", "LGPL-3.0-linking-exception",
    "LLVM-exception", "LZMA-exception", "OCCT-exception-1.0",
    "OpenJDK-assembly-exception-1.0", "Qt-GPL-exception-1.0",
    "Qt-LGPL-exception-1.1", "u-boot-exception-2.0", "WxWindows-exception-3.1",
})

SUBJECT = "phairdlna-cli"

# The quoted fields of a package in the lock file.
LOCK_FIELD = re.compile(r'^(name|version|checksum) = "([^"]*)"$')


def cargo_metadata():
    """Returns the cargo metadata of the workspace.

    The offline attempt comes first so that the bill of materials never depends
    on a network round trip. The lock file is honoured in both attempts, so the
    dependency tree cannot change between the build and the bill of materials.
    """
    last_error = "cargo metadata did not run"
    for arguments in (["--locked", "--offline"], ["--locked"]):
        try:
            raw = subprocess.check_output(
                ["cargo", "metadata", "--format-version", "1", *arguments],
                stderr=subprocess.STDOUT,
            )
            return json.loads(raw.decode("utf-8"))
        except subprocess.CalledProcessError as error:
            last_error = error.output.decode("utf-8", "replace").strip()
    raise SystemExit(f"cargo metadata failed:\n{last_error}")

def purl_of(package):
    """The package URL of a cargo package, as the purl specification defines it."""
    return f"pkg:cargo/{package['name']}@{package['version']}"


def expression_atoms(expression):
    """Yields the licence atoms of an SPDX expression, ignoring the grouping."""
    without_parentheses = expression.replace("(", " ").replace(")", " ")
    for conjunction in without_parentheses.split(" AND "):
        for alternative in conjunction.split(" OR "):
            yield alternative.strip()


def is_spdx_expression(expression):
    """True when the expression is an SPDX expression with known identifiers."""
    if not expression:
        return False
    for atom in expression_atoms(expression):
        if " WITH " in atom:
            licence, _, exception = atom.partition(" WITH ")
            if licence not in SPDX_LICENSES or exception not in SPDX_EXCEPTIONS:
                return False
        elif atom not in SPDX_LICENSES:
            return False
    return True


def licenses_of(package):
    """The CycloneDX licences of a package.

    A single known identifier becomes a licence with an identifier, a known
    expression stays an expression, and everything else is reported by name so
    that the document remains valid for a consumer.
    """
    licence = (package.get("license") or "").strip()
    if not licence:
        licence = (package.get("license_file") or "").strip()
    if not licence:
        return []
    if licence in SPDX_LICENSES:
        return [{"license": {"id": licence}}]
    if is_spdx_expression(licence):
        return [{"expression": licence}]
    return [{"license": {"name": licence}}]


def lock_checksums():
    """The SHA-256 sums of the crate archives, as recorded in the lock file."""
    checksums = {}
    path = "Cargo.lock"
    if not os.path.exists(path):
        return checksums
    name = None
    version = None
    with open(path, "r", encoding="utf-8") as handle:
        for line in handle:
            # The lock file also carries a version of its own format, so only
            # the quoted fields of a package are of interest here.
            match = LOCK_FIELD.match(line.strip())
            if match is None:
                continue
            field, value = match.groups()
            if field == "name":
                name = value
            elif field == "version":
                version = value
            elif name and version:
                checksums[(name, version)] = value
    return checksums


def component_type(package):
    """The CycloneDX component type of a package: a binary is an application."""
    kinds = {kind for target in package.get("targets", []) for kind in target.get("kind", [])}
    return "application" if "bin" in kinds else "library"


def external_references(package):
    """The external references of a package: the repository and the download."""
    references = []
    if package.get("repository"):
        references.append({"type": "vcs", "url": package["repository"]})
    if package.get("source"):
        references.append({
            "type": "distribution",
            "url": f"https://crates.io/api/v1/crates/{package['name']}/{package['version']}/download",
        })
    return references


def required_package_ids(metadata, subject_id):
    """The packages the shipped binary needs, following the normal dependencies."""
    nodes = {node["id"]: node for node in metadata.get("resolve", {}).get("nodes", [])}
    required = set()
    pending = [subject_id]
    while pending:
        node = nodes.get(pending.pop())
        if node is None:
            continue
        for dependency in node.get("deps", []):
            kinds = {kind.get("kind") for kind in dependency.get("dep_kinds", [])}
            # A development dependency is not part of the shipped binary.
            if kinds and kinds <= {"dev"}:
                continue
            if dependency["pkg"] not in required:
                required.add(dependency["pkg"])
                pending.append(dependency["pkg"])
    return required


def build_bom(metadata, version, revision, dirty, script_version):
    """Builds the CycloneDX document of the release."""
    packages = metadata["packages"]
    by_id = {package["id"]: package for package in packages}
    subject = next(
        (package for package in packages if package["name"] == SUBJECT),
        None,
    )
    if subject is None:
        raise SystemExit(f"the workspace does not contain the crate {SUBJECT}")

    required = required_package_ids(metadata, subject["id"])
    checksums = lock_checksums()

    components = []
    for package in sorted(packages, key=lambda item: (item["name"], item["version"])):
        # The subject is described by the metadata, and a bom-ref is unique
        # inside the document, so it is not repeated in the component list.
        if package["id"] == subject["id"]:
            continue
        component = {
            "type": component_type(package),
            "bom-ref": purl_of(package),
            "name": package["name"],
            "version": package["version"],
            "scope": "required" if package["id"] in required else "optional",
            "purl": purl_of(package),
            "licenses": licenses_of(package),
        }
        if package.get("description"):
            component["description"] = package["description"]
        checksum = checksums.get((package["name"], package["version"]))
        if checksum:
            component["hashes"] = [{"alg": "SHA-256", "content": checksum}]
        references = external_references(package)
        if references:
            component["externalReferences"] = references
        components.append(component)

    subject_component = {
        "type": component_type(subject),
        "bom-ref": purl_of(subject),
        "name": subject["name"],
        "version": subject["version"],
        "scope": "required",
        "purl": purl_of(subject),
        "licenses": licenses_of(subject),
    }
    if subject.get("description"):
        subject_component["description"] = subject["description"]
    references = external_references(subject)
    if references:
        subject_component["externalReferences"] = references

    # Every component of the document needs an entry in the dependency graph.
    dependencies = []
    nodes = {node["id"]: node for node in metadata.get("resolve", {}).get("nodes", [])}
    for package in packages:
        depends_on = []
        for dependency in nodes.get(package["id"], {}).get("deps", []):
            target = by_id.get(dependency["pkg"])
            if target is None:
                continue
            reference = purl_of(target)
            if reference not in depends_on:
                depends_on.append(reference)
        dependencies.append({"ref": purl_of(package), "dependsOn": sorted(depends_on)})
    dependencies.sort(key=lambda entry: entry["ref"])

    return {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "serialNumber": f"urn:uuid:{uuid.uuid4()}",
        "version": 1,
        "metadata": {
            "timestamp": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
            "lifecycles": [{"phase": "build"}],
            "tools": [{
                "vendor": "PhairDLNA",
                "name": "generate-release-artefacts",
                "version": script_version,
            }],
            "component": subject_component,
            "properties": [
                {"name": "phairdlna:release:version", "value": version},
                {"name": "phairdlna:source:revision", "value": revision},
                {"name": "phairdlna:source:dirty", "value": dirty},
                {"name": "phairdlna:build:profile", "value": "release"},
                {"name": "phairdlna:build:locked", "value": "true"},
            ],
        },
        "components": components,
        "dependencies": dependencies,
    }


def main():
    sbom_path, legacy_path, version, revision, dirty, script_version = sys.argv[1:7]
    metadata = cargo_metadata()
    bom = build_bom(metadata, version, revision, dirty, script_version)
    document = json.dumps(bom, indent=2, sort_keys=False) + "\n"
    for path in (sbom_path, legacy_path):
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(document)
    print(
        f"SBOM written to {sbom_path} and {legacy_path} "
        f"({len(bom['components'])} components)"
    )


if __name__ == "__main__":
    main()
PYTHON

note "Computing the SHA-256 checksums"
ARTEFACTS=("${BINARY_TARBALL}" "${SOURCE_TARBALL}" "${SBOM_CDX}" "${SBOM_LEGACY}")
for artefact in "${ARTEFACTS[@]}"; do
    write_checksum_file "${artefact}"
done
(
    cd "${DIST_DIR}"
    : > "${CHECKSUM_LIST}"
    for artefact in "${ARTEFACTS[@]}"; do
        printf '%s  %s\n' "$(sha256_of "${artefact}")" "$(basename "${artefact}")" >> "${CHECKSUM_LIST}"
    done
)

note "Verifying the artefacts"
gzip -t "${BINARY_TARBALL}" || die "the binary tarball is not a valid gzip archive"
gzip -t "${SOURCE_TARBALL}" || die "the source tarball is not a valid gzip archive"
tar -tzf "${BINARY_TARBALL}" >/dev/null || die "the binary tarball cannot be read"
tar -tzf "${SOURCE_TARBALL}" >/dev/null || die "the source tarball cannot be read"
(
    cd "${DIST_DIR}"
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum -c "${CHECKSUM_LIST}"
    else
        shasum -a 256 -c "${CHECKSUM_LIST}"
    fi
) || die "the checksums do not verify"

python3 - "${SBOM_CDX}" <<'PYTHON'
"""Checks that the generated bill of materials is a usable CycloneDX document.

Why: a bill of materials that no consumer can parse is worse than none, so the
release fails when the document does not carry the expected structure.
"""
import json
import sys

path = sys.argv[1]
with open(path, "r", encoding="utf-8") as handle:
    document = json.load(handle)

for key in ("bomFormat", "specVersion", "serialNumber", "metadata", "components"):
    if key not in document:
        raise SystemExit(f"the SBOM has no {key} field")
if document["bomFormat"] != "CycloneDX":
    raise SystemExit(f"the SBOM format is {document['bomFormat']}, not CycloneDX")
if document["specVersion"] != "1.5":
    raise SystemExit(f"the SBOM spec version is {document['specVersion']}, not 1.5")
if not document["serialNumber"].startswith("urn:uuid:"):
    raise SystemExit(f"the SBOM serial number is {document['serialNumber']}")
if "component" not in document["metadata"]:
    raise SystemExit("the SBOM metadata has no component")

for component in document["components"]:
    for key in ("type", "name", "version", "purl", "licenses"):
        if key not in component:
            raise SystemExit(f"the component {component.get('name')} has no {key} field")
    if not component["licenses"]:
        raise SystemExit(f"the component {component['name']} has no licence")

# A bom-ref identifies one component, so it must not be used twice.
references = [entry["ref"] for entry in document.get("dependencies", [])]
if len(references) != len(set(references)):
    raise SystemExit("the dependency graph uses a bom-ref twice")
for component in document["components"]:
    if component["bom-ref"] not in references:
        raise SystemExit(f"the component {component['name']} is missing from the dependency graph")
if document["metadata"]["component"]["bom-ref"] not in references:
    raise SystemExit("the subject of the SBOM is missing from the dependency graph")

print(f"SBOM verified: {len(document['components'])} components, "
      f"serial number {document['serialNumber']}")
PYTHON

rm -rf "${STAGING_DIR}"

echo "=== SUCCESS: release artefacts generated in ${DIST_DIR} ==="
ls -la "${DIST_DIR}"
echo
echo "The AGPL section 13 source offer is ${SOURCE_TARBALL#"${REPO_DIR}/"} (prefix phairdlna-${VERSION}-src/)."
echo "Verify every artefact with: (cd ${DIST_DIR} && sha256sum -c SHA256SUMS.txt)"
