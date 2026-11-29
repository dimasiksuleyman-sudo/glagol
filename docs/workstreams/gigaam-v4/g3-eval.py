"""Prepare a fixed FLEURS Russian sample and score GigaAM G3 results."""
import argparse
from collections import Counter
import hashlib
import io
import json
from pathlib import Path
import random
import re
import statistics
import tarfile
import wave

FLEURS_SHA = "8a0d6a0d23c3421f50c575bcf65d875cd19dadae2f7cabb415024f81b65178b1"
TSV_SHA = "cd54f261220f49afbb4c128633a737eca4a22f6c0a8233d3cc891478d06676e6"
RATE = 16000


def verify(path, expected):
    with path.open("rb") as handle:
        if hashlib.file_digest(handle, "sha256").hexdigest() != expected:
            raise ValueError(f"Unexpected SHA-256: {path}")


def prepare(root):
    import numpy as np
    import soundfile as sf

    tsv = root / "fleurs-ru_ru-test.tsv"
    audio = root / "fleurs-ru-test.tar.gz"
    verify(tsv, TSV_SHA)
    verify(audio, FLEURS_SHA)
    corpus = root / "g3-corpus"
    corpus.mkdir(exist_ok=True)
    rows = [line.split("\t") for line in tsv.read_text(encoding="utf-8").splitlines()]
    selected, used = {}, set()
    for low, high in ((4, 8), (8, 12), (12, 18), (18, 34)):
        for speaker in ("FEMALE", "MALE"):
            group = [
                row for row in rows
                if row[6] == speaker and low * RATE <= int(row[5]) < high * RATE
                and row[1] not in {"2668014690611039917.wav", "10388523902227354213.wav"}
            ]
            group.sort(key=lambda row: hashlib.sha256(row[1].encode()).digest())
            added = 0
            for row in group:
                utterance, filename, raw, normalized = row[:4]
                if utterance in used:
                    continue
                if not re.fullmatch(r"\d+\.wav", filename):
                    raise ValueError(f"Unexpected fixture name {filename}")
                selected[filename] = (utterance, raw, normalized, speaker)
                used.add(utterance)
                added += 1
                if added == 3:
                    break
            if added != 3:
                raise ValueError(f"Insufficient clips for {low}–{high}s {speaker}")
    manifest, references = {}, {}
    with tarfile.open(audio, mode="r|gz") as archive:
        for member in archive:
            filename = Path(member.name).name
            if filename not in selected:
                continue
            if not member.isfile():
                raise ValueError(f"Invalid archive member {member.name}")
            with archive.extractfile(member) as handle:
                data = handle.read()
            samples, sample_rate = sf.read(io.BytesIO(data), dtype="float64")
            pcm = np.rint(np.clip(samples * 32768, -32768, 32767)).astype("<i2")
            if sample_rate != RATE or pcm.ndim != 1:
                raise ValueError(f"Unexpected WAV format {filename}")
            if np.max(np.abs(samples)) < 0.01 or not np.isfinite(samples).all():
                raise ValueError(f"Missing usable speech signal: {filename}")
            duration = len(pcm) / RATE
            clip_id = Path(filename).stem
            path = corpus / filename
            with wave.open(str(path), "wb") as output:
                output.setparams((1, 2, RATE, 0, "NONE", "not compressed"))
                output.writeframes(pcm.tobytes())
            utterance, raw, normalized, speaker = selected.pop(filename)
            manifest[clip_id] = {
                "seconds": duration, "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
                "utterance_id": utterance, "speaker": speaker,
            }
            references[clip_id] = {"raw": raw, "normalized": normalized}
            if not selected:
                break
    if selected:
        raise ValueError(f"Missing clips: {sorted(selected)}")
    (corpus / "manifest.json").write_text(json.dumps(manifest, indent=2, sort_keys=True), encoding="utf-8")
    (corpus / "references.json").write_text(json.dumps(references, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"FLEURS ru_ru: {len(manifest)} clips, {sum(row['seconds'] for row in manifest.values()):.2f}s")


def tokens(text):
    # Case-fold, treat ё/е alike, retain internal hyphens and literal numbers.
    return re.findall(r"[^\W_]+(?:-[^\W_]+)*", text.casefold().replace("ё", "е"))


def alignment(reference, actual):
    costs = [[0] * (len(actual) + 1) for _ in range(len(reference) + 1)]
    costs[0] = list(range(len(actual) + 1))
    for i, expected in enumerate(reference, 1):
        costs[i][0] = i
        for j, word in enumerate(actual, 1):
            costs[i][j] = min(
                costs[i - 1][j - 1] + (expected != word),
                costs[i - 1][j] + 1, costs[i][j - 1] + 1,
            )
    i, j = len(reference), len(actual)
    errors = Counter()
    while i or j:
        if i and j:
            changed = reference[i - 1] != actual[j - 1]
            if costs[i][j] == costs[i - 1][j - 1] + changed:
                errors["S"] += changed
                i, j = i - 1, j - 1
                continue
        if i and costs[i][j] == costs[i - 1][j] + 1:
            errors["D"] += 1
            i -= 1
        else:
            errors["I"] += 1
            j -= 1
    return errors


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def quality(root, models):
    references = read(root / "g3-corpus/references.json")
    lengths = [len(tokens(row["normalized"])) for row in references.values()]
    totals, result = {}, {}
    for name in models:
        predictions = read(root / f"g3-{name}.json")
        if predictions.keys() != references.keys() or any(any(row["statuses"]) for row in predictions.values()):
            raise ValueError(f"Invalid inference result {name}")
        errors, per_clip, punctuation = Counter(), [], 0
        for clip_id, reference in references.items():
            actual = " ".join(predictions[clip_id]["parts"])
            edits = alignment(tokens(reference["normalized"]), tokens(actual))
            errors.update(edits)
            per_clip.append(sum(edits.values()))
            punctuation += sum(alignment(
                re.findall(r"[.,!?;:]", reference["raw"]),
                re.findall(r"[.,!?;:]", actual),
            ).values())
        result[name] = dict(S=errors["S"], D=errors["D"], I=errors["I"],
                            words=sum(lengths), wer_pct=round(100 * sum(per_clip) / sum(lengths), 3),
                            punctuation_edits=punctuation)
        totals[name] = per_clip
    baseline = models[0]
    rng = random.Random(281126)
    samples = [rng.choices(range(len(lengths)), k=len(lengths)) for _ in range(10000)]
    for name in models[1:]:
        differences = sorted(
            100 * sum(totals[name][i] - totals[baseline][i] for i in sample)
            / sum(lengths[i] for i in sample)
            for sample in samples
        )
        result[name]["paired_95pct_ci_pp"] = [round(differences[i], 3) for i in (249, 9749)]
    print(json.dumps(result, indent=2))


def latency(root, models):
    manifest = read(root / "g2-corpus/manifest.json")
    # FLEURS EN is diagnostic and silence is rejected by the dictation pipeline.
    included = manifest.keys() - {"fleurs-en", "silence"}
    result = {}
    for name in models:
        data = read(root / f"g3-{name}-timings.json")
        row = {}
        for key in sorted(included):
            samples = data["latency_ms"][key]
            if len(samples) < 3:
                raise ValueError(f"Need three warmed trials: {name}/{key}")
            median = statistics.median(samples)
            row[key] = [round(median, 1), round(min(samples), 1), round(max(samples), 1),
                        round(median / (manifest[key]["seconds"] * 1000), 4)]
        result[name] = {
            "backend": data["backend"], "startup_ms": round(data["startup_ms"], 1),
            "open_ms": round(data["open_ms"], 1),
            "peak_working_set_mib": round(data["peak_working_set_bytes"] / 1024**2, 1),
            "median_rtf": round(statistics.median(item[3] for item in row.values()), 4),
            "clips": row,
        }
    print(json.dumps(result, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("mode", choices=["prepare", "quality", "latency"])
    parser.add_argument("models", nargs="*")
    args = parser.parse_args()
    if args.mode == "prepare":
        prepare(args.root)
    elif len(args.models) < 1:
        parser.error("Provide at least one run label")
    elif args.mode == "quality":
        quality(args.root, args.models)
    else:
        latency(args.root, args.models)


if __name__ == "__main__":
    main()
