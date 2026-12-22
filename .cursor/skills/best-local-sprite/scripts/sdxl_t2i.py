"""Queue one SDXL + Pixel Art XL text-to-image job and wait for the PNG."""

import argparse
import json
import sys
import time
import urllib.request

API = "http://127.0.0.1:8188"


def graph(args):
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
            "class_type": "CLIPTextEncode",
            "inputs": {"clip": ["2", 1], "text": args.prompt},
        },
        "4": {
            "class_type": "CLIPTextEncode",
            "inputs": {"clip": ["2", 1], "text": args.negative},
        },
        "5": {
            "class_type": "EmptyLatentImage",
            "inputs": {
                "width": args.width,
                "height": args.height,
                "batch_size": 1,
            },
        },
        "6": {
            "class_type": "KSampler",
            "inputs": {
                "model": ["2", 0],
                "seed": args.seed,
                "steps": args.steps,
                "cfg": args.cfg,
                "sampler_name": args.sampler,
                "scheduler": args.scheduler,
                "positive": ["3", 0],
                "negative": ["4", 0],
                "latent_image": ["5", 0],
                "denoise": 1.0,
            },
        },
        "7": {
            "class_type": "VAEDecode",
            "inputs": {"samples": ["6", 0], "vae": ["1", 2]},
        },
        "8": {
            "class_type": "SaveImage",
            "inputs": {"images": ["7", 0], "filename_prefix": args.prefix},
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
    parser.add_argument("--ckpt", default="sd_xl_base_1.0.safetensors")
    parser.add_argument("--lora", default="pixel-art-xl-v1.1.safetensors")
    parser.add_argument("--prompt", required=True)
    parser.add_argument("--prefix", default="pxl")
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--steps", type=int, default=28)
    parser.add_argument("--cfg", type=float, default=7.0)
    parser.add_argument("--width", type=int, default=1024)
    parser.add_argument("--height", type=int, default=1024)
    parser.add_argument("--strength", type=float, default=1.0)
    parser.add_argument("--sampler", default="euler")
    parser.add_argument("--scheduler", default="normal")
    parser.add_argument(
        "--negative",
        default=(
            "photorealistic, blurry, soft, antialias, gradient smear, text, "
            "watermark, 3d render, shadow under feet, ground plane, multiple characters"
        ),
    )
    args = parser.parse_args()
    queued = post("/prompt", {"prompt": graph(args)})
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
