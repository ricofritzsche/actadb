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
| `license` | `MIT OR Apache-2.0`, set once in `[workspace.package]`. Required by crates.io. The texts are `LICENSE-APACHE` and `LICENSE-MIT` in the root. Every crate folder under `crates/` has a symbolic link to both, so that they are part of its package. |
| `repository` | `https://github.com/ricofritzsche/actadb`, set once in `[workspace.package]`. |
| `homepage` | `https://ricofritzsche.github.io/actadb/`, the website, set once in `[workspace.package]`. |
| `readme` | When the field is not set, Cargo uses `README.md` in the folder of the package. crates.io shows this file as the page of the crate. |
| `keywords` | At most 5. Each one is ASCII, has at most 20 characters, starts with a letter or a number, and contains only letters, numbers, `_`, `-` and `+`. |
| `categories` | At most 5. Each one matches a slug from `https://crates.io/category_slugs` exactly. |
| `publish` | Not set for the crates under `crates/`. `publish = false` blocks publishing, and every example crate under `examples/` sets it. |

Keys that every crate of the workspace shares are set in `[workspace.package]` of the root manifest and inherited with `<key>.workspace = true`.

An example crate is not published. Its manifest holds `name`, the inherited `edition` and `license`, `publish = false`, the dependency on `actadb` and the lints of the workspace. It holds no `version`, no `description` and no `repository`.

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

## Publishing

- A published version is permanent. It cannot be overwritten, and its code cannot be removed.
- Only the human publishes. No task runs `cargo publish` without `--dry-run`, and no task runs `cargo login`, `cargo yank` or `cargo owner`.
- `cargo publish --dry-run` does all checks without the upload. A task runs it only when the prompt asks for it.

## Sources

The Cargo Book, `https://doc.rust-lang.org/stable/cargo/`:

- `reference/manifest.html`
- `reference/workspaces.html`
- `reference/specifying-dependencies.html`
- `reference/semver.html`
- `reference/publishing.html`
- `commands/cargo-publish.html`
- `guide/cargo-toml-vs-cargo-lock.html`
