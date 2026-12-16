# Apache NiFi Java core

This directory contains the Java reference for a future migration to Rust.
The migration map traces a FlowFile through the runtime. Use the compatibility
template to define a case for comparison. [Migration map](migration-map.md) · [Flow compatibility template](../docs/migration-plan.md#flow-compatibility-template)

## Source revisions and scope

| Source | Tag | Commit | Selection |
| --- | --- | --- | --- |
| [Apache NiFi](nifi/) | `rel/nifi-2.13.0` | [`cb93491d465e`](https://github.com/apache/nifi/commit/cb93491d465ebf77c5256a483149bd240d9f421e) | [1,827 files](nifi.paths) |
| [Apache NiFi API](nifi-api/) | `nifi-api-2.16.0` | [`eb40e3295bb4`](https://github.com/apache/nifi-api/commit/eb40e3295bb43e6176464420ea92dbbfa092935d) | [388 files](nifi-api.paths) |

The Java baseline is the stable Apache NiFi 2.13.0 release. The public API has
its own release cycle. The NiFi POM declares `nifi-api.version` as `2.16.0`.
[Apache NiFi downloads](https://nifi.apache.org/download/) · [NiFi POM](nifi/pom.xml)

- The complete core module includes its source, resources, and tests.
  [nifi-framework-core](nifi/nifi-framework-bundle/nifi-framework/nifi-framework-core/)
- Supporting modules cover internal contracts, components, sessions, repositories,
  serialization, prioritization, configuration, expression language, and test utilities.
- The architecture overview and developer guide are from the same source revision.
  [Architecture overview](nifi/nifi-docs/src/main/asciidoc/overview.adoc) · [Developer guide](nifi/nifi-docs/src/main/asciidoc/developer-guide.adoc)

This subset excludes the web interface, extension catalog, MiNiFi, and other
distribution modules. The POMs still reference some of those modules. Use a
full checkout of the pinned revision to build NiFi or run its Java tests.
The Cargo workspace uses only the packages under `crates/`.

## Integrity and provenance

The `nifi/` and `nifi-api/` trees preserve the original paths and file
contents. Each `.paths` file lists the complete directories and individual
files selected from its source repository. The checksum manifest records
all 2,215 imported files. [SHA256SUMS](SHA256SUMS)

To verify the local copy on macOS, run this command from the repository root.
A successful check produces no output.

```sh
(cd legacy && shasum -a 256 -c --quiet SHA256SUMS)
```

To compare the selection against Git, export the pinned revision using its path
list. The following commands export the NiFi subset to a temporary directory
and compare it with the local copy.

```sh
(
  set -eu
  tmp=$(mktemp -d)
  git clone --quiet --depth 1 --no-checkout --branch rel/nifi-2.13.0 \
    https://github.com/apache/nifi.git "$tmp/source"
  test "$(git -C "$tmp/source" rev-parse HEAD)" = cb93491d465ebf77c5256a483149bd240d9f421e
  mkdir "$tmp/copy"
  xargs git -C "$tmp/source" archive --format=tar --output="$tmp/nifi.tar" HEAD -- < legacy/nifi.paths
  tar -xf "$tmp/nifi.tar" -C "$tmp/copy"
  diff -qr legacy/nifi "$tmp/copy"
)
```

## Upstream licenses and notices

- Apache NiFi · [LICENSE](nifi/LICENSE) and [NOTICE](nifi/NOTICE)
- Apache NiFi API · [LICENSE](nifi-api/LICENSE) and [NOTICE](nifi-api/NOTICE)
