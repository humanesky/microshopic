// Keeps the menu on one line: links that don't fit move under "More…".
(() => {
  const nav = document.querySelector("nav");
  const menu = nav.querySelector(".menu");
  const more = menu.querySelector(".more");
  const details = more.querySelector("details");
  const hidden = details.querySelector("ul");
  const links = [...menu.children].filter((item) => item !== more);

  const current = links.find((item) => item.firstChild.pathname === location.pathname);
  current?.firstChild.setAttribute("aria-current", "page");

  const isTooWide = () => menu.scrollWidth > menu.clientWidth;
  const fit = () => {
    details.open = false;
    more.hidden = true;
    more.before(...links);
    const visible = [...links];
    if (isTooWide()) more.hidden = false;
    while (visible.length > 0 && isTooWide()) hidden.prepend(visible.pop());
  };

  document.documentElement.classList.add("has-menu");
  fit();
  let width = nav.clientWidth;
  new ResizeObserver(() => {
    if (nav.clientWidth === width) return;
    width = nav.clientWidth;
    fit();
  }).observe(nav);
  // Links get wider or narrower when a theme's web font replaces the first one.
  document.fonts.addEventListener("loadingdone", fit);

  document.addEventListener("click", (event) => {
    if (!details.contains(event.target)) details.open = false;
  });
  details.addEventListener("keydown", (event) => {
    if (event.key !== "Escape" || !details.open) return;
    details.open = false;
    details.querySelector("summary").focus();
  });
})();
