#!/usr/bin/env python3
"""Fast native-FFmpeg post-production of the real Playwright screen capture of
https://web.rustgis.app into a crisp, fast-paced (~51s) 1280x720 30fps H.264 MP4.

Output:
    dist/france-geodata-demo.mp4
"""

from __future__ import annotations

import re
import subprocess
from pathlib import Path

import imageio_ffmpeg
from PIL import Image, ImageDraw, ImageFilter, ImageFont

W, H = 1280, 720
FPS = 30
ROOT = Path(__file__).resolve().parent.parent
REC_DIR = Path(r"C:\Users\ASUS\.gemini\antigravity\brain\293a1200-5dec-494b-9482-8f108381d958\scratch\raw_recording")
OUT_MP4 = ROOT / "dist" / "france-geodata-demo.mp4"

TEXT = (241, 245, 249)
MUTED = (148, 163, 184)
ACCENT = (56, 189, 248)
GREEN = (52, 211, 153)
FR_BLUE = (0, 85, 164)
FR_WHITE = (248, 250, 252)
FR_RED = (239, 65, 53)


def font(size: int, bold: bool = False, mono: bool = False) -> ImageFont.FreeTypeFont:
    candidates = (
        ["C:/Windows/Fonts/consolab.ttf", "C:/Windows/Fonts/consola.ttf"]
        if mono
        else (
            ["C:/Windows/Fonts/segoeuib.ttf", "C:/Windows/Fonts/arialbd.ttf"]
            if bold
            else ["C:/Windows/Fonts/segoeui.ttf", "C:/Windows/Fonts/arial.ttf"]
        )
    )
    for p in candidates:
        if Path(p).is_file():
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


F_HERO = font(54, bold=True)
F_SUB = font(23, bold=False)
F_BODY = font(17, bold=False)
F_BODY_B = font(17, bold=True)
F_SM = font(13, bold=False)
F_SM_B = font(13, bold=True)
F_MONO = font(15, mono=True)


def draw_tricolor(draw: ImageDraw.ImageDraw, x: int, y: int, w: int, h: int) -> None:
    w3 = w // 3
    draw.rectangle([x, y, x + w3, y + h], fill=FR_BLUE)
    draw.rectangle([x + w3, y, x + 2 * w3, y + h], fill=FR_WHITE)
    draw.rectangle([x + 2 * w3, y, x + w, y + h], fill=FR_RED)


