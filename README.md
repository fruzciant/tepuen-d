# Tepuen-D

**Creado por Daniel Socarras.**

Simulador de la respuesta de un puente atirantado ante un sismo, con tres configuraciones: sin control, con amortiguador de masa sintonizada (TMD) y con amortiguador de rigidez negativa (NS-TMD).

Es una aplicación nativa escrita en Rust con [iced](https://iced.rs), sin navegador ni WebView. Funciona en Windows, macOS y Linux.

![Sección Puente](docs/capturas/puente-claro.png)

## Autoría

**Daniel Socarras** es el creador de Tepuen-D. Suyo es el simulador original, hecho para Física 3 y dedicado al «análisis de la amplitud de oscilación y optimización de la disipación de energía mecánica en puentes atirantados». De él vienen la idea, el estudio de los amortiguadores TMD y NS-TMD, el recorrido por las ondas sísmicas y los suelos, y el registro de pruebas.

**Mauricio A.** ([@fruzciant](https://github.com/fruzciant)) reconstruyó el programa en Rust y rediseñó la interfaz a partir del trabajo de Daniel.

Si usas Tepuen-D en una clase, un trabajo o una publicación, cita a Daniel Socarras como autor:

> Socarras, D. (2026). *Tepuen-D: simulador de la respuesta sísmica de puentes atirantados* [Software]. https://github.com/fruzciant/tepuen-d

## Descargar

En [Releases](https://github.com/fruzciant/tepuen-d/releases/latest) están los paquetes para Windows, macOS y Linux, con las instrucciones para abrirlos. No hay que instalar nada más.

## Secciones

| Sección | Qué responde |
|---|---|
| Puente | Cuánto menos se mueve el puente con cada amortiguador. La silueta punteada es el mismo puente sin control |
| Ondas | Cómo viajan las ondas P y S en cada capa de la Tierra, y cómo se relacionan velocidad, densidad, frecuencia y período |
| Suelos | Cuánto amplifica cada suelo el mismo sismo, con ondas de Love y de Rayleigh a la misma escala |
| Comparar | Las tres respuestas superpuestas, con sus picos y reducciones |
| Estudio | Registro de pruebas con hasta 36 variables y exportación a Excel o CSV |

El tema claro y el oscuro se cambian desde el menú.

## Teclado

| Tecla | Acción |
|---|---|
| Espacio | Reproducir o pausar |
| ← → | Avanzar o retroceder el tiempo |
| 1 a 5 | Cambiar de sección |
| F5 | Modo presentación |
| Esc | Salir de la presentación |

## Compilar

Necesitas [Rust](https://rustup.rs) 1.92 o posterior.

```bash
cargo run --release -p tepuen-app
cargo test --workspace
```

El ejecutable queda en `target/release/tepuen-d` (`tepuen-d.exe` en Windows). Añade `-j 2` si el equipo se calienta al compilar.

GitHub Actions compila y prueba los tres sistemas con cada cambio en `main`. Para publicar una versión, sube el número en `Cargo.toml`, escribe las novedades en `packaging/cambios.md` y envía una etiqueta igual (`v1.0.1`, por ejemplo): los paquetes aparecen solos en Releases.

## Modelo

- **Puente:** un grado de libertad con masa, rigidez y amortiguamiento, más la masa del amortiguador. Se integra con Runge-Kutta de cuarto orden, con paso de 5 ms durante 12 s.
- **Sismo:** cinco pulsos de Ricker. La aceleración en roca sale de la regresión de Joyner y Boore (1981) a 40 km de la falla, válida entre magnitud 5,0 y 7,7. Por debajo de 5,0 es una extrapolación y la aplicación lo avisa.
- **Estabilidad:** el NS-TMD es estable si α > −1/(1 + μγ²). Fuera de ese rango no se muestran ni se exportan resultados.
- **Linealidad:** los porcentajes de reducción no dependen de la magnitud ni de la amplificación del suelo.

## Estructura

- `crates/tepuen-core`: cálculo y exportación, sin interfaz.
- `crates/tepuen-app`: interfaz. Los colores y tamaños están en `theme.rs`, los dibujos en `canvas/` y cada sección en `views/`.

La tipografía es IBM Plex Sans, incluida con su licencia SIL OFL.

## Licencia

[MIT](LICENSE). © 2026 Daniel Socarras, creador y autor del simulador original, y Mauricio A., versión nativa en Rust.

Puedes usarlo, modificarlo y compartirlo, siempre que conserves el aviso con los nombres de sus autores.
