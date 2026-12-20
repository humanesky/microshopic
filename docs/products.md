# Products

Each product has a `products/<sku>/product.md` file. The settings go between two `+++` lines, and the description goes below them:

```markdown
+++
name = "Blue mug"
price = "24.00"
status = "available"
order = 10
+++

Hand-thrown stoneware, 350 ml. Dishwasher safe.
```

## Settings

| Setting | Required | Value |
|---|---|---|
| `name` | yes | Text in straight quotes |
| `price` | yes | Number in quotes, with a dot for decimals and no currency symbol |
| `status` | no | `"available"` (default), `"sold"` or `"hidden"` |
| `order` | no | Whole number without quotes, for sorting the shop page |

The settings are [TOML](https://toml.io/), with each setting on its own line.

## Address and pictures

The folder name is the product's SKU and its address, so it can only have lowercase letters a-z, numbers and single hyphens. Pictures go in the same folder or its subfolders: at most 6 per product, as JPEG or PNG, up to 5 MB and 64 megapixels each.

The gallery shows every picture in the folder. The main picture is `main.png`, then `main.jpg`, or the first one alphabetically if there is neither.

Pictures are turned the right way up and resized for the website, and their metadata, such as the location, is removed there. The originals stay in your repo with their metadata. If the repo is public, remove the location from photos before you upload them.

## Description

The description is Markdown without HTML. It can show a picture from the product's folder with `![What it shows](photo.jpg)`. Links start with `https://`, `http://`, `mailto:` or `tel:`, or with `/` for a page of the shop, such as `/blue-mug`.

## Sold and hidden products

Set `status = "sold"` when a product has run out. This doesn't happen by itself after a purchase. The product keeps its page but can't be bought. With `status = "hidden"`, the product is left out of the website completely.

A shop can have up to 20 products. The build fails above that.
