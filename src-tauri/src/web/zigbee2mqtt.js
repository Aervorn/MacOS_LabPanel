// Zigbee2MQTT déborde de quelques pixels en largeur quand macOS affiche toujours les barres
// de défilement : on retire la barre horizontale de la page. Les tableaux gardent la leur.
(() => {
  const style = document.createElement("style");
  style.textContent = "html { overflow-x: hidden !important; }";
  document.documentElement.appendChild(style);
})();
