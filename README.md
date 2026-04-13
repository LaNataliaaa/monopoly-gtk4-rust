# Monorust GTK4

Clon de escritorio tipo Monopoly hecho en **Rust + gtk4-rs**. Incluye:

- tablero clasico de 40 casillas
- iconos e imagenes SVG integrados en tablero y paneles
- animaciones de dados, movimiento de fichas y pulsos visuales de casillas/eventos
- compra de propiedades, alquileres, hipotecas y construcciones
- subastas automáticas de propiedades no compradas
- banco de casas y hoteles con disponibilidad limitada
- cartas de suerte y caja comunal ampliadas
- carcel, bancarrota, rotacion de turnos y transferencias hipotecadas
- tratos entre jugadores con efectivo y propiedades
- mezcla de jugadores humanos y jugadores con IA heuristica

## Ejecutar

```bash
cargo run
```

## Controles

- **Nueva partida**: reinicia con la combinacion de humanos e IA indicada.
- **Lanzar dados**: realiza el movimiento del turno.
- **Comprar / Pasar oferta**: resuelve la casilla comprable actual.
- **Fin de turno**: cede el control al siguiente jugador.
- **Pagar fianza / Usar carta**: opciones para salir de la carcel.
- **Negociar**: abre un dialogo para proponer tratos con dinero y/o propiedades sin edificios.
- **Subasta**: usa `+10`, `+50`, `+100` o `Pasar` cuando una propiedad entra en subasta.
- En el panel derecho, cada propiedad del jugador actual muestra botones para construir, vender mejoras, hipotecar o deshipotecar cuando corresponda.
- La banda superior indica el estado del banco y el bloque de subasta muestra el lider actual y la siguiente puja minima.
- Las tiradas muestran animación de dados, las fichas avanzan casilla a casilla y los eventos clave resaltan visualmente el tablero.

## Recursos visuales

- Los SVG incluidos en `assets/icons/` provienen de **Heroicons** (MIT) y **Tabler Icons** (MIT).
- Se usan como iconografia visual del tablero, propiedades y panel central, y pueden redistribuirse bajo esas licencias permisivas.

## Recursos de sonido

- Los efectos de sonido incluidos en `assets/sounds/` provienen de **Kenney Interface Sounds** y están bajo **CC0**.
- Se usan para tiradas, pasos de ficha, compras, subastas, cárcel y confirmaciones de interfaz.
