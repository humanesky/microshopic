// With ?embed=true in the address, a page can be shown inside another website. It then has no menu
// and no footer, but a link that opens the shop in a new window.
(() => {
  if (new URLSearchParams(location.search).get("embed") !== "true") return;
  document.documentElement.classList.add("embed");

  document.addEventListener("DOMContentLoaded", () => {
    const openOutside = (element) => {
      element.target = "_blank";
      element.rel = "noopener";
    };
    for (const link of document.links) {
      if (link.target !== "" || !link.protocol.startsWith("http")) continue;
      if (link.origin === location.origin && link.pathname !== "/cart") {
        const url = new URL(link.href);
        url.searchParams.set("embed", "true");
        link.href = url;
      } else {
        openOutside(link);
      }
    }
    // Browsers keep a separate cart for each website that embeds the shop, and Stripe's payment
    // page doesn't work inside other websites. So buying continues in the shop itself.
    for (const form of document.forms) openOutside(form);
  });
})();
