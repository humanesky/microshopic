# Themes

> Themes need version 0.3.0 of the `microshopic` package, which isn't released yet.

A theme changes the colors, fonts, spacing and round corners of a shop. The layout always stays the same.

## Choose a theme

Add this line to `shop.toml`, above `[shipping]`:

```toml
theme = "paper"
```

These themes are built in:

| Name | Look |
|---|---|
| `default` | White, with black buttons. Used if there is no `theme` line |
| `paper` | Warm paper, serif letters, square corners |
| `night` | Dark, with amber buttons and round corners |

## Make your own

1. Add a file to the `themes` folder of your shop, such as `themes/market.tokens.json`.
2. Set `theme = "market"` in `shop.toml`.

You can ask an AI assistant to write the file. Give it the address of this page and describe your shop, for example: "Read this guide and write a theme for a shop that sells handmade candles. Calm, natural colors and a friendly serif font." If the build then finds a problem, give the assistant the message too.

A theme only needs the settings that it changes. Everything else comes from the default theme.

```json
{
  "$description": "Friendly and round, with green buttons.",
  "$extensions": {
    "microshopic": {
      "importFonts": [
        {
          "name": "Fraunces",
          "url": "https://fonts.googleapis.com/css2?family=Fraunces:wght@400;700&display=swap"
        }
      ]
    }
  },
  "color": {
    "$type": "color",
    "background": { "$value": "#f2f7ed" },
    "surface": { "$value": "#dfe9d6" },
    "text": { "$value": "#1d2b1f" },
    "muted": { "$value": "#4c5f4f" },
    "link": { "$value": "#1f6b3a" },
    "border": { "$value": "#cbd8c2" },
    "control": { "$value": "#74866f" },
    "button": { "$value": "{color.link}" },
    "button-text": { "$value": "#ffffff" }
  },
  "font": {
    "body": { "$type": "fontFamily", "$value": ["Fraunces", "serif"] },
    "heading": { "$type": "fontFamily", "$value": "{font.body}" },
    "heading-weight": { "$type": "fontWeight", "$value": 700 },
    "line-height": { "$type": "number", "$value": 1.6 }
  },
  "space": {
    "base": { "$type": "dimension", "$value": { "value": 1, "unit": "rem" } }
  },
  "radius": {
    "$type": "dimension",
    "picture": { "$value": { "value": 24, "unit": "px" } },
    "control": { "$value": { "value": 999, "unit": "px" } }
  }
}
```

## All settings

A theme can't set anything else. Other names fail the build.

| Setting | `$type` | What it changes |
|---|---|---|
| `color.background` | `color` | The page, and the inside of fields |
| `color.surface` | `color` | The area behind a product's picture on the shop page |
| `color.text` | `color` | Text and headings |
| `color.muted` | `color` | Prices and small notes |
| `color.link` | `color` | Links in descriptions and on pages |
| `color.border` | `color` | Thin lines, such as between products in the cart |
| `color.control` | `color` | The outline of fields and messages |
| `color.button` | `color` | Buttons |
| `color.button-text` | `color` | Text on buttons |
| `font.body` | `fontFamily` | All text |
| `font.heading` | `fontFamily` | Headings and the shop's name |
| `font.heading-weight` | `fontWeight` | How bold headings and the shop's name are |
| `font.line-height` | `number` | Space between lines of text, from 1 to 3 |
| `space.base` | `dimension` | Space around everything, from 0 to 48 px |
| `radius.picture` | `dimension` | Round corners of pictures |
| `radius.control` | `dimension` | Round corners of buttons and fields. Larger boxes get at most 12 px |

## How to write values

The file follows the [Design Tokens format, version 2025.10](https://www.designtokens.org/tr/2025.10/format/).

| Kind | Example |
|---|---|
| Color | `"#f2f7ed"` or `"#fff"` |
| Font | `"Georgia"`, or a list that starts with the first choice: `["Georgia", "serif"]` |
| Weight | A number from 1 to 1000, or a name such as `"bold"` |
| Size | `{ "value": 8, "unit": "px" }`. The unit is `px` or `rem` |
| Same as another setting | `"{color.link}"` |

Microshopic differs from the format in a few ways:

- **Colors can be plain text**, such as `"#f2f7ed"`. The format itself only allows the longer form: `{ "colorSpace": "srgb", "components": [0.95, 0.97, 0.93] }`. Both work here. Use the longer form if you also want to open the file in a design tool that needs it. Color spaces other than `srgb` need a `hex` color too, and that is the color the shop uses.
- **Colors can't be see-through**, because then nobody could check that text is easy to read.
- **`$type` is optional**, because each setting has only one possible type.
- **`$ref`, `$extends` and `$root` can't be used.**

## Web fonts

Fonts that your customers don't have on their device must be listed under `importFonts`, as in the example. The `name` has to be exactly the one that `font.body` or `font.heading` starts with. A theme can import up to 3 fonts.

Fonts can come from these two places:

- **[Google Fonts](https://fonts.google.com)**: choose "Get embed code" and copy the address that starts with `https://fonts.googleapis.com/css2`.
- **[Bunny Fonts](https://fonts.bunny.net)**: copy the address that starts with `https://fonts.bunny.net/css`.

Web fonts are loaded from that company's servers, so it sees your customers' IP addresses. In some countries, such as those in the EU, this can matter for your privacy page. Fonts that are already on people's devices, such as Georgia, avoid this.

## Warnings

Some things don't stop the build but are worth fixing. `microshopic check` lists them as warnings:

- **Colors that are hard to read.** The contrast between text and what's behind it should be at least 4.5, and at least 3 for the outline of fields. This is the AA level of the [accessibility guidelines](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html).
- **Fonts** that are imported but not used, or used but not imported.
- **A theme file that isn't used**, because `shop.toml` has no `theme` line.
