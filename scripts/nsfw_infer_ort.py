#!/usr/bin/env python3
"""Offline CPU ONNX NSFW inference helper for COSM-TAGG (adapter-nsfw).
Zero network access; invoked as a local subprocess with pinned model & SHA-256.
Supports:
  --serve <model.onnx> <size> [expected_sha256]
  <model.onnx> <size> <image_path>
"""
import hashlib, json, sys, time
import numpy as np
import onnxruntime as ort
from PIL import Image

# Guard against decompression-bomb images (Glimmer B-017 audit).
Image.MAX_IMAGE_PIXELS = 64_000_000


def verify_sha256(path: str, expected: str) -> None:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while chunk := f.read(1024 * 1024):
            h.update(chunk)
    actual = h.hexdigest()
    if actual.lower() != expected.lower():
        raise ValueError(f"model_sha256_mismatch: expected={expected} actual={actual}")


def load_session(model_path: str):
    t0 = time.perf_counter()
    sess = ort.InferenceSession(model_path, providers=["CPUExecutionProvider"])
    load_ms = (time.perf_counter() - t0) * 1000.0
    in_name = sess.get_inputs()[0].name
    return sess, in_name, load_ms


def infer_one(sess, in_name: str, size: int, img_path: str):
    img = Image.open(img_path).convert("RGB").resize((size, size))
    arr = (np.asarray(img, dtype=np.float32) / 255.0 - 0.5) / 0.5
    inp = np.transpose(arr, (2, 0, 1))[None, ...]
    t1 = time.perf_counter()
    logits = sess.run(None, {in_name: inp})[0][0]
    infer_ms = (time.perf_counter() - t1) * 1000.0
    e = np.exp(logits - np.max(logits))
    probs = e / e.sum()
    return float(probs[0]), float(probs[1]), infer_ms


def main() -> int:
    if len(sys.argv) in (4, 5) and sys.argv[1] == "--serve":
        model_path = sys.argv[2]
        try:
            size = int(sys.argv[3])
            if len(sys.argv) == 5 and sys.argv[4]:
                verify_sha256(model_path, sys.argv[4])
            sess, in_name, load_ms = load_session(model_path)
        except Exception as exc:
            print(json.dumps({"ready": False, "error": str(exc)}), flush=True)
            return 1
        print(json.dumps({"ready": True, "load_ms": round(load_ms, 2)}), flush=True)
        for line in sys.stdin:
            img_path = line.strip()
            if not img_path:
                continue
            try:
                sfw, nsfw, infer_ms = infer_one(sess, in_name, size, img_path)
                print(
                    json.dumps({
                        "sfw": sfw,
                        "nsfw": nsfw,
                        "infer_ms": round(infer_ms, 2),
                    }),
                    flush=True,
                )
            except Exception as exc:
                print(json.dumps({"error": str(exc)}), flush=True)
        return 0

    if len(sys.argv) == 4:
        try:
            model_path, size, img_path = sys.argv[1], int(sys.argv[2]), sys.argv[3]
            sess, in_name, load_ms = load_session(model_path)
            sfw, nsfw, infer_ms = infer_one(sess, in_name, size, img_path)
        except Exception as exc:
            print(json.dumps({"error": str(exc)}), flush=True)
            return 1
        print(
            json.dumps({
                "sfw": sfw,
                "nsfw": nsfw,
                "load_ms": round(load_ms, 2),
                "infer_ms": round(infer_ms, 2),
            }),
            flush=True,
        )
        return 0

    print(json.dumps({"error": "invalid arguments"}), flush=True)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
