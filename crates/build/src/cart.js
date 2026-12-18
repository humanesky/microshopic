// The cart lives only in the browser, as { "blue-mug": 2 }. Prices come from the page, and the Worker
// looks them up again at checkout.
(() => {
  const read = (key) => {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  };
  const readCart = () => {
    try {
      return Object(JSON.parse(read("cart")));
    } catch {
      return {};
    }
  };
  const write = (key, value) => {
    try {
      localStorage.setItem(key, value);
    } catch {
      // Private windows may not allow storage. The cart then lasts as long as the page.
    }
  };

  if ("emptyCart" in document.currentScript.dataset) {
    write("cart", "{}");
    return;
  }

  // Hides the products that aren't in the cart before the page is shown.
  document.documentElement.classList.add("js");

  document.addEventListener("DOMContentLoaded", () => {
    const form = document.querySelector(".cart");
    const { currency, divisor, decimals } = form.dataset;
    const items = [...form.querySelectorAll(".item")].map((row) => ({
      row,
      sku: row.dataset.sku,
      price: Number(row.dataset.price),
      input: row.querySelector("input"),
    }));
    const limit = ({ input }, quantity) =>
      Math.min(Math.max(Math.trunc(Number(quantity)) || 0, 0), Number(input.max));
    const format = (amount) =>
      `${(amount / divisor).toLocaleString("en", {
        minimumFractionDigits: decimals,
        maximumFractionDigits: decimals,
      })} ${currency}`;

    const showTotal = () => {
      const shipping = form.country.selectedOptions[0]?.dataset.price;
      let total = Number(shipping ?? 0);
      for (const item of items) total += limit(item, item.input.value) * item.price;
      form.querySelector(".total").hidden = shipping === undefined;
      form.total.value = format(total);
    };

    // Saves the cart and hides products with a quantity of 0. Not used while someone is typing,
    // because the field is empty for a moment.
    const save = () => {
      const cart = {};
      for (const item of items) {
        const quantity = limit(item, item.input.value);
        item.input.value = quantity;
        item.row.classList.toggle("in-cart", quantity > 0);
        if (quantity > 0) cart[item.sku] = quantity;
      }
      const isEmpty = Object.keys(cart).length === 0;
      form.classList.toggle("is-empty", isEmpty);
      document.querySelector(".empty").classList.toggle("is-empty", !isEmpty);
      write("cart", JSON.stringify(cart));
      write("country", form.country.value);
      showTotal();
    };

    const load = () => {
      const cart = readCart();
      const url = new URL(location.href);
      const added = url.searchParams.get("add");
      for (const item of items) {
        // A product can be called "constructor", which every object has.
        const saved = Object.hasOwn(cart, item.sku) ? Number(cart[item.sku]) : 0;
        item.input.value = limit(item, saved + (item.sku === added ? 1 : 0));
      }
      if (added !== null) {
        // Otherwise, reloading the page would add the product again.
        url.searchParams.delete("add");
        history.replaceState(null, "", url);
      }
      const country = read("country");
      if ([...form.country.options].some((option) => option.value === country)) {
        form.country.value = country;
      }
      save();
    };

    load();
    form.addEventListener("input", showTotal);
    form.addEventListener("change", save);
    // Another tab may have changed the cart, or the browser may show an old copy of this page.
    addEventListener("storage", load);
    addEventListener("pageshow", (event) => event.persisted && load());
  });
})();
