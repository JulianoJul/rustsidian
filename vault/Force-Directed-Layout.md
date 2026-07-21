# Force Directed Layout

Algoritmo de posicionamiento de [[Graph-View]] para [[Rustsidian]].

## Física

- **Repulsión**: todos los nodos se repelen (Ley de Coulomb)
- **Atracción**: nodos conectados se atraen (Ley de Hooke)
- **Damping**: velocidad se desvanece 0.9x por tick
- **Cooling**: temperatura baja 0.5% por tick

El layout se anima en tiempo real hasta converger.
