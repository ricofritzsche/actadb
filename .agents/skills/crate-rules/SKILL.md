---
name: crate-rules
description: Use for every change to a Cargo.toml or to Cargo.lock, for every change to the public interface of the crate `actadb`, for a README that crates.io shows, and for every task that prepares a release. Covers the manifest of a published crate, its dependencies, the content of the package, the public interface and versions, and publishing. Do not use for how the store works (see $event-store).
---

# Rules for a published crate

The crate `actadb` is built to be published on crates.io. These rules come from the Cargo Book. The chapters are listed at the end.

## Manifest

| Field | Rule |
|---|---|
| `name` | Only letters, numbers, `-` and `_`. On crates.io ASCII only and at most 64 characters. The library crate is named `actadb`. |
| `version` | 3 numeric parts. Required for publishing. An example crate sets none, and Cargo then uses `0.0.0`. |
| `description` | Plain text, no Markdown. Required by crates.io. |
| `license` | `MIT OR Apache-2.0`, set once in `[workspace.package]`. Required by crates.io. The texts are `LICENSE-APACHE` and `LICENSE-MIT` in the root. The folders of the published crates, `crates/actadb` and `crates/actadb-inspect`, have a symbolic link to both, so that they are part of their packages. |
| `repository` | `https://github.com/ricofritzsche/actadb`, set once in `[workspace.package]`. |
| `homepage` | `https://actadb.dev/`, the website, set once in `[workspace.package]`. |
| `readme` | When the field is not set, Cargo uses `README.md` in the folder of the package. crates.io shows this file as the page of the crate. |
| `keywords` | At most 5. Each one is ASCII, has at most 20 characters, starts with a letter or a number, and contains only letters, numbers, `_`, `-` and `+`. |
| `categories` | At most 5. Each one matches a slug from `https://crates.io/category_slugs` exactly. |
| `publish` | Not set for `actadb` and `actadb-inspect`. `publish = false` blocks publishing. Every crate under `examples/` sets it, and so does the interface crate `actadb-ffi`. |

Keys that every crate of the workspace shares are set in `[workspace.package]` of the root manifest and inherited with `<key>.workspace = true`.

An example crate is not published. Its manifest holds `name`, the inherited `edition` and `license`, `publish = false`, the dependency on `actadb` and the lints of the workspace. It holds no `version`, no `description` and no `repository`. The manifest of `personal-data` also holds the dependency on `duckdb` with its version.

The manifests of the example application follow the same rule and add the dependencies they need: a crate of the same application with `path`, an external crate with its version.

The interface crate `actadb-ffi` is not published either. Its manifest holds `name`, the inherited `edition` and `license`, `publish = false`, the crate type `cdylib` in `[lib]`, the dependency on `actadb` with `path` and `version`, `tempfile` in `[dev-dependencies]` and the lints of the workspace. It holds no `version`, no `description` and no `repository`.

## Dependencies

- A published crate depends only on crates from crates.io. crates.io rejects a dependency that has only `git` or only `path`.
- A dependency on another crate of this workspace names `path` and `version` together. Cargo uses the path inside the workspace, and the version from crates.io once the crate is published.
- A dependency in `[dev-dependencies]` without a `version` is left out of the published crate.
- The requirement `"0.2.3"` allows `>=0.2.3, <0.3.0`. The requirement `"1.2.3"` allows `>=1.2.3, <2.0.0`.
- `Cargo.lock` is committed.

## Content of the package

- `cargo package --list` shows the files that go into the package.
- Files that git ignores stay out of the package. So do the `target` folder and every folder with its own `Cargo.toml`.
- `Cargo.toml` and `Cargo.lock` are always part of the package.
- The package has at most 10 MB.
- No storage file and no other data file is part of the package.

## Public interface and versions

The public interface is what `crates/actadb/src/lib.rs` re-exports. A user of the crate compiles against it, so a change to it determines the next version.

| Change | Kind |
|---|---|
| Rename, move or remove a public item | Breaking |
| Add a public field to a struct whose fields are all public | Breaking |
| Add a private field to a struct whose fields are all public | Breaking |
| Add a variant to an enum that is not `#[non_exhaustive]` | Breaking |
| Add or remove a parameter of a public function | Breaking |
| Add a new public item | Compatible |

- While the version is `0.y.z`, a breaking change raises `y` and a compatible change raises `z`.
- The version is compared with the last published version. Before the first version is published, a change to the public interface does not change the version.
- A task changes a public item only when the prompt names the change. The task report names every changed public item and its kind from the table.
- A task changes the `version` only when the prompt gives the new version.

## README of a published crate

crates.io shows the `README.md` of a crate as its page. Its reader may have only the crate and not the repository.

- The README gives the command that gets the crate from crates.io: `cargo add actadb` for the library, `cargo install actadb-inspect` for the tool.
- A file of the crate is named by its path inside the folder of the crate, such as `src/lib.rs`, and not by its path from the root of the repository.
- A command that works only inside the repository is named as such.

## Publishing

- A published version is permanent. It cannot be overwritten, and its code cannot be removed.
- Only the human publishes. No task runs `cargo publish` without `--dry-run`, and no task runs `cargo login`, `cargo yank` or `cargo owner`.
- `cargo publish --dry-run` does all checks without the upload. A task runs it only when the prompt asks for it.

## Releases

A release is a version of `actadb` and `actadb-inspect` on crates.io. Both crates always carry the same version and are released together.

- A release happens when the human decides it. A commit, a push or a merge never releases anything.
- A change under `docs/`, `examples/`, `bindings/` or `crates/actadb-ffi/`, in a skill, in `AGENTS.md` or in the README of the repository needs no release. The website is live with the push to `main`.
- A change in a crate under `crates/`, including its `README.md`, reaches crates.io only with the next release.
- A task prepares a release only when the prompt asks for it and names the version. It sets the version in both crate manifests and in the dependency of `actadb-inspect` on `actadb`, adds the entry to `CHANGELOG.md`, and runs `cargo publish --dry-run -p actadb -p actadb-inspect`.
- `CHANGELOG.md` in the root has one entry per released version, the newest first. An entry has the version as its heading and a few lines on what changed for a user of the crates.
- The human does the rest on the release commit: `cargo publish -p actadb`, then `cargo publish -p actadb-inspect`, then the tag `v<version>`, then the push of the commit and the tag.

## Sources

The Cargo Book, `https://doc.rust-lang.org/stable/cargo/`:

- `reference/manifest.html`
- `reference/workspaces.html`
- `reference/specifying-dependencies.html`
- `reference/semver.html`
- `reference/publishing.html`
- `commands/cargo-publish.html`
- `guide/cargo-toml-vs-cargo-lock.html`
