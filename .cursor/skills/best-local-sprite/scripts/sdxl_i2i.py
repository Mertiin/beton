"""Queue one SDXL + Pixel Art XL img2img job from a reference PNG."""

import argparse
import json
import sys
import time
import urllib.request
from pathlib import Path

API = "http://127.0.0.1:8188"


def upload_image(path: Path) -> str:
    boundary = "----CursorBoundary7a3f"
    data = path.read_bytes()
    body = (
        f"--{boundary}\r\n"
        f'Content-Disposition: form-data; name="image"; filename="{path.name}"\r\n'
        f"Content-Type: image/png\r\n\r\n"
    ).encode() + data + f"\r\n--{boundary}--\r\n".encode()
    req = urllib.request.Request(
        API + "/upload/image",
        data=body,
        headers={"Content-Type": f"multipart/form-data; boundary={boundary}"},
    )
    with urllib.request.urlopen(req) as resp:
        out = json.load(resp)
    name = out.get("name")
    if not name:
        raise RuntimeError(f"upload failed: {out}")
    return name


def graph(args, image_name: str):
    return {
        "1": {
            "class_type": "CheckpointLoaderSimple",
            "inputs": {"ckpt_name": args.ckpt},
        },
        "2": {
            "class_type": "LoraLoader",
            "inputs": {
                "model": ["1", 0],
                "clip": ["1", 1],
                "lora_name": args.lora,
                "strength_model": args.strength,
                "strength_clip": args.strength,
            },
        },
        "3": {
            "class_type": "LoadImage",
            "inputs": {"image": image_name},
        },
        "4": {
            "class_type": "VAEEncode",
            "inputs": {"pixels": ["3", 0], "vae": ["1", 2]},
        },
        "5": {
            "class_type": "CLIPTextEncode",
            "inputs": {"clip": ["2", 1], "text": args.prompt},
        },
        "6": {
            "class_type": "CLIPTextEncode",
            "inputs": {"clip": ["2", 1], "text": args.negative},
        },
        "7": {
            "class_type": "KSampler",
            "inputs": {
                "model": ["2", 0],
                "seed": args.seed,
                "steps": args.steps,
                "cfg": args.cfg,
                "sampler_name": args.sampler,
                "scheduler": args.scheduler,
                "positive": ["5", 0],
                "negative": ["6", 0],
                "latent_image": ["4", 0],
                "denoise": args.denoise,
            },
        },
        "8": {
            "class_type": "VAEDecode",
            "inputs": {"samples": ["7", 0], "vae": ["1", 2]},
        },
        "9": {
            "class_type": "SaveImage",
            "inputs": {"images": ["8", 0], "filename_prefix": args.prefix},
        },
    }


def post(path, payload=None):
    data = None if payload is None else json.dumps(payload).encode()
    req = urllib.request.Request(
        API + path,
        data=data,
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(req) as resp:
        return json.load(resp)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--image", required=True, help="Reference PNG path")
    parser.add_argument("--ckpt", default="sd_xl_base_1.0.safetensors")
    parser.add_argument("--lora", default="pixel-art-xl-v1.1.safetensors")
    parser.add_argument("--prompt", required=True)
    parser.add_argument("--prefix", default="i2i")
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--steps", type=int, default=28)
    parser.add_argument("--cfg", type=float, default=7.0)
    parser.add_argument("--denoise", type=float, default=0.45)
    parser.add_argument("--strength", type=float, default=1.0)
    parser.add_argument("--sampler", default="euler")
    parser.add_argument("--scheduler", default="normal")
    parser.add_argument(
        "--negative",
        default=(
            "photorealistic, blurry, soft, antialias, different character, "
            "new design, text, watermark, ground, shadow, multiple characters"
        ),
    )
    args = parser.parse_args()
    image_name = upload_image(Path(args.image))
    print("uploaded", image_name, flush=True)
    queued = post("/prompt", {"prompt": graph(args, image_name)})
    if queued.get("node_errors"):
        print(json.dumps(queued["node_errors"], indent=2))
        sys.exit(1)
    pid = queued["prompt_id"]
    print("queued", pid, flush=True)
    while True:
        hist = post("/history/" + pid)
        if pid in hist:
            images = []
            for node in hist[pid].get("outputs", {}).values():
                for img in node.get("images", []):
                    images.append(img.get("filename"))
            status = hist[pid].get("status", {}).get("status_str")
            print(status, " ".join(images))
            sys.exit(0 if status == "success" and images else 1)
        time.sleep(2)


if __name__ == "__main__":
    main()
