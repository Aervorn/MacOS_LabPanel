// Assombrit une page qui n'a pas de thème sombre, seulement quand l'app est en mode sombre :
// couleurs inversées (teintes conservées), images et vidéos remises à l'endroit.
(() => {
  const style = document.createElement("style");
  style.textContent = `@media screen and (prefers-color-scheme: dark) {
    html { filter: invert(0.9) hue-rotate(180deg) !important; background: #fff !important; }
    img, video { filter: invert(1) hue-rotate(180deg) !important; }
  }`;
  document.documentElement.appendChild(style);
})();
