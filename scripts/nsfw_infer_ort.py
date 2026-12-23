#!/usr/bin/env python3
"""Offline CPU ONNX NSFW inference helper for COSM-TAGG (adapter-nsfw).
Zero network access; invoked as a local subprocess with pinned model & SHA-256.
"""
import json, sys, time
import numpy as np
import onnxruntime as ort
from PIL import Image

def main() -> int:
    if len(sys.argv) != 4:
        print(json.dumps({"error": "usage: nsfw_infer_ort.py <model.onnx> <size> <image_path>"}))
        return 2
    model_path, size_str, img_path = sys.argv[1], sys.argv[2], sys.argv[3]
    size = int(size_str)

    t0 = time.perf_counter()
    sess = ort.InferenceSession(model_path, providers=["CPUExecutionProvider"])
    load_ms = (time.perf_counter() - t0) * 1000.0

    in_name = sess.get_inputs()[0].name
    img = Image.open(img_path).convert("RGB").resize((size, size))
    arr = (np.asarray(img, dtype=np.float32) / 255.0 - 0.5) / 0.5
    inp = np.transpose(arr, (2, 0, 1))[None, ...]

    t1 = time.perf_counter()
    logits = sess.run(None, {in_name: inp})[0][0]
    infer_ms = (time.perf_counter() - t1) * 1000.0

    e = np.exp(logits - np.max(logits))
    probs = e / e.sum()
    print(json.dumps({
        "sfw": float(probs[0]),
        "nsfw": float(probs[1]),
        "load_ms": round(load_ms, 2),
        "infer_ms": round(infer_ms, 2),
    }))
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
