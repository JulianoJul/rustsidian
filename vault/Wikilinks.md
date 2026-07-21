# Wikilinks

Formato de links estilo [[Obsidian]]: `[[nombre-de-nota]]`.

## Sintaxis soportada

- `[[nota]]` → link simple
- `[[nota|alias]]` → link con alias (se ignora el alias, apunta a `nota`)

## En Rustsidian

Se parsean con un escáner manual que busca `[[...]]` en el contenido raw del markdown, antes del parsing de [[Markdown-Links]].
