# Graph View

Visualización del [[Segundo-Cerebro]] como grafo de nodos conectados.

## Cómo funciona en Rustsidian

1. Se escanean todos los `.md` del vault
2. Se parsean [[Wikilinks]] y [[Markdown-Links]]
3. Se construye un [[Force-Directed-Layout]]
4. Se renderiza en un [[Canvas]] de reratui

## Colores de nodos

- Azul: sin conexiones
- Cian: 1-2 conexiones
- Verde: 3-4 conexiones
- Rojo: 5+ conexiones (hub)
- Amarillo: nodo seleccionado
