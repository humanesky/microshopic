# Show your shop on another website

Needs version 0.5.0 or newer. You can show your shop, or one page of it, inside your own website or blog. Add `?embed=true` to the address and put it in a frame:

```html
<iframe src="https://shop.example.com/?embed=true" title="My shop"
  style="width: 100%; height: 600px; border: 0" loading="lazy"></iframe>
```

Replace `shop.example.com` with your shop's address, and change the height to what fits your website. To show one product, use its address, such as `https://shop.example.com/blue-mug?embed=true`.

## What's different in a frame

- The menu, the logo and the footer are hidden.
- An "Open shop" link in the bottom left corner opens the shop in a new window.
- Links between your pages and products stay in the frame. Links to other websites open in a new window.
- "Add to cart" opens the cart in a new window, and customers pay there. Browsers keep a separate cart for each website that shows your shop, so a cart inside the frame would get lost.

## Who can do this

Any website can show your shop in a frame, not only yours. Customers never enter their address or card details in the shop itself: they do that on Stripe's page.
