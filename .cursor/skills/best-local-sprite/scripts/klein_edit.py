"""Queue one FLUX.2 Klein image-edit job (reference latent) and wait for the PNG."""

import argparse
import json
import sys
import time
import urllib.request
from pathlib import Path

API = "http://127.0.0.1:8188"


def upload_image(path: Path) -> str:
    boundary = "----CursorBoundary5e1d"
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
    prompt = {
        "1": {
            "class_type": "UNETLoader",
            "inputs": {"unet_name": args.unet, "weight_dtype": "default"},
        },
        "2": {
            "class_type": "CLIPLoader",
            "inputs": {"clip_name": args.clip, "type": "flux2", "device": "default"},
        },
        "3": {"class_type": "VAELoader", "inputs": {"vae_name": args.vae}},
        "4": {"class_type": "LoadImage", "inputs": {"image": image_name}},
        "5": {
            "class_type": "ImageScaleToTotalPixels",
            "inputs": {
                "image": ["4", 0],
                "upscale_method": "nearest-exact",
                "megapixels": args.ref_megapixels,
                "resolution_steps": 1,
            },
        },
        "6": {"class_type": "VAEEncode", "inputs": {"pixels": ["5", 0], "vae": ["3", 0]}},
        "7": {"class_type": "CLIPTextEncode", "inputs": {"clip": ["2", 0], "text": args.prompt}},
        "8": {"class_type": "CLIPTextEncode", "inputs": {"clip": ["2", 0], "text": args.negative}},
        "9": {
            "class_type": "ReferenceLatent",
            "inputs": {"conditioning": ["7", 0], "latent": ["6", 0]},
        },
        "10": {
            "class_type": "ReferenceLatent",
            "inputs": {"conditioning": ["8", 0], "latent": ["6", 0]},
        },
        "11": {
            "class_type": "EmptyFlux2LatentImage",
            "inputs": {"width": args.width, "height": args.height, "batch_size": 1},
        },
        "12": {"class_type": "KSamplerSelect", "inputs": {"sampler_name": "euler"}},
        "13": {
            "class_type": "Flux2Scheduler",
            "inputs": {"steps": args.steps, "width": args.width, "height": args.height},
        },
        "14": {"class_type": "RandomNoise", "inputs": {"noise_seed": args.seed}},
        "16": {"class_type": "VAEDecode", "inputs": {"samples": ["17", 0], "vae": ["3", 0]}},
        "18": {
            "class_type": "SaveImage",
            "inputs": {"images": ["16", 0], "filename_prefix": args.prefix},
        },
    }
    model = ["1", 0]
    if args.lora:
        prompt["19"] = {
            "class_type": "LoraLoaderModelOnly",
            "inputs": {"model": ["1", 0], "lora_name": args.lora, "strength_model": args.strength},
        }
        model = ["19", 0]
    prompt["15"] = {
        "class_type": "CFGGuider",
        "inputs": {
            "model": model,
            "positive": ["9", 0],
            "negative": ["10", 0],
            "cfg": args.cfg,
        },
    }
    prompt["17"] = {
        "class_type": "SamplerCustomAdvanced",
        "inputs": {
            "noise": ["14", 0],
            "guider": ["15", 0],
            "sampler": ["12", 0],
            "sigmas": ["13", 0],
            "latent_image": ["11", 0],
        },
    }
    return prompt


def post(path, payload=None):
    data = None if payload is None else json.dumps(payload).encode()
    req = urllib.request.Request(
        API + path, data=data, headers={"Content-Type": "application/json"}
    )
    try:
        with urllib.request.urlopen(req) as resp:
            return json.load(resp)
    except urllib.error.HTTPError as err:
        print(err.read().decode(errors="replace"), file=sys.stderr)
        raise


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--image", required=True, help="Reference PNG")
    parser.add_argument("--unet", default="flux-2-klein-base-4b-fp8.safetensors")
    parser.add_argument("--prompt", required=True)
    parser.add_argument("--prefix", default="edit")
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--steps", type=int, default=20)
    parser.add_argument("--cfg", type=float, default=4.0)
    parser.add_argument("--width", type=int, default=512)
    parser.add_argument("--height", type=int, default=512)
    parser.add_argument("--ref-megapixels", type=float, default=0.25)
    parser.add_argument("--clip", default="qwen_3_4b.safetensors")
    parser.add_argument("--vae", default="flux2-vae.safetensors")
    parser.add_argument("--lora", default="")
    parser.add_argument("--strength", type=float, default=1.0)
    parser.add_argument(
        "--negative",
        default="front view, facing camera, photorealistic, blurry, text, watermark, different character",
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
