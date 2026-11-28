"""CPU dictation fixtures and isolated runtime probes for GigaAM G2."""
import argparse
import base64
import ctypes as c
import hashlib
import json
import os
from pathlib import Path
import subprocess
from time import perf_counter
import wave

import numpy as np


RATE = 16000
SAPI_LINES = {
    "command": ("ru", "Открой заметки."),
    "details": ("ru", "Вера Иванова назначила встречу на двадцать восьмое ноября в пятнадцать тридцать. Сумма — две тысячи сорок рублей."),
    "mixed-ru": ("ru", "Открой проект в"),
    "mixed-en": ("en", "Visual Studio Code"),
    "mixed-tail": ("ru", "и сохрани файл."),
    "long-a": ("ru", "Сегодня мы проверяем локальную диктовку. Утром Вера Иванова отправила отчёт, а вечером Олег Петров должен его прочитать. После звонка запиши дату встречи и внеси её в календарь."),
    "long-b": ("ru", "Завтра мы обсудим два вопроса. Сначала сравним черновики, потом проверим ссылки и приложение к письму. Если найдёшь опечатку, открой документ, выдели слово и внеси правку."),
    "long-c": ("ru", "Проверь, сохранился ли последний абзац. Конец контрольной фразы."),
}
SOURCES = {
    "fleurs-ru": "ru-short.wav",
    "fleurs-ru-long": "ru-long.wav",
    "fleurs-en": "fleurs-en.wav",
}


def write_wave(path, pcm):
    with wave.open(str(path), "wb") as output:
        output.setparams((1, 2, RATE, 0, "NONE", "not compressed"))
        output.writeframes(pcm.astype("<i2").tobytes())


def read_wave(path):
    with wave.open(str(path), "rb") as source:
        assert (source.getnchannels(), source.getsampwidth(), source.getframerate()) == (1, 2, RATE), path
        return np.frombuffer(source.readframes(source.getnframes()), dtype="<i2")


