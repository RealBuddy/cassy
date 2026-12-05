(() => {
  let scheme, colourway;
  try {
    scheme = localStorage.getItem("commander.scheme");
    colourway = localStorage.getItem("commander.colourway");
  } catch {
    return;
  }
  // An unknown name matches no html[data-colourway] block, so the default shows.
  if (colourway) document.documentElement.dataset.colourway = colourway;
  if (scheme !== "light" && scheme !== "dark") return;

  document.documentElement.dataset.scheme = scheme;
  document.querySelector('meta[name="color-scheme"]').content = scheme;
  const schemeMeta = document.querySelector(`meta[name="theme-color"][media="(prefers-color-scheme: ${scheme})"]`);
  const override = schemeMeta.cloneNode();
  override.removeAttribute("media");
  override.id = "theme-color-override";
  document.querySelector('meta[name="theme-color"]').before(override);
})();
