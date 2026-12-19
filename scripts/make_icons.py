from PIL import Image, ImageDraw
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parent.parent
BRAND = ROOT / "scripts" / "branding"
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"


def render_svg(svg: Path, out: Path, size: int) -> None:
    cmd = [
        EDGE,
        "--headless=new",
        "--disable-gpu",
        "--hide-scrollbars",
        "--force-device-scale-factor=1",
        "--default-background-color=00000000",
        f"--window-size={size},{size}",
        f"--screenshot={out}",
        svg.as_uri(),
    ]
    subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def save_png(img: Image.Image, path: Path, size: int) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    img.resize((size, size), Image.LANCZOS).save(path, "PNG", optimize=True)


def gradient_tile(size: int) -> Image.Image:
    fg = Image.open(BRAND / "_icon_1024.png").convert("RGBA")
    # full-bleed gradient: take the tile and stretch its centre column so the
    # rounded corners are filled too.
    tile = fg.resize((size, size), Image.LANCZOS)
    px = tile.load()
    # sample inner horizontal row to derive the diagonal gradient
    out = Image.new("RGBA", (size, size))
    op = out.load()
    stops = [(0.0, (124, 58, 237)), (0.52, (79, 70, 229)), (1.0, (6, 182, 212))]
    for y in range(size):
        for x in range(size):
            t = (x + y) / (2 * (size - 1))
            for i in range(2):
                t0, c0 = stops[i]
                t1, c1 = stops[i + 1]
                if t0 <= t <= t1:
                    k = (t - t0) / (t1 - t0) if t1 > t0 else 0
                    c = tuple(int(c0[j] + (c1[j] - c0[j]) * k) for j in range(3))
                    break
            op[x, y] = (*c, 255)
    return out


def main() -> None:
    src = BRAND / "_icon_1024.png"
    icon = Image.open(src).convert("RGBA")
    assert icon.size == (1024, 1024), icon.size
    alpha_min = min(icon.getchannel("A").getdata())
    print("alpha min:", alpha_min)

    # Core assets
    icon.save(ROOT / "assets" / "icon_1024.png", "PNG", optimize=True)
    ico = icon.resize((256, 256), Image.LANCZOS)
    ico.save(
        ROOT / "assets" / "MediaX.ico",
        format="ICO",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    save_png(icon, ROOT / "crates" / "mediax-app" / "ui" / "app_icon.png", 256)

    # Showcase site icons
    save_png(icon, ROOT / "docs" / "icon.png", 256)
    save_png(icon, ROOT / "docs" / "icon-192.png", 192)
    save_png(icon, ROOT / "docs" / "icon-512.png", 512)
    save_png(icon, ROOT / "docs" / "favicon.png", 64)

    # Android launcher icons (legacy) + adaptive layers
    mip = {"mdpi": 48, "hdpi": 72, "xhdpi": 96, "xxhdpi": 144, "xxxhdpi": 192}
    res = ROOT / "android" / "app" / "src" / "main" / "res"
    for d, s in mip.items():
        folder = res / f"mipmap-{d}"
        folder.mkdir(parents=True, exist_ok=True)
        icon.resize((s, s), Image.LANCZOS).save(folder / "ic_launcher.png", "PNG", optimize=True)
        icon.resize((s, s), Image.LANCZOS).save(folder / "ic_launcher_round.png", "PNG", optimize=True)

    fg_svg = BRAND / "_adaptive_fg.svg"
    fg_png = BRAND / "_adaptive_fg.png"
    render_svg(fg_svg, fg_png, 432)
    fg = Image.open(fg_png).convert("RGBA")
    dp = {"mdpi": 108, "hdpi": 162, "xhdpi": 216, "xxhdpi": 324, "xxxhdpi": 432}
    for d, s in dp.items():
        folder = res / f"drawable-{d}"
        folder.mkdir(parents=True, exist_ok=True)
        fg.resize((s, s), Image.LANCZOS).save(folder / "ic_launcher_foreground.png", "PNG", optimize=True)
        gradient_tile(s).save(folder / "ic_launcher_background.png", "PNG", optimize=True)

    print("icons generated")


if __name__ == "__main__":
    main()