def draw_pill(draw: ImageDraw.ImageDraw, x: int, y: int, text: str, bg, fg, border, fnt=F_SM_B) -> int:
    b = draw.textbbox((0, 0), text, font=fnt)
    tw, th = b[2] - b[0], b[3] - b[1]
    pw, ph = tw + 24, th + 12
    draw.rounded_rectangle([x, y, x + pw, y + ph], radius=ph // 2, fill=bg, outline=border, width=1)
    draw.text((x + 12, y + 5), text, font=fnt, fill=fg)
    return pw


def make_cards() -> tuple[Path, Path, Path]:
    # Intro card over blurred real shot_08_gp_result.png
    bg_intro = Image.open(REC_DIR / "shot_08_gp_result.png").convert("RGBA").resize((W, H), Image.Resampling.LANCZOS)
    bg_intro = bg_intro.filter(ImageFilter.GaussianBlur(radius=6))
    intro = Image.alpha_composite(bg_intro, Image.new("RGBA", (W, H), (10, 15, 26, 205)))
    d = ImageDraw.Draw(intro, "RGBA")
    draw_tricolor(d, 96, 182, 120, 10)
    d.text((96, 208), "France Open Data", font=F_HERO, fill=TEXT)
    d.text((98, 276), "Live Demo inside RustGIS Web (web.rustgis.app)", font=F_SUB, fill=ACCENT)
    d.text((98, 318), "Sandboxed Rust + WebAssembly Plugin  •  IGN Géoplateforme (Etalab 2.0)", font=F_BODY, fill=MUTED)
    px = 98
    for pill in ["89 KB .rgplugin", "Zero API Key", "WMTS + WFS GeoJSON", "Pure-WASM Tool", "EN / FR"]:
        px += draw_pill(d, px, 372, pill, bg=(20, 28, 44, 235), fg=TEXT, border=ACCENT) + 12
    d.text((98, 448), "by FadiChaaban   •   https://github.com/FadiChaaban", font=F_MONO, fill=GREEN)
    intro_p = REC_DIR / "card_intro.png"
    intro.convert("RGB").save(intro_p)

    # Outro card over blurred real shot_09_msm.png
    bg_outro = Image.open(REC_DIR / "shot_09_msm.png").convert("RGBA").resize((W, H), Image.Resampling.LANCZOS)
    bg_outro = bg_outro.filter(ImageFilter.GaussianBlur(radius=6))
    outro = Image.alpha_composite(bg_outro, Image.new("RGBA", (W, H), (10, 15, 26, 215)))
    d = ImageDraw.Draw(outro, "RGBA")
    draw_tricolor(d, W // 2 - 70, 185, 140, 10)
    t1 = "France Open Data  (france-geodata)"
    b1 = d.textbbox((0, 0), t1, font=F_HERO)
    d.text(((W - (b1[2] - b1[0])) // 2, 215), t1, font=F_HERO, fill=TEXT)
    t2 = "Built with Rust + WebAssembly for RustGIS (web.rustgis.app)"
    b2 = d.textbbox((0, 0), t2, font=F_SUB)
    d.text(((W - (b2[2] - b2[0])) // 2, 290), t2, font=F_SUB, fill=ACCENT)
    t3 = "https://github.com/FadiChaaban"
    b3 = d.textbbox((0, 0), t3, font=F_BODY_B)
    pw = (b3[2] - b3[0]) + 44
    d.rounded_rectangle([W // 2 - pw // 2, 348, W // 2 + pw // 2, 392], radius=22, fill=(20, 28, 44, 240), outline=GREEN, width=2)
    d.text(((W - (b3[2] - b3[0])) // 2, 359), t3, font=F_BODY_B, fill=GREEN)
    t4 = "MIT License  •  Data © IGN - Géoplateforme (Licence Ouverte Etalab 2.0)"
    b4 = d.textbbox((0, 0), t4, font=F_SM)
    d.text(((W - (b4[2] - b4[0])) // 2, 430), t4, font=F_SM, fill=MUTED)
    outro_p = REC_DIR / "card_outro.png"
    outro.convert("RGB").save(outro_p)

    # Transparent watermark overlay for the real screen capture
    wm = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    dw = ImageDraw.Draw(wm, "RGBA")
    badge = "Live on web.rustgis.app  •  github.com/FadiChaaban"
    bb = dw.textbbox((0, 0), badge, font=F_SM_B)
    bw = bb[2] - bb[0] + 22
    dw.rounded_rectangle([W - bw - 14, H - 64, W - 14, H - 38], radius=12, fill=(15, 23, 42, 210), outline=ACCENT, width=1)
    dw.text((W - bw - 3, H - 59), badge, font=F_SM_B, fill=TEXT)
    wm_p = REC_DIR / "overlay_watermark.png"
    wm.save(wm_p)

    return intro_p, outro_p, wm_p


def probe_duration(ffmpeg: str, path: Path) -> float:
    r = subprocess.run([ffmpeg, "-i", str(path)], capture_output=True, text=True)
    m = re.search(r"Duration:\s*(\d+):(\d+):(\d+\.\d+)", r.stderr)
    if m:
        return int(m.group(1)) * 3600 + int(m.group(2)) * 60 + float(m.group(3))
    # Fallback: count via null muxer
    r2 = subprocess.run([ffmpeg, "-i", str(path), "-f", "null", "-"], capture_output=True, text=True)
    matches = re.findall(r"time=(\d+):(\d+):(\d+\.\d+)", r2.stderr)
    if matches:
        h, mi, s = matches[-1]
        return int(h) * 3600 + int(mi) * 60 + float(s)
    return 60.0


def main() -> None:
    webms = sorted(REC_DIR.glob("*.webm"), key=lambda p: p.stat().st_mtime, reverse=True)
    if not webms:
        raise FileNotFoundError(f"No .webm found in {REC_DIR}")
    src = webms[0]
    ffmpeg = imageio_ffmpeg.get_ffmpeg_exe()
    dur = probe_duration(ffmpeg, src)
    trim_start = 4.0
    active_dur = max(10.0, dur - trim_start)
    target_body = 44.5
    pts_factor = target_body / active_dur
    print(f"Source: {src.name} ({dur:.1f}s), active={active_dur:.1f}s -> speed={1/pts_factor:.2f}x (body={target_body}s)")

    intro_p, outro_p, wm_p = make_cards()
    OUT_MP4.parent.mkdir(parents=True, exist_ok=True)

    filter_complex = (
        f"[0:v]scale={W}:{H},fps={FPS},format=yuv420p,fade=t=out:st=2.6:d=0.4[v0];"
        f"[1:v]trim=start={trim_start},setpts=(PTS-STARTPTS)*{pts_factor:.6f},scale={W}:{H},fps={FPS}[body];"
        f"[body][3:v]overlay=0:0,format=yuv420p,fade=t=in:st=0:d=0.35,fade=t=out:st={target_body-0.4:.2f}:d=0.4[v1];"
        f"[2:v]scale={W}:{H},fps={FPS},format=yuv420p,fade=t=in:st=0:d=0.4[v2];"
        f"[v0][v1][v2]concat=n=3:v=1:a=0[vout]"
    )

    cmd = [
        ffmpeg,
        "-y",
        "-loop", "1", "-t", "3.0", "-i", str(intro_p),
        "-i", str(src),
        "-loop", "1", "-t", "3.5", "-i", str(outro_p),
        "-i", str(wm_p),
        "-filter_complex", filter_complex,
        "-map", "[vout]",
        "-c:v", "libx264",
        "-preset", "fast",
        "-crf", "20",
        "-pix_fmt", "yuv420p",
        "-movflags", "+faststart",
        str(OUT_MP4),
    ]
    subprocess.run(cmd, check=True)
    final_dur = probe_duration(ffmpeg, OUT_MP4)
    size_mb = OUT_MP4.stat().st_size / (1024 * 1024)
    print(f"OK final real demo video: {OUT_MP4} ({final_dur:.1f}s, {size_mb:.2f} MB)")


if __name__ == "__main__":
    main()
