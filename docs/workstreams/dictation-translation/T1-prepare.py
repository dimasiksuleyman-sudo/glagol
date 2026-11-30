"""Build the pinned T1 payload on Windows x64 in an isolated Python environment."""
import argparse
import hashlib
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

DOC = Path(__file__).resolve().parent
MANIFEST = json.loads((DOC / "T1-artifacts.json").read_text(encoding="utf-8"))


def check(path, record):
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    if path.stat().st_size != record["bytes"] or digest != record["sha256"]:
        raise ValueError(f"Unexpected file size or hash: {path}")


def download(url, path, record):
    if path.exists():
        check(path, record)
        return
    partial = path.with_suffix(path.suffix + ".part")
    subprocess.run(["curl.exe", "-fsSL", "--retry", "2", url, "-o", str(partial)], check=True)
    check(partial, record)
    partial.replace(path)


def prepare(root):
    root.mkdir(parents=True, exist_ok=True)
    source = root / "source"
    source.mkdir(exist_ok=True)
    base = f"https://huggingface.co/{MANIFEST['source_repo']}/resolve/{MANIFEST['source_revision']}"
    for name, record in MANIFEST["source"].items():
        download(f"{base}/{name}", source / name, record)

    bundle = root / "model-int8"
    if bundle.exists():
        for name, record in MANIFEST["payload"].items():
            check(bundle / name, record)
        return bundle

    with tempfile.TemporaryDirectory(dir=root) as temp:
        pending = Path(temp) / "model-int8"
        converter = Path(sys.executable).with_name("ct2-transformers-converter.exe")
        subprocess.run([str(converter), "--model", str(source), "--output_dir", str(pending),
                        "--quantization", "int8", "--copy_files", "source.spm", "target.spm"],
                       env={**os.environ, "HF_HUB_OFFLINE": "1", "OMP_NUM_THREADS": "1",
                            "PYTHONHASHSEED": "0"}, check=True)
        notice = (DOC / "T1-NOTICE.txt").read_text(encoding="utf-8")
        (pending / "NOTICE.txt").write_bytes(notice.encode("utf-8"))
        download("https://creativecommons.org/licenses/by/4.0/legalcode.txt",
                 pending / "CC-BY-4.0.txt", MANIFEST["payload"]["CC-BY-4.0.txt"])
        for name, record in MANIFEST["payload"].items():
            check(pending / name, record)
        pending.rename(bundle)
    return bundle


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    print(prepare(parser.parse_args().root.resolve()))
