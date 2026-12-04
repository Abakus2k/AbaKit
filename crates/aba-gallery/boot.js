// Loads the gallery's WASM. Trunk.toml's pattern_script writes the hashed file names into this
// script tag's data attributes, so index.html needs no inline script (CSP script-src 'self').
const tag = document.querySelector("script[data-wasm]");
try {
  const { default: init } = await import(tag.dataset.js);
  await init({ module_or_path: tag.dataset.wasm });
} catch (error) {
  console.error(error);
  const p = document.createElement("p");
  p.className = "gallery-boot-error";
  p.textContent = "The gallery could not be loaded.";
  document.body.append(p);
}
