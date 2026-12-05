(() => {
  let scheme;
  try {
    scheme = localStorage.getItem("commander.scheme");
  } catch {
    return;
  }
  if (scheme !== "light" && scheme !== "dark") return;

  document.documentElement.dataset.scheme = scheme;
  document.querySelector('meta[name="color-scheme"]').content = scheme;
  const schemeMeta = document.querySelector(`meta[name="theme-color"][media="(prefers-color-scheme: ${scheme})"]`);
  const override = schemeMeta.cloneNode();
  override.removeAttribute("media");
  override.id = "theme-color-override";
  document.querySelector('meta[name="theme-color"]').before(override);
})();
