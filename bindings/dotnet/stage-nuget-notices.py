"""Stage the license and attribution files for the native libraries in ActaDB's NuGet package."""

import argparse
import os
import shutil
import subprocess
import tempfile
import time
from pathlib import Path


def stage_notices(windows_gnu_notices):
    started = time.monotonic()
    root = Path(__file__).resolve().parents[2]
    target = root / "target"
    target.mkdir(exist_ok=True)
    output = target / "nuget-notices"
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")).expanduser()
    registry = cargo_home / "registry" / "src"

    print("Resolve the Rust packages for the native library (0s elapsed).", flush=True)
    packages = subprocess.check_output(
        [
            "cargo", "tree", "--locked", "-p", "actadb-ffi", "--edges", "normal,build",
            "--target", "all", "--prefix", "none", "--no-dedupe",
        ],
        cwd=root,
        text=True,
    )
    sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], cwd=root, text=True).strip())
    standard_library_notice = sysroot / "share" / "doc" / "rust" / "COPYRIGHT-library.html"
    if not standard_library_notice.is_file():
        raise SystemExit(f"Rust standard library copyright file is missing at {standard_library_notice}")

    crates = set()
    for package in packages.splitlines():
        name, version, *source = package.removesuffix(" (proc-macro)").split(maxsplit=2)
        if source:
            if name in {"actadb", "actadb-ffi"}:
                continue
            raise SystemExit(f"Cannot locate third-party notices for {package}")
        crates.add(f"{name}-{version.removeprefix('v')}")

    with tempfile.TemporaryDirectory(dir=target, prefix="nuget-notices-") as temporary:
        staged = Path(temporary) / "notices"
        staged.mkdir()
        shutil.copyfile(standard_library_notice, staged / "rust-standard-library.html")
        for crate in sorted(crates):
            matches = list(registry.glob(f"*/{crate}"))
            if len(matches) != 1:
                raise SystemExit(f"Expected one Cargo registry source for {crate}, found {len(matches)}")
            files = sorted(
                item for item in matches[0].iterdir()
                if item.is_file() and item.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE"))
            )
            if not files:
                raise SystemExit(f"No license or attribution files found for {crate}")
            crate_folder = staged / crate
            crate_folder.mkdir()
            for file in files:
                shutil.copyfile(file, crate_folder / file.name)

        toolchain_notice = ""
        if windows_gnu_notices is not None:
            shutil.copytree(windows_gnu_notices, staged / "windows-gnu-toolchain")
            toolchain_notice = (
                "The license and attribution files for the Windows x64 GNU toolchain "
                "are in `windows-gnu-toolchain/`.\n\n"
            )

        (staged / "README.md").write_text(
            "# Third-party notices\n\n"
            "The native library is built with the following Rust crates. Each directory "
            "contains the license and attribution files from that crate's source package. "
            "The Rust toolchain's standard library notices are in `rust-standard-library.html`.\n\n"
            + toolchain_notice
            + "".join(f"- `{crate}`\n" for crate in sorted(crates)),
            encoding="utf-8",
        )
        if output.is_symlink() or (output.exists() and not (output / "README.md").is_file()):
            raise SystemExit(f"Refusing to replace an unexpected notices path: {output}")
        if output.exists():
            shutil.rmtree(output)
        staged.rename(output)

    print(f"Staged notices for {len(crates)} crates and the Rust standard library ({time.monotonic() - started:.1f}s elapsed).")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--windows-gnu-notices", type=Path, help="directory of license and attribution files for the Windows GNU toolchain")
    stage_notices(parser.parse_args().windows_gnu_notices)
