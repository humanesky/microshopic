// The cart lives only in the browser, as { "blue-mug": 2 }. Prices come from the page, and the Worker
// looks them up again at checkout.
(() => {
  const read = () => {
    try {
      const cart = JSON.parse(localStorage.getItem("cart"));
      return cart && typeof cart === "object" ? cart : {};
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

    const update = () => {
      let total = 0;
      const cart = {};
      for (const item of items) {
        const quantity = limit(item, item.input.value);
        total += quantity * item.price;
        if (quantity > 0) cart[item.sku] = quantity;
      }
      write("cart", JSON.stringify(cart));
      write("country", form.country.value);

      const isEmpty = total === 0;
      form.classList.toggle("is-empty", isEmpty);
      document.querySelector(".empty").classList.toggle("is-empty", !isEmpty);
      const shipping = form.country.selectedOptions[0]?.dataset.price;
      form.querySelector(".total").hidden = shipping === undefined;
      form.total.value = format(total + Number(shipping ?? 0));
    };

    const load = () => {
      const cart = read();
      const url = new URL(location.href);
      const added = url.searchParams.get("add");
      for (const item of items) {
        const quantity = Number(cart[item.sku] ?? 0) + (item.sku === added ? 1 : 0);
        item.input.value = limit(item, quantity);
        item.row.classList.toggle("in-cart", item.input.value > 0);
      }
      if (added !== null) {
        // Otherwise, reloading the page would add the product again.
        url.searchParams.delete("add");
        history.replaceState(null, "", url);
      }
      update();
    };

    let country = null;
    try {
      country = localStorage.getItem("country");
    } catch {}
    if ([...form.country.options].some((option) => option.value === country)) {
      form.country.value = country;
    }
    load();

    form.addEventListener("input", update);
    form.addEventListener("change", () => {
      for (const { row, input } of items) {
        // An empty or wrong quantity becomes a valid one, and 0 removes the product.
        input.value = limit({ input }, input.value);
        row.classList.toggle("in-cart", input.value > 0);
      }
      update();
    });
    // Another tab may have changed the cart, or the browser may show an old copy of this page.
    addEventListener("storage", load);
    addEventListener("pageshow", (event) => event.persisted && load());
  });
})();
