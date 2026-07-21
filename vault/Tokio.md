# Tokio

Runtime asíncrono para [[Rust]].

## En Rustsidian

Usamos tokio para el event loop principal con `tokio::select!` entre:
- Tick del layout (33ms para animación del grafo)
- Lectura de teclas async con `spawn_blocking`

## Recursos

- [Tokio docs](https://tokio.rs)
- [[Rustsidian]] implementación
