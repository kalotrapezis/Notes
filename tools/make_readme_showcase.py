#!/usr/bin/env python3
"""Wrap real application screenshots in reproducible README showcase cards."""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont


ROOT = Path(__file__).resolve().parents[1]
SCREENSHOTS = ROOT / "docs" / "screenshots"
WIDTH, HEIGHT = 1400, 980


def font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont:
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    return ImageFont.truetype(f"/usr/share/fonts/truetype/dejavu/{name}", size)


def gradient(start: tuple[int, int, int], end: tuple[int, int, int]) -> Image.Image:
    image = Image.new("RGB", (WIDTH, HEIGHT))
    pixels = image.load()
    for y in range(HEIGHT):
        for x in range(WIDTH):
            t = (x / (WIDTH - 1) + y / (HEIGHT - 1)) / 2
            pixels[x, y] = tuple(round(a + (b - a) * t) for a, b in zip(start, end))
    return image


def rounded(image: Image.Image, radius: int) -> Image.Image:
    mask = Image.new("L", image.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, *image.size), radius=radius, fill=255)
    result = Image.new("RGBA", image.size)
    result.paste(image.convert("RGBA"), mask=mask)
    return result


def make_card(
    source: str,
    output: str,
    title: str,
    subtitle: str,
    colors: tuple[tuple[int, int, int], tuple[int, int, int]],
) -> None:
    card = gradient(*colors).convert("RGBA")
    decoration = Image.new("RGBA", card.size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(decoration)
    draw.ellipse((-120, -180, 420, 360), fill=(255, 255, 255, 26))
    draw.ellipse((1120, 650, 1580, 1110), fill=(255, 255, 255, 20))
    draw.ellipse((1010, -170, 1490, 310), fill=(255, 255, 255, 16))
    card.alpha_composite(decoration)

    draw = ImageDraw.Draw(card)
    draw.text((78, 48), title, font=font(48, True), fill="white")
    draw.text((80, 112), subtitle, font=font(24), fill=(255, 255, 255, 220))

    pill_text = "NOTES FOR LINUX"
    pill_font = font(18, True)
    pill_box = draw.textbbox((0, 0), pill_text, font=pill_font)
    pill_width = pill_box[2] - pill_box[0] + 34
    draw.rounded_rectangle(
        (WIDTH - pill_width - 80, 62, WIDTH - 80, 106),
        radius=22,
        outline=(255, 255, 255, 190),
        width=2,
    )
    draw.text((WIDTH - pill_width - 63, 73), pill_text, font=pill_font, fill="white")

    screenshot = Image.open(SCREENSHOTS / source).convert("RGB")
    target_width = 1240
    target_height = round(target_width * screenshot.height / screenshot.width)
    screenshot = screenshot.resize((target_width, target_height), Image.Resampling.LANCZOS)
    screenshot = rounded(screenshot, 18)
    x, y = 80, 202

    shadow = Image.new("RGBA", card.size, (0, 0, 0, 0))
    shadow_shape = Image.new("RGBA", screenshot.size, (0, 0, 0, 0))
    ImageDraw.Draw(shadow_shape).rounded_rectangle(
        (0, 0, screenshot.width, screenshot.height), radius=18, fill=(10, 15, 35, 155)
    )
    shadow_shape = shadow_shape.filter(ImageFilter.GaussianBlur(22))
    shadow.alpha_composite(shadow_shape, (x, y + 15))
    card.alpha_composite(shadow)
    card.alpha_composite(screenshot, (x, y))

    border = ImageDraw.Draw(card)
    border.rounded_rectangle(
        (x - 1, y - 1, x + screenshot.width, y + screenshot.height),
        radius=19,
        outline=(255, 255, 255, 125),
        width=2,
    )
    card.convert("RGB").save(SCREENSHOTS / output, optimize=True)


def main() -> None:
    cards = [
        (
            "app-overview.png",
            "showcase-overview.png",
            "Your notes, beautifully organised",
            "Folders, tags, checklists and colour-coded cards in one calm workspace.",
            ((88, 67, 205), (236, 72, 153)),
        ),
        (
            "app-search.png",
            "showcase-search.png",
            "Find anything instantly",
            "Fast global search across titles, content, folders and tags.",
            ((17, 126, 184), (33, 201, 151)),
        ),
        (
            "backup-restore.png",
            "showcase-backup.png",
            "Local-first, with a safety net",
            "Import, backup, restore and sync without giving up control of your data.",
            ((232, 93, 74), (247, 178, 48)),
        ),
    ]
    for args in cards:
        make_card(*args)
        print(SCREENSHOTS / args[1])


if __name__ == "__main__":
    main()
