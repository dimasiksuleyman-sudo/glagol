"""Technical smoke test of the local T1 model. No transcript is logged."""
import argparse
import hashlib
import json
import socket
from pathlib import Path
from time import perf_counter

import ctranslate2
import psutil
import sentencepiece


def verify(folder, entries):
    for name, expected in entries.items():
        path = folder / name
        with path.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        if path.stat().st_size != expected["bytes"] or digest != expected["sha256"]:
            raise ValueError(f"Artifact mismatch: {name}")


def smoke(folder, network_probe):
    if network_probe:
        # A timeout or an unreachable test address does not prove isolation.
        with socket.socket() as client:
            client.settimeout(2)
            result = client.connect_ex(("192.0.2.1", 443))
        if result != 10013:
            raise RuntimeError(f"Expected Windows AppContainer WSAEACCES, got {result}")

    manifest = json.loads(Path(__file__).with_name("T1-artifacts.json").read_text("utf-8"))
    verify(folder, manifest["payload"])
    started = perf_counter()
    source = sentencepiece.SentencePieceProcessor(model_file=str(folder / "source.spm"))
    target = sentencepiece.SentencePieceProcessor(model_file=str(folder / "target.spm"))
    engine = ctranslate2.Translator(str(folder), device="cpu", compute_type="int8",
                                    inter_threads=1, intra_threads=4)
    loaded_ms = round(1000 * (perf_counter() - started), 1)
    calls = []
    for _ in range(2):
        started = perf_counter()
        pieces = source.encode("Сегодня утром открыли новое окно.", out_type=str) + ["</s>"]
        result = engine.translate_batch([pieces], beam_size=4, max_input_length=512,
                                        max_decoding_length=512)[0]
        output = target.decode(result.hypotheses[0])
        if not output.strip().encode("utf-8"):
            raise ValueError("Empty translation")
        calls.append(round(1000 * (perf_counter() - started), 1))
    return {"network_probe_denied": network_probe, "compute_type": engine.compute_type,
            "load_ms": loaded_ms, "call_ms": calls,
            "peak_working_set_bytes": psutil.Process().memory_info().peak_wset,
            "nonempty_utf8": True}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--require-network-denied", action="store_true")
    parser.add_argument("--report", type=Path)
    args = parser.parse_args()
    report = json.dumps(smoke(args.folder, args.require_network_denied), indent=2)
    if args.report:
        args.report.write_text(report + "\n", encoding="utf-8")
    else:
        print(report)