def fixtures(root):
    corpus = root / "g2-corpus"
    corpus.mkdir(exist_ok=True)
    parts = {}
    for name, (lang, text) in SAPI_LINES.items():
        voice = "Microsoft Irina Desktop" if lang == "ru" else "Microsoft Zira Desktop"
        escaped_text = text.replace("'", "''")
        escaped_path = str(root / f"{name}-sapi.wav").replace("'", "''")
        code = f"""$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Speech
$s = New-Object System.Speech.Synthesis.SpeechSynthesizer
$s.SelectVoice('{voice}')
$f = New-Object System.Speech.AudioFormat.SpeechAudioFormatInfo(16000, 16, 1)
$s.SetOutputToWaveFile('{escaped_path}', $f)
$s.Speak('{escaped_text}')
$s.Dispose()"""
        encoded = base64.b64encode(code.encode("utf-16le")).decode("ascii")
        subprocess.run(["powershell.exe", "-NoProfile", "-EncodedCommand", encoded], check=True)
        parts[name] = read_wave(root / f"{name}-sapi.wav")

    pause = np.zeros(RATE * 2, dtype="<i2")
    details = parts["details"].astype(np.float64)
    # Seeded white noise, 8 dB SNR before PCM rounding.
    rng = np.random.default_rng(281126)
    noise = rng.normal(size=details.size)
    noise *= np.linalg.norm(details) / (np.linalg.norm(noise) * 10 ** (8 / 20))
    entries = {
        "command": parts["command"],
        "details": parts["details"],
        "quiet": np.rint(details / 8),
        "noise": np.rint(np.clip(details + noise, -32768, 32767)),
        "mixed": np.concatenate([parts["mixed-ru"], parts["mixed-en"], parts["mixed-tail"]]),
        "long-pauses": np.concatenate([parts["long-a"], pause, parts["long-b"], pause, parts["long-c"]]),
        "silence": pause,
    }
    for name, source in SOURCES.items():
        entries[name] = read_wave(root / "src" / "samples" / source)
    manifest = {}
    for name, pcm in sorted(entries.items()):
        path = corpus / f"{name}.wav"
        write_wave(path, pcm)
        manifest[name] = {
            "seconds": round(len(pcm) / RATE, 4),
            "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        }
    assert manifest["long-pauses"]["seconds"] > 24
    (corpus / "manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    print(json.dumps(manifest, indent=2))


def clips(corpus):
    manifest = json.loads((corpus / "manifest.json").read_text(encoding="utf-8"))
    for name, metadata in manifest.items():
        path = corpus / f"{name}.wav"
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        if digest != metadata["sha256"]:
            raise ValueError(f"Changed fixture {path}")
        pcm = read_wave(path)
        start = 0
        ranges = []
        while len(pcm) - start > 24 * RATE:
            points = range(start + 16 * RATE, start + 24 * RATE, 1600)
            # Same quiet-boundary search as Glagol. Use PCM integer energies.
            split = min(points, key=lambda i: np.square(pcm[i - 800 : i + 800], dtype=np.int64).sum())
            ranges.append(pcm[start:split])
            start = split
        ranges.append(pcm[start:])
        yield name, ranges


class LoadParamsV3(c.Structure):
    _fields_ = [("size", c.c_uint64), ("backend", c.c_int), ("device", c.c_void_p)]


class LoadParamsV4(LoadParamsV3):
    _fields_ = [("no_mmap", c.c_bool)]


class SessionParams(c.Structure):
    _fields_ = [("size", c.c_uint64), ("threads", c.c_int), ("kv_type", c.c_int), ("n_ctx", c.c_int32)]


def native(corpus, dll_path, weights, version, backend_request, repeats):
    start = perf_counter()
    dll_path = dll_path.resolve()
    with os.add_dll_directory(str(dll_path.parent)):
        lib = c.CDLL(str(dll_path))

        def api(name, restype, *argtypes):
            function = getattr(lib, "transcribe_" + name)
            function.restype = restype
            function.argtypes = argtypes
            return function

        assert api("version", c.c_char_p)().decode() == version
        load_type = {"0.2.3": LoadParamsV3, "0.4.1": LoadParamsV4}[version]
        abi_size = api("abi_struct_size", c.c_size_t, c.c_int)
        assert abi_size(0) == c.sizeof(load_type) and abi_size(1) == c.sizeof(SessionParams)
        api("log_set", None, c.c_void_p, c.c_void_p)(None, None)
        assert api("init_backends_default", c.c_int)() == 0
        load, options, session = load_type(), SessionParams(), c.c_void_p()
        api("model_load_params_init", None, c.POINTER(load_type))(c.byref(load))
        api("session_params_init", None, c.POINTER(SessionParams))(c.byref(options))
        load.backend = {"cpu": 1, "vulkan": 3}[backend_request]
        options.threads = 4
        open_model = api("open", c.c_int, c.c_char_p, c.POINTER(load_type), c.POINTER(SessionParams), c.POINTER(c.c_void_p))
        before_open = perf_counter()
        status = open_model(str(weights.resolve()).encode("utf-8"), c.byref(load), c.byref(options), c.byref(session))
        open_ms = (perf_counter() - before_open) * 1000
        if status != 0 or not session:
            raise RuntimeError(f"transcribe_open status {status}")
        close = api("session_free", None, c.c_void_p)
        try:
            model = api("get_model", c.c_void_p, c.c_void_p)(session)
            backend = api("model_backend", c.c_char_p, c.c_void_p)(model).decode()
            if not backend.lower().startswith(backend_request):
                raise RuntimeError(f"Expected {backend_request}, got {backend}")
            run = api("run", c.c_int, c.c_void_p, c.POINTER(c.c_float), c.c_int, c.c_void_p)
            full_text = api("full_text", c.c_char_p, c.c_void_p)

            def infer(segments):
                texts, statuses = [], []
                for pcm in segments:
                    code = run(session, pcm.ctypes.data_as(c.POINTER(c.c_float)), len(pcm), None)
                    statuses.append(code)
                    text = full_text(session) if code == 0 else b""
                    texts.append(text.decode("utf-8").strip() if text else "")
                return {"statuses": statuses, "parts": texts}

            startup_ms = (perf_counter() - start) * 1000
            return measure(corpus, infer, repeats, backend, startup_ms, open_ms)
        finally:
            close(session)


def official(corpus, directory, repeats):
    import torch
    from transformers import AutoModel

    torch.set_num_threads(4)
    start = perf_counter()
    model = AutoModel.from_pretrained(
        str(directory), trust_remote_code=True, local_files_only=True,
        device="cpu", fp16_encoder=False,
    ).eval()
    open_ms = (perf_counter() - start) * 1000

    def infer(segments):
        with torch.inference_mode():
            parts = []
            for pcm in segments:
                chunk = corpus.parent / f"segment-{directory.name}.wav"
                write_wave(chunk, np.rint(pcm * 32768))
                parts.append(model.transcribe(str(chunk))["e2e"].text.strip())
            return {"statuses": [0] * len(parts), "parts": parts}
    return measure(corpus, infer, repeats, "PyTorch CPU", open_ms, open_ms)


def onnx(corpus, directory, repeats):
    from sherpa_onnx import OfflineRecognizer

    start = perf_counter()
    recognizer = OfflineRecognizer.from_nemo_ctc(
        model=str(directory / "model.int8.onnx"),
        tokens=str(directory / "tokens.txt"),
        sample_rate=RATE,
        feature_dim=64,
        num_threads=4,
        provider="cpu",
    )
    open_ms = (perf_counter() - start) * 1000

    def infer(segments):
        parts = []
        for pcm in segments:
            stream = recognizer.create_stream()
            stream.accept_waveform(RATE, pcm)
            recognizer.decode_stream(stream)
            parts.append(stream.result.text.strip())
        return {"statuses": [0] * len(parts), "parts": parts}

    return measure(corpus, infer, repeats, "sherpa-onnx CPU", open_ms, open_ms)


def peak_working_set():
    class MemoryCounters(c.Structure):
        _fields_ = [
            ("size", c.c_ulong), ("page_faults", c.c_ulong),
            ("peak_working", c.c_size_t), ("working", c.c_size_t),
            ("peak_paged", c.c_size_t), ("paged", c.c_size_t),
            ("peak_nonpaged", c.c_size_t), ("nonpaged", c.c_size_t),
            ("pagefile", c.c_size_t), ("peak_pagefile", c.c_size_t),
        ]

    counters = MemoryCounters()
    counters.size = c.sizeof(counters)
    kernel = c.WinDLL("kernel32")
    kernel.GetCurrentProcess.restype = c.c_void_p
    result = kernel.K32GetProcessMemoryInfo(
        c.c_void_p(kernel.GetCurrentProcess()), c.byref(counters), counters.size
    )
    if not result:
        raise c.WinError()
    return counters.peak_working


def measure(corpus, infer, repeats, backend, startup_ms, open_ms):
    results, latencies = {}, {}
    for name, ranges in clips(corpus):
        pcm = [segment.astype(np.float32) / 32768 for segment in ranges]
        trials = []
        if repeats > 1:
            warmup = infer(pcm)
            if any(warmup["statuses"]):
                raise RuntimeError(f"{name}: warmup did not complete")
        for _ in range(repeats):
            start = perf_counter()
            result = infer(pcm)
            trials.append((perf_counter() - start) * 1000)
            if name in results and results[name] != result:
                raise RuntimeError(f"{name}: output differs on repeat")
            results[name] = result
        latencies[name] = trials
    return results, {
        "backend": backend, "startup_ms": startup_ms, "open_ms": open_ms,
        "peak_working_set_bytes": peak_working_set(), "latency_ms": latencies,
    }


def compare(root, left, right):
    def read(name):
        path = root / f"g2-{name}.json"
        return json.loads(path.read_text(encoding="utf-8"))

    left_rows, right_rows = read(left), read(right)
    if left_rows.keys() != right_rows.keys():
        raise ValueError("Fixture sets differ")
    exact, different = 0, []
    for name, lhs in left_rows.items():
        rhs = right_rows[name]
        if any(lhs["statuses"]) or any(rhs["statuses"]):
            raise ValueError(f"{name}: inference did not complete")
        if lhs["parts"] == rhs["parts"]:
            exact += 1
        else:
            different.append(name)
    print(f"Exact E2E matches: {exact}/{len(left_rows)}")
    print(f"Different clips: {', '.join(different) or 'none'}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--corpus", type=Path)
    parser.add_argument("--repeats", type=int, default=1)
    sub = parser.add_subparsers(dest="mode", required=True)
    sub.add_parser("fixtures")
    cli = sub.add_parser("native")
    cli.add_argument("name")
    cli.add_argument("version", choices=["0.2.3", "0.4.1"])
    cli.add_argument("dll", type=Path)
    cli.add_argument("weights", type=Path)
    cli.add_argument("--backend", choices=["cpu", "vulkan"], default="cpu")
    ref = sub.add_parser("official")
    ref.add_argument("name")
    ref.add_argument("directory", type=Path)
    reference_onnx = sub.add_parser("onnx")
    reference_onnx.add_argument("name")
    reference_onnx.add_argument("directory", type=Path)
    diff = sub.add_parser("compare")
    diff.add_argument("left")
    diff.add_argument("right")
    args = parser.parse_args()
    if args.mode == "fixtures":
        fixtures(args.root)
        return
    if args.mode == "compare":
        compare(args.root, args.left, args.right)
        return
    if args.repeats < 1:
        parser.error("--repeats must be positive")
    corpus = args.corpus or args.root / "g2-corpus"
    if args.mode == "native":
        results, timings = native(corpus, args.dll, args.weights, args.version, args.backend, args.repeats)
    elif args.mode == "official":
        results, timings = official(corpus, args.directory, args.repeats)
    else:
        results, timings = onnx(corpus, args.directory, args.repeats)
    prefix = "g2" if corpus.name == "g2-corpus" and args.repeats == 1 else "g3"
    path = args.root / f"{prefix}-{args.name}.json"
    path.write_text(json.dumps(results, ensure_ascii=False, indent=2), encoding="utf-8")
    if prefix == "g3":
        timings_path = args.root / f"g3-{args.name}-timings.json"
        timings_path.write_text(json.dumps(timings, indent=2), encoding="utf-8")
    print(f"{args.name}: {len(results)} clips, "
          f"{sum(any(value['statuses']) for value in results.values())} clips with errors")
    if any(any(value["statuses"]) for value in results.values()):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
